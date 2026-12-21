//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/valid_range.h

use std::marker::PhantomData;
use std::ptr;
use crate::gen_::include::inspector::Debugger::SearchMatch;
use crate::gen_::include::inspector::Schema::Domain;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Console::{Backend, ConsoleMessage, DomainDispatcherImpl};
use crate::gen_::src::inspector::protocol::Debugger::{
    CallFrame, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, ScriptPosition, WasmDisassemblyChunk,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallback, CollectGarbageCallbackImpl, SamplingHeapProfile, SamplingHeapProfileNode,
    SamplingHeapProfileSample, TakeHeapSnapshotCallback, TakeHeapSnapshotCallbackImpl,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, Profile, ProfileNode, ScriptCoverage,
};
use crate::gen_::src::inspector::protocol::Protocol::{
    BinaryValue, DictionaryValue, FundamentalValue, ListValue, StringValue,
};
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallback, AwaitPromiseCallbackImpl, BackendEvaluateCallback, CallArgument, CallFunctionOnCallback,
    CallFunctionOnCallbackImpl, CustomPreview, EntryPreview, EvaluateCallbackImpl, ExceptionDetails,
    ExecutionContextDescription, InternalPropertyDescriptor, ObjectPreview, PrivatePropertyDescriptor, PropertyPreview,
    RemoteObject, RunScriptCallback, RunScriptCallbackImpl, SerializationOptions, StackTrace, StackTraceId,
    TerminateExecutionCallback, TerminateExecutionCallbackImpl,
};
use crate::imports::{
    __get_deleter, __get_sp_mut, construct_8, construct_copy, construct_copy_localized_number_formatter,
    construct_copy_unicode_string, construct_move, construct_move_localized_number_formatter,
    construct_move_unicode_string, construct_with_locale_and_nf_to_adopt, dispose_27, dispose_45, dispose_46, lock_3,
    unlock_2,
};
use crate::include::v8_primitive;
use crate::include::cppgc::{heap, platform};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceIndex};
use crate::include::cppgc::heap::{
    HeapMarkingType, HeapOptions, HeapResourceConstraints, HeapSweepingType, StackStartMarker, StackSupport,
};
use crate::include::cppgc::heap_statistics::{PageStatistics, SpaceStatistics};
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::Visitor;
use crate::include::libplatform::v8_tracing;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferChunk, TraceConfig, TraceWriter};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{JitCodeEvent, wasm_source_info_t};
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::{CppHeap, CustomSpaceStatisticsReceiver};
use crate::include::v8_extension::Extension;
use crate::include::v8_inspector::{
    DeepSerializationResult, DeepSerializedValue, StringBuffer, V8Inspector, V8InspectorClient, V8InspectorSession,
    V8InspectorSessionInspectable, V8StackTrace, V8StackTraceId,
};
use crate::include::v8_internal::BackingStoreBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::PropertyDescriptor;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{
    Allocator, ConvertableToTraceFormat, IdleTask, JobDelegate, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, TraceStateObserver, TracingController,
    VirtualAddressSpace,
};
use crate::include::v8_primitive::Primitive;
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileNode, CpuProfileDeoptInfo, DiscardedSamplesDelegate, EmbedderGraphNode,
};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_script::{
    CachedData, CompilationDetails, ConsumeCodeCacheTask, ExternalSourceStream, ExternalSourceStreamBase,
    FlexibleExternalSourceStream, FlexibleExternalSourceStreamChunk, Script, ScriptCompilerCompileOptions,
    ScriptStreamingTask, ScriptType,
};
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryMode};
use crate::include::v8_unwinder_state::CalleeSavedRegisters;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming};
use crate::lib::algorithm::__in_out_result;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBool, AtomicWasmDetectedFeatures, __atomic_base, atomic};
use crate::lib::functional::{__policy_storage, function, function_2, function_5, function_9};
use crate::lib::hash_table::{
    HashNodeAbstractCode, HashNodeAsyncStackTraceI32, HashNodeAsyncStackTraceUsize, HashNodeAsyncStackTraceVoid,
    HashNodeBackingStore, HashNodeBaseData, HashNodeBasicBlockBasicBlock, HashNodeBasicBlockNodeBase, HashNodeBlock,
    HashNodeBoolNode, HashNodeBranchHint, HashNodeBranchHintMap, HashNodeBuiltin, HashNodeCallProbabilities,
    HashNodeCallProbability, HashNodeCancelable, HashNodeCharacterRange, HashNodeCluster, HashNodeCodeToLogPerModule,
    HashNodeConstant, HashNodeContext, HashNodeCpuProfiler, HashNodeFixedUInt16Array, HashNodeFunctionTypeFeedback,
    HashNodeGapJumpRecordRecord, HashNodeHeapObject, HashNodeI32DeoptFrame, HashNodeI32FlatHashSet,
    HashNodeI32I32HashValueType, HashNodeI32I32Pair, HashNodeI32Map, HashNodeI32Node, HashNodeI32Pair,
    HashNodeI32Scope, HashNodeI32SmallVector, HashNodeI32String, HashNodeI32UnorderedMap, HashNodeI32UnorderedSet,
    HashNodeI32V8DebuggerAgentImpl, HashNodeI32V8RuntimeAgentImpl, HashNodeI32VirtualObject, HashNodeInjectedScript,
    HashNodeInlinedAllocation, HashNodeInspectedContext, HashNodeInstanceType, HashNodeIsize, HashNodeIterationCount,
    HashNodeJSObjectFieldStats, HashNodeLoopInfo, HashNodeMap, HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo,
    HashNodeNodeI32HashValueType, HashNodeNodeI32Pair, HashNodeNodeIsizeHashValueType, HashNodeNodeIsizePair,
    HashNodeNodeValueNode, HashNodeNodeVector, HashNodeObjectI32, HashNodeObjectString,
    HashNodeOpIndexDoublyThreadedList, HashNodeOpIndexNodeBase, HashNodeOpIndexSimd128ReplaceLaneOp,
    HashNodeOpIndexSnapshotTableKey, HashNodePackNode, HashNodePackNodeZoneVector, HashNodePerIsolateDebugData,
    HashNodePerIsolateThreadData, HashNodeProcessedFeedback, HashNodeProfileNode, HashNodeProfileStackTrace,
    HashNodePropertyAccessInfo, HashNodePropertyPreview, HashNodeScheduleGraphNode, HashNodeScopeInfoHandle,
    HashNodeScopeInfoTagged, HashNodeScript, HashNodeScriptData, HashNodeSerializerReference, HashNodeShufflePackNode,
    HashNodeSimd128ReplaceLaneOp, HashNodeStackFrame, HashNodeStr, HashNodeString16, HashNodeStringUnorderedMap,
    HashNodeU32Builtin, HashNodeU32JSDispatchHandle, HashNodeU32U32, HashNodeU32Usize, HashNodeU8,
    HashNodeUnorderedStringSet, HashNodeUsizeHeapObject, HashNodeUsizeI32, HashNodeUsizePair, HashNodeUsizePtr,
    HashNodeUsizeVoid, HashNodeV8DebuggerBarrier, HashNodeV8DebuggerId, HashNodeV8DebuggerScript, HashNodeValue,
    HashNodeValueNode, HashNodeValueType, HashNodeVariable, HashNodeVariableTrackerState, HashNodeVirtualObject,
    HashNodeVoidPtr, HashNodeVoidUsize, HashNodeWasmGCForegroundTask, HashNodeWasmWrapperHandleSharedPtr,
    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    __hash_node, __hash_node_destructor,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::MapWireBytesRef;
use crate::lib::memory::{
    AllocationGuardAstRawString, AllocationGuardAsyncCallbacks, AllocationGuardAsyncCompilationResolver,
    AllocationGuardAsyncInstantiateCompileResultResolver, AllocationGuardAsyncStackTrace,
    AllocationGuardBasicBlockProfilerData, AllocationGuardBoolSharedPtrEmplace, AllocationGuardChunkedStreamChunk,
    AllocationGuardChunkedStreamChunk_2, AllocationGuardCodeCacheForTesting, AllocationGuardCounters,
    AllocationGuardCppgcPlatformAdapter, AllocationGuardDefaultForegroundTaskRunner,
    AllocationGuardDefaultInSandboxAllocator, AllocationGuardDefaultJobState,
    AllocationGuardDefaultWorkerThreadsTaskRunner, AllocationGuardEntryBuilder,
    AllocationGuardFlexibleExternalSourceStreamChunk, AllocationGuardFutexManagedObjectWaitList,
    AllocationGuardHeapNumberRequest, AllocationGuardIcuBreakIteratorWithText, AllocationGuardImplResolver,
    AllocationGuardInjectedScript, AllocationGuardLocalizedNumberFormatter, AllocationGuardMemoryMeasurementRequest,
    AllocationGuardMessageDetails, AllocationGuardNativeModuleWireBytesStorage, AllocationGuardOperationsBarrier,
    AllocationGuardOsrHelper, AllocationGuardRecorder, AllocationGuardRelativeDateTimeFormatter,
    AllocationGuardSectionBuffer, AllocationGuardStackFrame, AllocationGuardStringSharedPtrEmplace,
    AllocationGuardU8UniqueArray, AllocationGuardU8Vector, AllocationGuardUtf8ExternalStreamingStreamChunk,
    AllocationGuardV8DebuggerBarrier, AllocationGuardValue, AllocationGuardWasmDispatchTableData,
    AllocationGuardWasmModule, AllocationGuardWasmModuleCoverageData, AllocationGuardWasmStreaming,
    AllocationGuardWasmWrapperHandle, AllocatorDestroyRangeReverse, AllocatorTraitsFlexibleExternalSourceStreamChunk,
    AllocatorTraitsHeapObjectTuple, AllocatorTraitsU8Vector, AllocatorTraitsUtf8ExternalStreamingStreamChunk,
    DefaultDeleteArray, SandboxChars, SharedPtrEmplaceVtable, SharedPtrPointerAsyncCompilationResolver,
    SharedPtrPointerAsyncStackTrace, SharedPtrPointerAwaitPromiseCallback, SharedPtrPointerBackingStore_2,
    SharedPtrPointerBreakIterator, SharedPtrPointerCallFunctionOnCallback, SharedPtrPointerCancelToken,
    SharedPtrPointerCollator, SharedPtrPointerCompilationStatistics, SharedPtrPointerCoverage,
    SharedPtrPointerDateIntervalFormat, SharedPtrPointerDisplayNamesInternal, SharedPtrPointerDuration,
    SharedPtrPointerEvaluateCallback, SharedPtrPointerI8EmptyState, SharedPtrPointerI8Ptr,
    SharedPtrPointerIncrementalMarkingSchedule, SharedPtrPointerInspectedContext, SharedPtrPointerInstant,
    SharedPtrPointerJSHeapBroker, SharedPtrPointerListFormatter, SharedPtrPointerLocale, SharedPtrPointerNativeModule,
    SharedPtrPointerPlainDate, SharedPtrPointerPlainDateTime, SharedPtrPointerPlainMonthDay, SharedPtrPointerPlainTime,
    SharedPtrPointerPlainYearMonth, SharedPtrPointerPluralRulesInternal, SharedPtrPointerRunScriptCallback,
    SharedPtrPointerSimpleDateFormat, SharedPtrPointerStreamingDecoder, SharedPtrPointerU8,
    SharedPtrPointerV8DebuggerScript, SharedPtrPointerV8InspectorSessionImpl, SharedPtrPointerV8StackTraceImpl,
    SharedPtrPointerVirtualAddressSpacePageAllocator, SharedPtrPointerVtable,
    SharedPtrPointerVtableAsyncCompilationResolver, SharedPtrPointerVtableAsyncStackTrace,
    SharedPtrPointerVtableAwaitPromiseCallback, SharedPtrPointerVtableBackingStore_2,
    SharedPtrPointerVtableBreakIterator, SharedPtrPointerVtableCallFunctionOnCallback,
    SharedPtrPointerVtableCancelToken, SharedPtrPointerVtableCollator, SharedPtrPointerVtableCompilationStatistics,
    SharedPtrPointerVtableCoverage, SharedPtrPointerVtableDateIntervalFormat,
    SharedPtrPointerVtableDisplayNamesInternal, SharedPtrPointerVtableDuration, SharedPtrPointerVtableEvaluateCallback,
    SharedPtrPointerVtableI8EmptyState, SharedPtrPointerVtableI8Ptr, SharedPtrPointerVtableIncrementalMarkingSchedule,
    SharedPtrPointerVtableInspectedContext, SharedPtrPointerVtableInstant, SharedPtrPointerVtableJSHeapBroker,
    SharedPtrPointerVtableListFormatter, SharedPtrPointerVtableLocale, SharedPtrPointerVtableNativeModule,
    SharedPtrPointerVtablePlainDate, SharedPtrPointerVtablePlainDateTime, SharedPtrPointerVtablePlainMonthDay,
    SharedPtrPointerVtablePlainTime, SharedPtrPointerVtablePlainYearMonth, SharedPtrPointerVtablePluralRulesInternal,
    SharedPtrPointerVtableRunScriptCallback, SharedPtrPointerVtableSimpleDateFormat,
    SharedPtrPointerVtableStreamingDecoder, SharedPtrPointerVtableU8, SharedPtrPointerVtableV8DebuggerScript,
    SharedPtrPointerVtableV8InspectorSessionImpl, SharedPtrPointerVtableV8StackTraceImpl,
    SharedPtrPointerVtableVirtualAddressSpacePageAllocator, SharedPtrPointerVtableZonedDateTime,
    SharedPtrPointerZonedDateTime, SharedPtrSharedPtrDefaultDeleteU8, UninitializedMoveClosure,
    UninitializedMoveClosurePtr, UniquePtrAccessorPair, UniquePtrAddressRegion, UniquePtrAllocationObserver,
    UniquePtrAllocationProfileNode, UniquePtrArray, UniquePtrArrayArray, UniquePtrArrayWasmFunctionCoverageData,
    UniquePtrAstModuleRequest, UniquePtrAsyncCompileJob, UniquePtrAwaitPromiseCallback, UniquePtrBasePageHashValueType,
    UniquePtrBasicBlockHashNode, UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge,
    UniquePtrBasicBlockHashValueTypeNodeBase, UniquePtrBasicBlockRecyclingZoneAllocator, UniquePtrBasicBlockTreeNode,
    UniquePtrBlockState, UniquePtrBlockState_2, UniquePtrBlockTreeNode, UniquePtrBoolSnapshotTableEntryNoKeyData,
    UniquePtrBufferedCharacterStream, UniquePtrBytecode, UniquePtrCachedScript, UniquePtrCallFunctionOnCallback,
    UniquePtrCanonicalGroup, UniquePtrCanonicalSingletonGroup, UniquePtrCodeAssemblerVariableImplTreeNode,
    UniquePtrCodeAssemblerVariableImplValueType, UniquePtrCodeEntry, UniquePtrCompilationDependency,
    UniquePtrCompressedEntry, UniquePtrDFSStackEntry, UniquePtrDefaultForegroundTaskRunnerNestability,
    UniquePtrDelayedEventBase, UniquePtrDeoptFrame, UniquePtrDeoptimizationExit, UniquePtrDeoptimizationLiteral,
    UniquePtrDeserializationUnit, UniquePtrDestructN, UniquePtrElementsKind, UniquePtrEphemeronHashTable,
    UniquePtrEvaluateCallbackEvaluateCallbackWrapper, UniquePtrEvaluateCallbackSharedPtr, UniquePtrExceptionHandler,
    UniquePtrF64ValueType, UniquePtrFnPair, UniquePtrFormatterState, UniquePtrHandlerTableEntry,
    UniquePtrHeapEntryAllocator, UniquePtrHeapGraphEdge, UniquePtrHeapObjectHandle, UniquePtrHeapObjectHeader,
    UniquePtrHeapObjectTagged, UniquePtrI32Allocator, UniquePtrI32HashNode, UniquePtrI32HashValueTypeI32UnorderedMap,
    UniquePtrI32HashValueTypeI32Vector, UniquePtrI32HashValueTypeSampler,
    UniquePtrI32HashValueTypeV8ConsoleMessageStorage, UniquePtrI32PairAllocator,
    UniquePtrI32PairTemporaryBufferDeleter, UniquePtrI32Ptr, UniquePtrI32RecyclingZoneAllocator,
    UniquePtrI32TreeNodeAllocator, UniquePtrI32TreeNodeZoneAllocator, UniquePtrI32VectorDefaultDelete,
    UniquePtrI8State, UniquePtrIdleTask, UniquePtrInlinedAllocationHashNode, UniquePtrInlinedAllocationTreeNode,
    UniquePtrInstructionOperandZoneAllocator, UniquePtrIsizeValueType, UniquePtrIsolateHashNode,
    UniquePtrIsolateHashValueType, UniquePtrIteratorsStates, UniquePtrJSInliningHeuristicCandidate, UniquePtrLabel,
    UniquePtrLoopEffects, UniquePtrLoopStackEntry, UniquePtrMapMaskAndOr, UniquePtrMemoryChunkHashNode,
    UniquePtrMemoryChunkTreeNode, UniquePtrModuleZoneAllocator, UniquePtrMutablePage, UniquePtrNativeModuleCacheKey,
    UniquePtrNativeModuleHashNode, UniquePtrNativeModuleHashValueTypeNativeModuleInfo,
    UniquePtrNativeModuleHashValueTypeWasmCode, UniquePtrNativeModuleHashValueTypeWeakScriptHandle,
    UniquePtrNativeModuleTreeNode, UniquePtrNoValidationTagLiftoffCompiler,
    UniquePtrNoValidationTagTurboshaftGraphBuildingInterface, UniquePtrNodeAllocator, UniquePtrNodeHashNodeAllocator,
    UniquePtrNodeHashNodeZoneAllocator, UniquePtrNodeRecyclingZoneAllocator, UniquePtrNodeState, UniquePtrNodeState_2,
    UniquePtrNodeState_3, UniquePtrNodeTreeNodeAllocator, UniquePtrNodeTreeNodeZoneAllocator, UniquePtrObjectTagged,
    UniquePtrOpIndexHashNodeZoneAllocator, UniquePtrOpIndexRecyclingZoneAllocator,
    UniquePtrOpIndexSnapshotTableEntryKeyData, UniquePtrOpIndexSnapshotTableEntryKeyData_2,
    UniquePtrOpIndexSnapshotTableEntryVariableData, UniquePtrOpIndexTreeNodeZoneAllocator, UniquePtrOpIndexValueType,
    UniquePtrOperation, UniquePtrPageMemoryRegion, UniquePtrParallelWeakHandlesProcessorJob,
    UniquePtrParallelWeakHandlesProcessorJob_2, UniquePtrPendingAssessment, UniquePtrPersistentNode,
    UniquePtrPropertyKey, UniquePtrRegisterInfo, UniquePtrRpoNumberAllocator, UniquePtrRpoNumberAllocatorDestructor,
    UniquePtrRpoNumberZoneAllocator, UniquePtrRunScriptCallback, UniquePtrSampleInfo,
    UniquePtrSamplingHeapProfilerSample, UniquePtrScript, UniquePtrSegmentedTableSegment,
    UniquePtrSegmentedTableSegment_2, UniquePtrSegmentedTableSegment_3, UniquePtrSegmentedTableSegment_4,
    UniquePtrSlotKind, UniquePtrSnapshotData_10, UniquePtrSnapshotData_11, UniquePtrSnapshotData_12,
    UniquePtrSnapshotData_13, UniquePtrSnapshotData_2, UniquePtrSnapshotData_3, UniquePtrSnapshotData_6,
    UniquePtrSnapshotData_7, UniquePtrSnapshotData_8, UniquePtrSnapshotData_9, UniquePtrSourceTextModuleHandle,
    UniquePtrSourceTextModuleInState, UniquePtrSourceTextModuleTagged, UniquePtrState, UniquePtrStoreObservability,
    UniquePtrStoreOp, UniquePtrString16HashNode, UniquePtrString16HashValueTypeI32,
    UniquePtrString16HashValueTypeValue, UniquePtrString16TreeNode, UniquePtrString16ValueTypeDisassemblyCollectorImpl,
    UniquePtrString16ValueTypeLocation, UniquePtrString16Vector, UniquePtrStringHandle,
    UniquePtrStringHashValueTypeFlag, UniquePtrStringTagged, UniquePtrStringTreeNode, UniquePtrStringValueTypeCalendar,
    UniquePtrStringValueTypeDateTimePatternGenerator, UniquePtrStringValueTypeSimpleDateFormat,
    UniquePtrStringValueTypeString, UniquePtrStringView, UniquePtrTaskAllocator, UniquePtrTraceStateObserver,
    UniquePtrTrustedObject, UniquePtrTurbofanCompilationJobPtr, UniquePtrTurbofanCompilationJobUniquePtr,
    UniquePtrTypeSnapshotTableEntry, UniquePtrU16Allocator, UniquePtrU32HashNode, UniquePtrU32HashValueTypeU32,
    UniquePtrU32TreeNodeAllocator, UniquePtrU32TreeNodeZoneAllocator, UniquePtrU8Span, UniquePtrU8Vector,
    UniquePtrUnbufferedCharacterStream, UniquePtrUsizeHashValueTypeI8, UniquePtrUsizeHashValueTypeUsize,
    UniquePtrUsizePairAllocator, UniquePtrUsizeRecyclingZoneAllocator, UniquePtrUsizeTreeNodeAllocator,
    UniquePtrUsizeValueTypeAllocationNode, UniquePtrUsizeValueTypeWasmCode, UniquePtrUsizeVector,
    UniquePtrV8ConsoleMessage, UniquePtrValueNodeSnapshotTableEntryNoKeyData,
    UniquePtrValueNodeSnapshotTableEntryObjectField, UniquePtrValueNodeTreeNode, UniquePtrValueNodeTuple,
    UniquePtrValueTypeSnapshotTableEntry, UniquePtrVariable, UniquePtrVirtualObject, UniquePtrVoidHashNode,
    UniquePtrVoidTreeNode, UniquePtrWasmCodeHashNode, UniquePtrWasmCodeHashValueType, UniquePtrWasmModuleCompiled,
    UniquePtrWasmModuleInstantiated, UniquePtrWasmWrapperHandle, UniquePtrWeakCallbackItem, UniquePtrWeakPtr,
    UniquePtrWorklistLocal, UniquePtrYoungGenerationMarkingVisitor, UniquePtrZone, __allocation_result, __always_false,
    __construct_at_with_5_args, __destruct_n, __shared_ptr_emplace, __shared_ptr_pointer, __shared_weak_count,
    __temporary_buffer_deleter, __to_address, allocator, allocator_traits, construct_at_with_value,
    construct_at_with_value_piecewise_construct_t_tuple, default_delete, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::ostream::{OstreamVtable, ostream};
use crate::lib::regex::{__empty_state, __loop, __node, __state};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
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
    TreeDeleterBlockCmp, TreeDeleterBranchCondition, TreeDeleterFieldInfo, TreeDeleterFieldInfo_2,
    TreeDeleterFieldOrElementValue, TreeDeleterMapRefZoneCompactSet, TreeDeleterNodePersistentMapI32,
    TreeDeleterNodePersistentMapNode, TreeDeleterNodePersistentMapU32, TreeDeleterNodeVariable,
    TreeDeleterNodeWithType, TreeDeleterStringConst, TreeDeleterU16, TreeDeleterUsizeUsizeAllocator,
    TreeNodeAllocatedOperand, TreeNodeAssessment, TreeNodeAstNodeSourceRanges, TreeNodeAstRawString,
    TreeNodeBasicBlock, TreeNodeBlockAssessments, TreeNodeBoolU32, TreeNodeBoundsCheckInfo, TreeNodeBranchCondition,
    TreeNodeBreakpointInfo, TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeCaseClause,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeCodeEntryMapInfo, TreeNodeCompilationPriority,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo, TreeNodeDefaultForegroundTaskRunner,
    TreeNodeDelayedAssessments, TreeNodeF64, TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue,
    TreeNodeFloat64Constant, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeHeapConstantHeapObjectRef,
    TreeNodeHeapConstantUsize, TreeNodeHoleyFloat64Constant, TreeNodeI32I32Pair, TreeNodeI32I32ValueType,
    TreeNodeI32InstructionOperand, TreeNodeI32Isize, TreeNodeI32TopLevelLiveRange, TreeNodeI32U32,
    TreeNodeI32UnorderedSet, TreeNodeI32Usize, TreeNodeI32ZoneList, TreeNodeI32ZoneMap, TreeNodeI8UniqueArray,
    TreeNodeInductionVariable, TreeNodeInlinedAllocation, TreeNodeInliningTree, TreeNodeInstructionOperand,
    TreeNodeInt32Constant, TreeNodeIntPtrConstant, TreeNodeJitAllocation, TreeNodeJitPage, TreeNodeJumpInfo,
    TreeNodeLabelArray, TreeNodeLabelPair, TreeNodeMapRefZoneCompactSet, TreeNodeMapRefZoneVector, TreeNodeMeasureUnit,
    TreeNodeMigrateMovesDummy, TreeNodeMovableLabel, TreeNodeNameMap, TreeNodeNodeBasicBlock,
    TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodeObservation, TreeNodeNodePersistentMapI32,
    TreeNodeNodePersistentMapNodeFieldInfo, TreeNodeNodePersistentMapU32, TreeNodeNodeVariable, TreeNodeNodeVector,
    TreeNodeNodeWithType, TreeNodeOpIndex, TreeNodeOrderedStats, TreeNodeOsrScopeState, TreeNodePageMemoryRegion,
    TreeNodePerContextData, TreeNodePhaseStats, TreeNodePhiMapValue, TreeNodeRange, TreeNodeRangeStack,
    TreeNodeRootConstant, TreeNodeScript, TreeNodeSmiConstant, TreeNodeSourceTextModuleDescriptorEntry,
    TreeNodeStackSegment, TreeNodeStringBasicStringU32, TreeNodeStringConst, TreeNodeTaggedIndexConstant, TreeNodeTree,
    TreeNodeTrustedConstant, TreeNodeU32F64, TreeNodeU32PairCallTargetVector, TreeNodeU32PairU8, TreeNodeU32Smi,
    TreeNodeU32U32, TreeNodeU32UsizePair, TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeU8Ptr, TreeNodeUint32Constant,
    TreeNodeUsePosition, TreeNodeUsizeMoveKey, TreeNodeUsizeOpIndex, TreeNodeUsizePairString, TreeNodeUsizePairUsize,
    TreeNodeUsizeString, TreeNodeUsizeUsize, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl, TreeNodeWasmCode,
    TreeNodeWasmCodePointer, TreeNodeWasmCompileControls, TreeNodeWireBytesRef, __tree_const_iterator, __tree_node,
    __tree_node_2, __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleScript, tuple, tuple_0, tuple_1, tuple_3};
use crate::lib::type_traits::false_type;
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{UnorderedMapInspectedContext, UnorderedMapMap};
use crate::lib::unordered_set::UnorderedSetHeapObject;
use crate::lib::utility::{
    PairAsyncCompileJobConst, PairBasePageConst, PairBasicBlockConstGeneratorSplitEdge, PairBasicBlockConstNodeBase,
    PairBytecodeConst, PairCodeAssemblerVariableImplConst, PairF64Const, PairI32ConstI32UnorderedMap,
    PairI32ConstI32Vector, PairI32ConstSampler, PairI32ConstV8ConsoleMessageStorage, PairIsizeConst,
    PairIsolateConstIsolateInfo, PairLabelConst, PairMutablePage, PairNativeModuleCacheKeyConst,
    PairNativeModuleConstWasmCode, PairNativeModuleConstWeakScriptHandle, PairNativeModulePtr, PairOpIndexConst,
    PairPageMemoryRegionConst, PairSamplingHeapProfilerSampleConst, PairSlotKindConst,
    PairString16ConstDisassemblyCollectorImpl, PairString16ConstI32, PairString16ConstLocation, PairString16ConstValue,
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringFlag,
    PairStringBasicStringSimpleDateFormat, PairU32ConstU32, PairU8SpanDomainDispatcher, PairUsizeConstAllocationNode,
    PairUsizeConstI8, PairUsizeConstUsize, PairUsizeConstWasmCode, PairWasmCodeConst, __exception_guard_noexceptions,
    __make_exception_guard, __private_constructor_tag, pair, piecewise_construct_t,
};
use crate::lib::vector::{
    PinnedObjects, VectorBreakLocation, VectorCallArgument, VectorCallFrame, VectorCallFrame_2,
    VectorChunkedStreamChunk, VectorChunkedStreamChunk_2, VectorCoverageRange, VectorCustomSpaceBase,
    VectorDebugSymbols, VectorDomain_2, VectorEntryPreview, VectorEvacuator, VectorFn_3, VectorFunctionCoverage,
    VectorInternalPropertyDescriptor, VectorLocation, VectorLocationRange, VectorParallelWorkItem,
    VectorPositionTickInfo, VectorPrivatePropertyDescriptor, VectorProfileNode, VectorPropertyDescriptor,
    VectorPropertyPreview, VectorRemoteObject, VectorResolvedBreakpoint, VectorSamplingHeapProfileNode,
    VectorSamplingHeapProfileSample, VectorScavenger, VectorScope, VectorScriptCoverage, VectorScriptPosition,
    VectorSearchMatch_2, VectorUpdatingItem, vector,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{
    HashValueTypeAsyncCompileJob, HashValueTypeBytecodeSequenceNode, HashValueTypeDebugSideTable, HashValueTypeFlag,
    HashValueTypeGeneratorSplitEdge, HashValueTypeHeapObject, HashValueTypeI32UnorderedMap, HashValueTypeI32VectorI32,
    HashValueTypeI32VectorString16, HashValueTypeI8, HashValueTypeIsolateInfo, HashValueTypeNativeModuleInfo,
    HashValueTypeNodeBase, HashValueTypePageMemoryRegion, HashValueTypeSampler,
    HashValueTypeSamplingHeapProfilerSample, HashValueTypeTypedSlots, HashValueTypeU32, HashValueTypeUsizeUsize,
    HashValueTypeV8ConsoleMessageStorage, HashValueTypeValue, HashValueTypeWasmCode, HashValueTypeWeakScriptHandle,
    IsNewGenerationTag, ValueTypeAllocationNode, ValueTypeCalendar, ValueTypeDateTimePatternGenerator,
    ValueTypeDisassemblyCollectorImpl, ValueTypeI32, ValueTypeI32Vector, ValueTypeLocation, ValueTypeNativeModule,
    ValueTypeNode, ValueTypeOpIndex, ValueTypeProtocolPromiseHandler, ValueTypeSimpleDateFormat, ValueTypeTask,
    ValueTypeWasmCode,
};
use crate::src::ast::variables;
use crate::src::ast::ast::{Expression, FunctionLiteral, HoleCheckMode};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::AstModuleRequest;
use crate::src::ast::scopes::Scope;
use crate::src::base::page_allocator;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::free_deleter::FreeDeleter;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{MemoryMappedFile, StackSlot, ThreadPriority};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::region_allocator::RegionAllocator;
use crate::src::base::small_vector::{ParallelItemList, SmallVector};
use crate::src::base::strong_alias::{GCEpoch, StrongAlias};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::Vector;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocator;
use crate::src::baseline::baseline_batch_compiler::{BaselineBatchCompilerJob, ConcurrentBaselineCompiler, JobDispatcher};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::bigint::bigint;
use crate::src::bigint::bigint::PlatformDeleter;
use crate::src::bigint::bigint_internal::Storage;
use crate::src::bigint::tostring::RecursionLevel;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_trace::JsonTraceValue;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{
    AssemblerBuffer, AssemblerOptions, DefaultAssemblerBuffer, ExternalAssemblerBufferImpl, JumpOptimizationInfo,
};
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{
    BackgroundCompileTask, BackgroundDeserializeTask, DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData,
    OptimizedCompilationJob, ScriptStreamingData, SourceStream, TurbofanCompilationJob, UnoptimizedCompilationJob,
};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::assert_scope::{DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler};
use crate::src::common::code_memory_access::StlAllocator;
use crate::src::common::globals::{AllocationSpace, AllocationType, CodeFlushMode, CompactionSpaceKind, Executability};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{InstructionOperand, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{ComputeStateFromManyPredecessorsVote, TopLevelLiveRange};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariableImpl,
};
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristicCandidate;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::{
    CodeAssemblerTurboshaftCompilationJob, NewBytecodeHandlerCompilationJobTSAClosure, PipelineCompilationJob,
    PipelineState, TFDataAndPipeline, TurboshaftAssemblerBuiltinCompilationJob, WasmTurboshaftWrapperCompilationJob,
};
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::operations::{Operation, StoreOp, SwitchOpCase};
use crate::src::compiler::turboshaft::phase::{GraphComponent, PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::{StatsScope, ZoneStats};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{LazyCompileDispatcher, LazyCompileDispatcherJobTask};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutor, OptimizingCompileTaskExecutorCompileTask, OptimizingCompileTaskState,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::debug::debug_interface;
use crate::src::debug::debug::{DisableBreak, TemporaryObjectsTracker};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock, CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::ContextChainElement;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{PropertyIterator, ScopeIterator, SideEffectCheckScope, StackTraceIterator};
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::debug_scope_iterator::DebugScopeIterator;
use crate::src::debug::debug_wasm_objects::DebugWasmScopeIterator;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{CompilationStatistics, PhaseStats};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::diagnostics::perf_jit::PerfJitLogger;
use crate::src::execution::isolate;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::futex_emulation::{
    AsyncState, AsyncWaiterTimeoutTask, FutexManagedObjectWaitList, FutexWaitListNode, ResolveAsyncWaiterPromisesTask,
};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::extensions::cputracemark_extension::CpuTraceMarkExtension;
use crate::src::extensions::externalize_string_extension::ExternalizeStringExtension;
use crate::src::extensions::gc_extension::{AsyncGC, GCExtension, GCOptions};
use crate::src::extensions::statistics_extension::StatisticsExtension;
use crate::src::extensions::trigger_failure_extension::TriggerFailureExtension;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::global_handles::NodeSpace;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesList};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::memory_measurement;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferList, ArrayBufferSweeper, ArrayBufferSweeperSweepingState, ArrayBufferSweeperSweepingType, SweepingJob,
    TreatAllYoungAsPromoted,
};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::collection_barrier::{BackgroundCollectionInterruptTask, CollectionBarrier};
use crate::src::heap::concurrent_marking::{ConcurrentMarking, JobTaskMajor, JobTaskMinor, MinorMarkingState, TaskState};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::concurrent_marker::ConcurrentMarkingTask;
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::{GCInvokerImpl, GCInvokerImplGCTask};
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowingImpl;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::SlotSetDeleter;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::marker::{IncrementalMarkingTask, Marker, MarkerBase, WeakCallbackJobTask};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase};
use crate::src::heap::cppgc_internal::marking_verifier::VerificationVisitor;
use crate::src::heap::cppgc_internal::marking_visitor::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::metric_recorder::MetricRecorder;
use crate::src::heap::cppgc_internal::page_memory::{PageBackend, PageMemoryRegion};
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::{
    ConcurrentSweepTask, FreeHandlerBase, IncrementalSweepTask, SweeperImpl, SweepingOnMutatorThreadObserver,
    SweepingState, SweptPageState,
};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CppgcPlatformAdapter, MetricRecorderAdapter, MinorGCHeapGrowing,
    MoveListenerImpl, SweepingOnMutatorThreadForGlobalHandlesObserver, SweepingOnMutatorThreadForGlobalHandlesScope,
    UnifiedHeapMarker, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::UnifiedHeapVerificationVisitor;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::ConcurrentUnifiedHeapMarkingVisitor;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask;
use crate::src::heap::free_list::{FreeList, SmallBlocksMode};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    ActivateMemoryReducerTask, AllocationTrackerForDebugging, EmbedderStackStateOrigin, EmbedderStackStateScope, Heap,
    HeapObjectsFilter, MemoryPressureInterruptTask, StressConcurrentAllocationTask, StrongRootAllocatorUsize,
    TaskOnContextDispose, UnreachableObjectsFilter,
};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::incremental_marking_job::{IncrementalMarkingJob, IncrementalMarkingJobTask};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{
    AllocatorPolicy, InGCTag, LinearAreaOriginalData, MainAllocator, PagedSpaceAllocatorPolicy,
};
use crate::src::heap::mark_compact::{
    Evacuator, MainMarkingVisitor, MarkCompactCollector, PageEvacuationJob, ParallelClearingJob, ParallelItem,
    PointersUpdatingJob, RememberedSetUpdatingItem, UpdatingItem,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryChunkAllocationResult};
use crate::src::heap::memory_balancer::{HeartbeatTask, MemoryBalancer};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_measurement::{MemoryMeasurement, MemoryMeasurementRequest};
use crate::src::heap::memory_pool::{
    MemoryPool, MemoryPoolConfig, PooledPage, PooledVirtualMemory, PreparePagesTask, ReleasePooledChunksTask,
};
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, LimitBasedMemoryReducerTimerTask, MemoryReducer, MemoryReducerBase, MemoryReducerTimerTask,
};
use crate::src::heap::minor_gc_job::{MinorGCJob, MinorGCJobTask};
use crate::src::heap::minor_mark_sweep::{MinorMarkSweepCollector, YoungGenerationRememberedSetsMarkingWorklist};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::object_stats::ObjectStats;
use crate::src::heap::paged_spaces::{
    CodeSpace, CompactionSpace, DestinationHeap, OldSpace, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, SharedReadOnlySpace};
use crate::src::heap::safepoint::{
    GlobalSafepoint, GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointInterruptTask, GlobalSafepointScope,
    IsolateSafepoint, IsolateSafepointScope, PerClientSafepointData, SafepointKind, SafepointScope,
};
use crate::src::heap::scavenger::{
    QuarantinedPageSweeper, QuarantinedPageSweeperJobTask, ScavengedObjectListEntry, Scavenger, ScavengerCollector,
    ScavengerJobTask,
};
use crate::src::heap::slot_set::{SlotType, TypedSlots};
use crate::src::heap::spaces::{ObjectIterator, Space, SpaceWithLinearArea};
use crate::src::heap::sweeper::{MajorSweeperJob, MinorSweeperJob, Sweeper};
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
use crate::src::heap::weak_object_worklists::{WeakObjects, WeakObjectsLocal};
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitor,
};
use crate::src::ic::ic_stats::ICInfo;
use crate::src::ic::stub_cache::StubCacheEntry;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript, ProtocolPromiseHandler};
use crate::src::inspector::inspected_context::{ContextCollectedCallbacks, InspectedContext, WeakCallbackData};
use crate::src::inspector::remote_object_id::{RemoteCallFrameId, RemoteObjectId};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{EmptyStringBuffer, StringBuffer16, StringBuffer8};
use crate::src::inspector::v8_console::CommandLineAPIScope;
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions};
use crate::src::inspector::v8_debugger_agent_impl::{
    CachedScript, DisassemblyChunk, DisassemblyCollectorImpl, V8DebuggerAgentImpl,
};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    AsyncCallbacks, HeapSnapshotProgress, HeapSnapshotProtocolOptions, HeapSnapshotTask, InspectableHeapObject,
    V8HeapProfilerAgentImpl, V8HeapProfilerAgentImplGCTask,
};
use crate::src::inspector::v8_inspector_impl::{CancelToken, EvaluateScopeTerminateTask, V8InspectorImpl};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_profiler_agent_impl::{ProfileDescriptor, V8ProfilerAgentImpl};
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_runtime_agent_impl::{EvaluateCallbackWrapper, V8RuntimeAgentImpl};
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::inspector::value_mirror::{
    BigIntMirror, EntryMirror, FunctionMirror, InternalPropertyMirror, LocationMirror, NumberMirror, ObjectMirror,
    PrimitiveValueMirror, PrivatePropertyMirror, PropertyMirror, SymbolMirror, ValueMirror,
};
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGeneratorContextScope, PrototypeAssignments};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::interpreter::{BytecodeHandlerData, InterpreterCompilationJob};
use crate::src::json::json_stringifier::FastJsonStringifier;
use crate::src::libplatform::default_foreground_task_runner::{DefaultForegroundTaskRunner, DelayedEntry};
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState, DefaultJobWorker};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunnerWorkerThread,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::logging::log::{
    CodeEventLoggerNameBuffer, JitLogger, LowLevelLogger, PerfBasicLogger, Profiler, SamplingThread, Ticker,
    V8FileLogger,
};
use crate::src::logging::log_file::{LogFile, LogFileMessageBuilder};
use crate::src::logging::metrics::{DelayedEventBase, Recorder, RecorderTask};
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};
use crate::src::maglev::{maglev_graph, maglev_ir};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_concurrent_dispatcher::{MaglevCompilationJob, MaglevConcurrentDispatcherJobTask};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::MaglevPrintingVisitor;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, PropertyKey, ValueNode, VirtualObject};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspectsDeleter};
use crate::src::maglev::maglev_pipeline_statistics::MaglevPipelineStatistics;
use crate::src::maglev::maglev_reducer::PendingSplice;
use crate::src::objects::script;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::module::Module;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::string_forwarding_table::{BlockVector, StringForwardingTable, StringForwardingTableBlock};
use crate::src::objects::string_table::{StringTable, StringTableData};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::parsing::parallel_preparser::{ParallelPreparser, ParallelPreparserJob, ParallelPreparserWorker};
use crate::src::parsing::parse_info::{ParseInfo, UnoptimizedCompileFlags};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::preparse_data_impl::{OnHeapConsumedPreparseData, ZoneConsumedPreparseData, ZonePreparseData};
use crate::src::parsing::preparser::PreParser;
use crate::src::parsing::scanner::{Scanner, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::{
    BufferedCharacterStream, SharedSourceStream, StreamPosition, UnbufferedCharacterStream,
    Utf8ExternalStreamingStreamChunk,
};
use crate::src::profiler::allocation_tracker::{AllocationTracker, AllocationTrackerScriptData};
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerCodeObserver, ProfilerEventsProcessor, ProfilingScope};
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
use crate::src::profiler::heap_snapshot_generator::{
    EntryInfo, HeapEntriesAllocator, HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapObjectsMap,
    HeapSnapshot,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryRareData, CpuProfile, CpuProfileMaxSamplesCallbackTask, CpuProfilesCollection,
    InstructionStreamMap, SourcePositionTable,
};
use crate::src::profiler::profiler_listener::ProfilerListener;
use crate::src::profiler::sampling_heap_profiler::{AllocationNode, SamplingHeapProfiler, SamplingHeapProfilerSample};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tracing_cpu_profiler::{RunInterruptsTask, TracingCpuProfilerImpl};
use crate::src::regexp::regexp_ast::{Lookaround, Tree};
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::regexp::regexp_macro_assembler::RegExpMacroAssembler;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::snapshot::serializer::CodeAddressMap;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SerializableContext;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask, CancelableTaskManager};
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::tasks::task_utils::{CancelableFuncTask, CancelableIdleFuncTask};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::allocation::{Malloced, VirtualMemory};
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::wasm::baseline::liftoff_compiler::{
    DebugSideTableBuilder, DebugSideTableBuilderEntryBuilder, LiftoffCompiler, TraceFunctionExit,
};
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
use crate::src::wasm::compilation_environment::{CompilationEventCallback, CompilationState};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderLiftoffCompiler;
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, AsyncCompileJobCompileTask, AsyncStreamingProcessor, BackgroundCompileJob, CompilationPhase,
    CompilationStateCallback, CompilationUnitBuilder, CompileStep, NonblockingPriorityUnit, QueueImpl,
    TriggerCodeCachingAfterTimeoutTask, ValidateFunctionsStreamingJob,
};
use crate::src::wasm::module_decoder::{DecodedNameSection, ValidateFunctionsTask};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
use crate::src::wasm::module_instantiate::{WrapperCompilationInfo, WriteOutPGOTask};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::streaming_decoder::{
    CallMoreFunctionsCanBeSerializedCallback, DecodeFunctionBody, DecodeFunctionLength, DecodeNumberOfFunctions,
    DecodeSectionID, DecodeSectionLength, DecodeSectionPayload, DecodingState, SectionBuffer, StreamingDecoder,
    StreamingProcessor,
};
use crate::src::wasm::value_type::{CanonicalSig, RefTypeKind};
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::{
    CacheEntry, FastApiData, NativeModule, NativeModuleWireBytesStorage, UnpublishedWasmCode, WasmCode,
};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugInfo, DebugInfoImpl, DebugSideTable, DebugSideTableEntry};
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider;
use crate::src::wasm::wasm_engine::{
    ClearWeakScriptHandleTask, CompilationResultResolver, CurrentGCInfo, InstantiationResultResolver, IsolateInfo,
    LogCodesTask, LogOutstandingCodesForIsolateScriptData, NativeModuleInfo, WasmGCForegroundTask, WeakScriptHandle,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, ImplResolver, InstantiateBytesResultResolver,
    WasmModuleCompilationImpl, WasmStreamingImpl,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, NameMap, WasmExport, WasmModule};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_serialization::{
    DeserializationQueue, DeserializationUnit, DeserializeCodeTask, NativeModuleDeserializer,
};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapInstructionSelectorSum, ZoneMapLess, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetAstRawString;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    Dispatchable, DomainDispatcher, Notification, ProtocolError, Response, WeakPtr,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeferredMessage, IncomingDeferredMessage, OutgoingDeferredMessage,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{PreSerialized, Serializable};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __allocate_at_least(
    __alloc: Ptr<StrongRootAllocatorUsize>,
    __n: usize,
) -> __allocation_result<Ptr<usize>> {
    __allocation_result::new(__alloc.allocate(__n), __n)
}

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
    unsafe fn destroy(this: *mut AllocationGuardAstRawString) { AllocationGuardAstRawString::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardHeapNumberRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardHeapNumberRequest) { AllocationGuardHeapNumberRequest::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardMessageDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardMessageDetails) { AllocationGuardMessageDetails::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncStackTrace) { AllocationGuardAsyncStackTrace::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBasicBlockProfilerData) {
        AllocationGuardBasicBlockProfilerData::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardMemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardMemoryMeasurementRequest) {
        AllocationGuardMemoryMeasurementRequest::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardEntryBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardEntryBuilder) { AllocationGuardEntryBuilder::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardBoolSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBoolSharedPtrEmplace) {
        AllocationGuardBoolSharedPtrEmplace::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardRelativeDateTimeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRelativeDateTimeFormatter) {
        AllocationGuardRelativeDateTimeFormatter::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardLocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardLocalizedNumberFormatter) {
        AllocationGuardLocalizedNumberFormatter::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardStringSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardStringSharedPtrEmplace) {
        AllocationGuardStringSharedPtrEmplace::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8Vector) { AllocationGuardU8Vector::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardFlexibleExternalSourceStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFlexibleExternalSourceStreamChunk) {
        AllocationGuardFlexibleExternalSourceStreamChunk::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardChunkedStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardChunkedStreamChunk) {
        AllocationGuardChunkedStreamChunk::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardChunkedStreamChunk_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardChunkedStreamChunk_2) {
        AllocationGuardChunkedStreamChunk_2::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardUtf8ExternalStreamingStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardUtf8ExternalStreamingStreamChunk) {
        AllocationGuardUtf8ExternalStreamingStreamChunk::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardValue) { AllocationGuardValue::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardImplResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardImplResolver) { AllocationGuardImplResolver::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardWasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmStreaming) { AllocationGuardWasmStreaming::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardU8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8UniqueArray) { AllocationGuardU8UniqueArray::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardAsyncCompilationResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncCompilationResolver) {
        AllocationGuardAsyncCompilationResolver::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardAsyncInstantiateCompileResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncInstantiateCompileResultResolver) {
        AllocationGuardAsyncInstantiateCompileResultResolver::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardCodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCodeCacheForTesting) {
        AllocationGuardCodeCacheForTesting::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardCppgcPlatformAdapter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCppgcPlatformAdapter) {
        AllocationGuardCppgcPlatformAdapter::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardDefaultInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultInSandboxAllocator) {
        AllocationGuardDefaultInSandboxAllocator::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardCounters {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCounters) { AllocationGuardCounters::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardFutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFutexManagedObjectWaitList) {
        AllocationGuardFutexManagedObjectWaitList::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardIcuBreakIteratorWithText {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardIcuBreakIteratorWithText) {
        AllocationGuardIcuBreakIteratorWithText::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardOperationsBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardOperationsBarrier) { AllocationGuardOperationsBarrier::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardWasmDispatchTableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmDispatchTableData) {
        AllocationGuardWasmDispatchTableData::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardOsrHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardOsrHelper) { AllocationGuardOsrHelper::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRecorder) { AllocationGuardRecorder::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardNativeModuleWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardNativeModuleWireBytesStorage) {
        AllocationGuardNativeModuleWireBytesStorage::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardSectionBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardSectionBuffer) { AllocationGuardSectionBuffer::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmModule) { AllocationGuardWasmModule::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardWasmModuleCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmModuleCoverageData) {
        AllocationGuardWasmModuleCoverageData::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmWrapperHandle) { AllocationGuardWasmWrapperHandle::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardDefaultForegroundTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultForegroundTaskRunner) {
        AllocationGuardDefaultForegroundTaskRunner::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardDefaultJobState {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultJobState) { AllocationGuardDefaultJobState::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardDefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultWorkerThreadsTaskRunner) {
        AllocationGuardDefaultWorkerThreadsTaskRunner::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardInjectedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardInjectedScript) { AllocationGuardInjectedScript::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardStackFrame) { AllocationGuardStackFrame::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardV8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardV8DebuggerBarrier) { AllocationGuardV8DebuggerBarrier::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardAsyncCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncCallbacks) { AllocationGuardAsyncCallbacks::destroy(&*this) }
}

impl allocator_traits<StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn deallocate(__a: Ptr<StrongRootAllocatorUsize>, __p: Ptr<usize>, __n: usize) {
        __a.deallocate(__p, __n);
    }
}

impl allocator_traits<allocator<HashNodeScriptData>> {
    #[inline]
    pub unsafe fn construct_i32(
        p1: allocator<HashNodeScriptData>,
        __p: Ptr<pair<i32, AllocationTrackerScriptData>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<i32>>,
        __args_3: Ptr<TupleScript>,
    ) {
        __construct_at_i32_move(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<HashNodePropertyPreview>> {
    #[inline]
    pub unsafe fn construct_string16(
        p1: allocator<HashNodePropertyPreview>,
        __p: Ptr<pair<String16, Ptr<PropertyPreview>>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<String16>>,
        __args_3: tuple_0,
    ) {
        __construct_at_string16_move(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeStringConst>> {
    #[inline]
    pub unsafe fn construct_string_value_type(
        p1: allocator<TreeNodeStringConst>,
        __p: Ptr<pair<string, string>>,
        __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
    ) {
        __construct_at_string_ptr_str(__p, __args);
    }
}

impl allocator_traits<allocator<TreeNodePhaseStats>> {
    #[inline]
    pub unsafe fn construct_string_value_type(
        p1: allocator<TreeNodePhaseStats>,
        __p: Ptr<pair<string, PhaseStats>>,
        __args: Ptr<pair<string, PhaseStats>>,
    ) {
        __construct_at_string_ptr_string(__p, __args);
    }
}

impl AllocatorTraitsHeapObjectTuple {
    #[inline]
    pub unsafe fn construct_heap_object(
        p1: allocator<tuple<TaggedHeapObject, SlotType, usize>>,
        __p: Ptr<tuple<TaggedHeapObject, SlotType, usize>>,
        __args: TaggedHeapObject,
        __args_2: SlotType,
        __args_3: usize,
    ) {
        __construct_at_slot_type(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<BreakLocation>> {
    #[inline]
    pub unsafe fn construct_break_location(
        p1: allocator<BreakLocation>,
        __p: Ptr<BreakLocation>,
        __args: i32,
        __args_2: u32,
        __args_3: BreakLocationType,
    ) {
        __construct_at_u32_ref(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<CoverageBlock>> {
    #[inline]
    pub unsafe fn construct_coverage_block_i32(
        p1: allocator<CoverageBlock>,
        __p: Ptr<CoverageBlock>,
        __args: i32,
        __args_2: i32,
        __args_3: i32,
    ) {
        __construct_at_i32(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_coverage_block_u32(
        p1: allocator<CoverageBlock>,
        __p: Ptr<CoverageBlock>,
        __args: u32,
        __args_2: u32,
        __args_3: u32,
    ) {
        __construct_at_u32(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<FinalizeUnoptimizedCompilationData>> {
    #[inline]
    pub unsafe fn construct_time_delta(
        p1: allocator<FinalizeUnoptimizedCompilationData>,
        __p: Ptr<FinalizeUnoptimizedCompilationData>,
        __args: Ptr<LocalIsolate>,
        __args_2: Handle_2<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) {
        __construct_at_with_5_args::<
            FinalizeUnoptimizedCompilationData,
            Ptr<LocalIsolate>,
            Handle_2<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
            (),
            (),
        >(__p, __args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<SerializableContext>> {
    #[inline]
    pub unsafe fn construct_serializable_context(
        p1: allocator<SerializableContext>,
        __p: Ptr<SerializableContext>,
        __args: Ptr<usize>,
        __args_2: Ptr<SerializeEmbedderFieldsCallback>,
    ) {
        __construct_at_serialize_embedder_fields_callback(__p, __args, __args_2);
    }
}

impl allocator_traits<allocator<Utf8ExternalStreamingStreamChunk>> {
    #[inline]
    pub unsafe fn construct_utf8_external_streaming_stream_chunk(
        p1: allocator<Utf8ExternalStreamingStreamChunk>,
        __p: Ptr<Utf8ExternalStreamingStreamChunk>,
        __args: Ptr<u8>,
        __args_2: usize,
        __args_3: Ptr<StreamPosition>,
    ) {
        __construct_at_usize_ref(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<NonblockingPriorityUnit>> {
    #[inline]
    pub unsafe fn construct_nonblocking_priority_unit(
        p1: allocator<NonblockingPriorityUnit>,
        __p: Ptr<NonblockingPriorityUnit>,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) {
        __construct_at_wasm_compilation_unit(__p, __args, __args_2);
    }
}

impl allocator_traits<allocator<DefaultWorkerThreadsTaskRunner>> {
    #[inline]
    pub unsafe fn construct_0_default_worker_threads_task_runner(
        p1: allocator<DefaultWorkerThreadsTaskRunner>,
        __p: Ptr<DefaultWorkerThreadsTaskRunner>,
        __args: i32,
        __args_2: Option<unsafe fn() -> f64>,
        __args_3: ThreadPriority,
        __args_4: i32,
    ) {
        __construct_at_fn(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl allocator_traits<ZoneAllocator<HashNodeObjectString>> {
    #[inline]
    pub unsafe fn construct_string(
        p1: Ptr<ZoneAllocator<HashNodeObjectString>>,
        __p: Ptr<pair<Handle_2<String>, Handle<Object>>>,
        __args: pair<Handle_2<String>, Handle_2<Cell>>,
    ) {
        __construct_at_string_pair(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>> {
    #[inline]
    pub unsafe fn construct_slot_kind(
        p1: Ptr<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>,
        __p: Ptr<PairSlotKindConst>,
        __args: Ptr<PairSlotKindConst>,
    ) {
        __construct_at_slot_kind_ptr(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_space_statistics(__location: Ptr<SpaceStatistics>) -> Ptr<SpaceStatistics> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_space_statistics_space_statistics(
    __location: Ptr<SpaceStatistics>,
    p1: Ptr<SpaceStatistics>,
) -> Ptr<SpaceStatistics> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_stack_start_scope(
    __location: Ptr<StackStartScope>,
    stack_start: Ptr<rt::c_void>,
) -> Ptr<StackStartScope> {
    __location.construct(stack_start);
    __location
}

#[inline]
pub unsafe fn construct_at_sweeping_state(__location: Ptr<SweepingState>) -> Ptr<SweepingState> {
    *__location.m() = rt::zeroed!(SweepingState);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_swept_page_state(
    __location: Ptr<SweptPageState>,
    p1: Ptr<SweptPageState>,
) -> Ptr<SweptPageState> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_worklist_local(
    __location: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
    other: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
) -> Ptr<WorklistLocal<TaggedHeapObject, 64>> {
    __location.construct_move(other);
    __location
}

#[inline]
pub unsafe fn construct_at_locale(__location: Ptr<Locale>, __args: Ptr<Locale>) -> Ptr<Locale> {
    construct_copy(__location.raw(), __args.raw());
    __location
}

#[inline]
pub unsafe fn construct_at_locale_move(__location: Ptr<Locale>, __args: Ptr<Locale>) -> Ptr<Locale> {
    construct_move(__location.raw(), __args.raw());
    __location
}

#[inline]
pub unsafe fn construct_at(__location: Ptr<MeasureUnit>) -> Ptr<MeasureUnit> {
    construct_8(__location.raw());
    __location
}

#[inline]
pub unsafe fn construct_at_u_display_context(
    __location: Ptr<RelativeDateTimeFormatter>,
    __args: Ptr<Locale>,
    __args_2: Ptr<NumberFormat>,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: Ptr<UErrorCode>,
) -> Ptr<RelativeDateTimeFormatter> {
    construct_with_locale_and_nf_to_adopt(
        __location.raw(),
        __args.raw(),
        __args_2.raw(),
        __args_3,
        __args_4,
        __args_5.raw(),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_unicode_string(
    __location: Ptr<UnicodeString>,
    __args: Ptr<UnicodeString>,
) -> Ptr<UnicodeString> {
    construct_copy_unicode_string(__location.raw(), __args.raw());
    __location
}

#[inline]
pub unsafe fn construct_at_unicode_string_move(
    __location: Ptr<UnicodeString>,
    __args: Ptr<UnicodeString>,
) -> Ptr<UnicodeString> {
    construct_move_unicode_string(__location.raw(), __args.raw());
    __location
}

#[inline]
pub unsafe fn construct_at_localized_number_formatter(
    __location: Ptr<LocalizedNumberFormatter>,
    __args: Ptr<LocalizedNumberFormatter>,
) -> Ptr<LocalizedNumberFormatter> {
    construct_copy_localized_number_formatter(__location.raw(), __args.raw());
    __location
}

#[inline]
pub unsafe fn construct_at_usize(
    __location: Ptr<HashNodeVoidUsize>,
    __hash: usize,
    __na: allocator<HashNodeVoidUsize>,
    __args: usize,
    __args_2: Ptr<rt::c_void>,
) -> Ptr<HashNodeVoidUsize> {
    __location.construct_void(__hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_string(
    __location: Ptr<HashNodeObjectString>,
    __hash: usize,
    __na: Ptr<ZoneAllocator<HashNodeObjectString>>,
    __args: pair<Handle_2<String>, Handle_2<Cell>>,
) -> Ptr<HashNodeObjectString> {
    __location.construct_string(__hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string16_hash_value_type(
    __location: Ptr<HashNodePropertyPreview>,
    __hash: usize,
    __na: allocator<HashNodePropertyPreview>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<String16>>,
    __args_3: tuple_0,
) -> Ptr<HashNodePropertyPreview> {
    __location.construct_string16(__hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_str(
    __location: Ptr<TreeNodeStringConst>,
    __na: allocator<TreeNodeStringConst>,
    __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
) -> Ptr<TreeNodeStringConst> {
    __location.construct_string_value_type_string(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string(
    __location: Ptr<TreeNodePhaseStats>,
    __na: allocator<TreeNodePhaseStats>,
    __args: Ptr<pair<string, PhaseStats>>,
) -> Ptr<TreeNodePhaseStats> {
    __location.construct_string_value_type_phase_stats(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_slot_kind(
    __location: Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>,
    __na: Ptr<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>,
    __args: Ptr<PairSlotKindConst>,
) -> Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>> {
    __location.construct_slot_kind(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_isolate(
    __location: Ptr<TreeNodeDefaultForegroundTaskRunner>,
    __na: allocator<TreeNodeDefaultForegroundTaskRunner>,
    __args: Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
) -> Ptr<TreeNodeDefaultForegroundTaskRunner> {
    __location.construct_isolate(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_top_level_live_range(
    __location: Ptr<TreeNodeComputeStateFromManyPredecessorsVote>,
    __na: Ptr<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
    __args: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
) -> Ptr<TreeNodeComputeStateFromManyPredecessorsVote> {
    __location.construct::<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>, pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, _, _>(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_heap_object(
    __location: Ptr<UnorderedMapMap>,
    __u: Ptr<UnorderedMapMap>,
) -> Ptr<UnorderedMapMap> {
    __location.construct_move(__u);
    __location
}

#[inline]
pub unsafe fn construct_at_microtasks_scope(
    __location: Ptr<MicrotasksScope>,
    isolate: Ptr<Isolate>,
    microtask_queue: Ptr<MicrotaskQueue>,
    type_: MicrotasksScopeType,
) -> Ptr<MicrotasksScope> {
    __location.construct_with_v8_isolate(isolate, microtask_queue, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_wasm_streaming_impl(
    __location: Ptr<WasmStreaming>,
    __args: Ptr<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>>,
) -> Ptr<WasmStreaming> {
    __location.construct(unique_ptr::new_move(__args));
    __location
}

#[inline]
pub unsafe fn construct_at_random_number_generator(
    __location: Ptr<RandomNumberGenerator>,
    seed: isize,
) -> Ptr<RandomNumberGenerator> {
    __location.construct_with_seed(seed);
    __location
}

#[inline]
pub unsafe fn construct_at_op_index_small_vector(
    __location: Ptr<SmallVector<OpIndex, 2>>,
) -> Ptr<SmallVector<OpIndex, 2>> {
    *__location.m() = rt::zeroed!(SmallVector<OpIndex, 2>);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_break_location(
    __location: Ptr<BreakLocation>,
    line_number: i32,
    column_number: i32,
    type_: BreakLocationType,
) -> Ptr<BreakLocation> {
    __location.construct(line_number, column_number, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_side_effect_check_scope(
    __location: Ptr<SideEffectCheckScope>,
    isolate: Ptr<Isolate>,
) -> Ptr<SideEffectCheckScope> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_async_compilation_resolver(
    __location: Ptr<AsyncCompilationResolver>,
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
) -> Ptr<AsyncCompilationResolver> {
    __location.construct(isolate, context, promise_resolver);
    __location
}

#[inline]
pub unsafe fn construct_at_async_instantiate_compile_result_resolver(
    __location: Ptr<AsyncInstantiateCompileResultResolver>,
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
    imports: Local<Value>,
) -> Ptr<AsyncInstantiateCompileResultResolver> {
    __location.construct(isolate, context, promise_resolver, imports);
    __location
}

#[inline]
pub unsafe fn construct_at_default_in_sandbox_allocator(
    __location: Ptr<DefaultInSandboxAllocator>,
    sandbox: Ptr<Sandbox>,
) -> Ptr<DefaultInSandboxAllocator> {
    __location.construct(sandbox);
    __location
}

#[inline]
pub unsafe fn construct_at_part(__location: Ptr<Part>, p1: Ptr<Part>) -> Ptr<Part> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pattern_data(__location: Ptr<PatternData>, p1: Ptr<PatternData>) -> Ptr<PatternData> {
    __location.construct_copy(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_sweeping_on_mutator_thread_for_global_handles_scope(
    __location: Ptr<SweepingOnMutatorThreadForGlobalHandlesScope>,
    isolate: Ptr<isolate::Isolate>,
) -> Ptr<SweepingOnMutatorThreadForGlobalHandlesScope> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_weak_processing_for_global_handles_scope(
    __location: Ptr<WeakProcessingForGlobalHandlesScope>,
    traced_handles: Ptr<TracedHandles>,
) -> Ptr<WeakProcessingForGlobalHandlesScope> {
    __location.construct(traced_handles);
    __location
}

#[inline]
pub unsafe fn construct_at_bit_vector(__location: Ptr<BitVector>, length: i32, zone: Ptr<Zone>) -> Ptr<BitVector> {
    __location.construct_with_length(length, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_compaction_space(
    __location: Ptr<CompactionSpace>,
    heap: Ptr<Heap>,
    id: AllocationSpace,
    executable: Executability,
    compaction_space_kind: CompactionSpaceKind,
    destination_heap: DestinationHeap,
) -> Ptr<CompactionSpace> {
    __location.construct(heap, id, executable, compaction_space_kind, destination_heap);
    __location
}

#[inline]
pub unsafe fn construct_at_counters(__location: Ptr<Counters>, isolate: Ptr<isolate::Isolate>) -> Ptr<Counters> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_deferred_finalization_job_data_isolate(
    __location: Ptr<DeferredFinalizationJobData>,
    __args: Ptr<isolate::Isolate>,
    __args_2: Handle_2<SharedFunctionInfo>,
    __args_3: Ptr<unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>>,
) -> Ptr<DeferredFinalizationJobData> {
    rt::new_at(
        __location,
        DeferredFinalizationJobData::new(__args, DirectHandle::from_handle(__args_2), unique_ptr::new_move(__args_3)),
    )
}

#[inline]
pub unsafe fn construct_at_deferred_finalization_job_data_local_isolate(
    __location: Ptr<DeferredFinalizationJobData>,
    __args: Ptr<LocalIsolate>,
    __args_2: Handle_2<SharedFunctionInfo>,
    __args_3: Ptr<unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>>,
) -> Ptr<DeferredFinalizationJobData> {
    __location.construct(__args, __args_2, unique_ptr::new_move(__args_3));
    __location
}

#[inline]
pub unsafe fn construct_at_disallow_javascript_execution(
    __location: Ptr<DisallowJavascriptExecution>,
) -> Ptr<DisallowJavascriptExecution> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_disallow_side_effects_in_interrupt_handler(
    __location: Ptr<DisallowSideEffectsInInterruptHandler>,
    isolate: Ptr<isolate::Isolate>,
) -> Ptr<DisallowSideEffectsInInterruptHandler> {
    __location.construct_with_isolate(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_embedder_stack_state_scope(
    __location: Ptr<EmbedderStackStateScope>,
    heap: Ptr<Heap>,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> Ptr<EmbedderStackStateScope> {
    __location.construct(heap, origin, stack_state);
    __location
}

#[inline]
pub unsafe fn construct_at_u16(
    __location: Ptr<FastJsonStringifier<u16>>,
    isolate: Ptr<isolate::Isolate>,
) -> Ptr<FastJsonStringifier<u16>> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_feedback_nexus(
    __location: Ptr<FeedbackNexus>,
    isolate: Ptr<isolate::Isolate>,
    vector: Handle_2<FeedbackVector>,
    slot: FeedbackSlot,
) -> Ptr<FeedbackNexus> {
    __location.construct(isolate, vector, slot);
    __location
}

#[inline]
pub unsafe fn construct_at_finalize_unoptimized_compilation_data(
    __location: Ptr<FinalizeUnoptimizedCompilationData>,
    isolate: Ptr<LocalIsolate>,
    function_handle: Handle_2<SharedFunctionInfo>,
    coverage_info: MaybeHandle<CoverageInfo>,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) -> Ptr<FinalizeUnoptimizedCompilationData> {
    __location.construct(isolate, function_handle, coverage_info, time_taken_to_execute, time_taken_to_finalize);
    __location
}

#[inline]
pub unsafe fn construct_at_global_safepoint_scope(
    __location: Ptr<GlobalSafepointScope>,
    initiator: Ptr<isolate::Isolate>,
) -> Ptr<GlobalSafepointScope> {
    __location.construct(initiator);
    __location
}

#[inline]
pub unsafe fn construct_at_handler_table(
    __location: Ptr<HandlerTable>,
    bytecode_array: Tagged<BytecodeArray>,
) -> Ptr<HandlerTable> {
    __location.construct_from_bytecode_array(bytecode_array);
    __location
}

#[inline]
pub unsafe fn construct_at_heap_entry(
    __location: Ptr<HeapEntry>,
    snapshot: Ptr<HeapSnapshot>,
    index: i32,
    type_: HeapEntryType,
    name: Ptr<i8>,
    id: u32,
    self_size: usize,
    trace_node_id: u32,
) -> Ptr<HeapEntry> {
    __location.construct(snapshot, index, type_, name, id, self_size, trace_node_id);
    __location
}

#[inline]
pub unsafe fn construct_at_heap_graph_edge_i32(
    __location: Ptr<HeapGraphEdge>,
    type_: HeapGraphEdgeType,
    index: i32,
    from: Ptr<HeapEntry>,
    to: Ptr<HeapEntry>,
) -> Ptr<HeapGraphEdge> {
    __location.construct_with_index(type_, index, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_heap_graph_edge_str(
    __location: Ptr<HeapGraphEdge>,
    type_: HeapGraphEdgeType,
    name: Ptr<i8>,
    from: Ptr<HeapEntry>,
    to: Ptr<HeapEntry>,
) -> Ptr<HeapGraphEdge> {
    __location.construct(type_, name, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_ic_info(__location: Ptr<ICInfo>) -> Ptr<ICInfo> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_break_iterator(
    __location: Ptr<IcuBreakIteratorWithText>,
    __args: Ptr<unique_ptr<BreakIterator, default_delete<BreakIterator>>>,
) -> Ptr<IcuBreakIteratorWithText> {
    __location.construct(unique_ptr::new_move(__args));
    __location
}

#[inline]
pub unsafe fn construct_at_icu_break_iterator_with_text(
    __location: Ptr<IcuBreakIteratorWithText>,
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<unique_ptr<BreakIterator, default_delete<BreakIterator>>>,
    __args_3: Ptr<DirectHandle<String>>,
) -> Ptr<IcuBreakIteratorWithText> {
    __location.construct_with_isolate(__args, unique_ptr::new_move(__args_2), *__args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_isolate_safepoint_scope(
    __location: Ptr<IsolateSafepointScope>,
    heap: Ptr<Heap>,
) -> Ptr<IsolateSafepointScope> {
    __location.construct(heap);
    __location
}

#[inline]
pub unsafe fn construct_at_linear_area_original_data(
    __location: Ptr<LinearAreaOriginalData>,
) -> Ptr<LinearAreaOriginalData> {
    *__location.m() = rt::zeroed!(LinearAreaOriginalData);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_main_allocator_local_heap(
    __location: Ptr<MainAllocator>,
    heap: Ptr<LocalHeap>,
    space: Ptr<SpaceWithLinearArea>,
    is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
    allocation_info: Ptr<LinearAllocationArea>,
) -> Ptr<MainAllocator> {
    __location.construct_with_local_heap(heap, space, is_new_generation, allocation_info);
    __location
}

#[inline]
pub unsafe fn construct_at_main_allocator_heap(
    __location: Ptr<MainAllocator>,
    heap: Ptr<Heap>,
    space: Ptr<SpaceWithLinearArea>,
    p3: InGCTag,
) -> Ptr<MainAllocator> {
    __location.construct(heap, space, p3);
    __location
}

#[inline]
pub unsafe fn construct_at_marking_worklists(
    __location: Ptr<MarkingWorklistsLocal>,
    __args: Ptr<MarkingWorklists>,
) -> Ptr<MarkingWorklistsLocal> {
    __location.construct(__args, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    __location
}

#[inline]
pub unsafe fn construct_at_memory_chunk_allocation_result(
    __location: Ptr<MemoryChunkAllocationResult>,
    p1: Ptr<MemoryChunkAllocationResult>,
) -> Ptr<MemoryChunkAllocationResult> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pooled_virtual_memory(
    __location: Ptr<PooledVirtualMemory>,
    p1: Ptr<PooledVirtualMemory>,
) -> Ptr<PooledVirtualMemory> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_of_stream(__location: Ptr<OFStream>, f: Ptr<IOFILE>) -> Ptr<OFStream> {
    __location.construct(f);
    __location
}

#[inline]
pub unsafe fn construct_at_operations_barrier(__location: Ptr<OperationsBarrier>) -> Ptr<OperationsBarrier> {
    *__location.m() = rt::zeroed!(OperationsBarrier);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_parked_mutex_guard(
    __location: Ptr<ParkedMutexGuard>,
    local_isolate: Ptr<LocalIsolate>,
    mutex: Ptr<Mutex>,
) -> Ptr<ParkedMutexGuard> {
    __location.construct(local_isolate, mutex);
    __location
}

#[inline]
pub unsafe fn construct_at_per_client_safepoint_data_isolate(
    __location: Ptr<PerClientSafepointData>,
    isolate: Ptr<isolate::Isolate>,
) -> Ptr<PerClientSafepointData> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_per_client_safepoint_data_per_client_safepoint_data(
    __location: Ptr<PerClientSafepointData>,
    p1: Ptr<PerClientSafepointData>,
) -> Ptr<PerClientSafepointData> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pooled_page(__location: Ptr<PooledPage>, p1: Ptr<PooledPage>) -> Ptr<PooledPage> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pre_parser(
    __location: Ptr<PreParser>,
    zone: Ptr<Zone>,
    scanner: Ptr<Scanner>,
    stack_limit: usize,
    ast_value_factory: Ptr<AstValueFactory>,
    pending_error_handler: Ptr<PendingCompilationErrorHandler>,
    runtime_call_stats: Ptr<RuntimeCallStats>,
    v8_file_logger: Ptr<V8FileLogger>,
    flags: UnoptimizedCompileFlags,
    parsing_on_main_thread: bool,
) -> Ptr<PreParser> {
    __location.construct(
        zone,
        scanner,
        stack_limit,
        ast_value_factory,
        pending_error_handler,
        runtime_call_stats,
        v8_file_logger,
        flags,
        parsing_on_main_thread,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_safepoint_scope(
    __location: Ptr<SafepointScope>,
    initiator: Ptr<isolate::Isolate>,
    p2: GlobalSafepointForSharedSpaceIsolateTag,
) -> Ptr<SafepointScope> {
    __location.construct_global_safepoint_for_shared_space_isolate_tag(initiator, p2);
    __location
}

#[inline]
pub unsafe fn construct_at_stdout_stream(__location: Ptr<StdoutStream>) -> Ptr<StdoutStream> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_virtual_memory(
    __location: Ptr<VirtualMemory>,
    other: Ptr<VirtualMemory>,
) -> Ptr<VirtualMemory> {
    __location.construct_move(other);
    __location
}

#[inline]
pub unsafe fn construct_at_zone(
    __location: Ptr<Zone>,
    allocator: Ptr<AccountingAllocator>,
    name: Ptr<i8>,
) -> Ptr<Zone> {
    __location.construct(allocator, name);
    __location
}

#[inline]
pub unsafe fn construct_at_op_index_zone_absl_flat_hash_map(
    __location: Ptr<ZoneAbslFlatHashMapInstructionSelectorSum>,
    zone: Ptr<Zone>,
    bucket_count: usize,
) -> Ptr<ZoneAbslFlatHashMapInstructionSelectorSum> {
    __location.construct(zone, bucket_count);
    __location
}

#[inline]
pub unsafe fn construct_at_i32_i32(
    __location: Ptr<ZoneMapLess<i32, i32>>,
    p1: Ptr<ZoneMapLess<i32, i32>>,
) -> Ptr<ZoneMapLess<i32, i32>> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_i32_zone(
    __location: Ptr<ZoneMapLess<i32, i32>>,
    zone: Ptr<Zone>,
) -> Ptr<ZoneMapLess<i32, i32>> {
    __location.construct(zone);
    __location
}

#[inline]
pub unsafe fn construct_at_variable_move(
    __location: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
    other: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
) -> Ptr<ZoneVector<pair<Variable, OpIndex>>> {
    __location.construct_move(other);
    __location
}

#[inline]
pub unsafe fn construct_at_variable(
    __location: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
    other: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
) -> Ptr<ZoneVector<pair<Variable, OpIndex>>> {
    __location.construct_copy(other);
    __location
}

#[inline]
pub unsafe fn construct_at_bytecode_offset_iterator(
    __location: Ptr<BytecodeOffsetIterator>,
    mapping_table: Handle_2<TrustedByteArray>,
    bytecodes: Handle_2<BytecodeArray>,
) -> Ptr<BytecodeOffsetIterator> {
    __location.construct(mapping_table, bytecodes);
    __location
}

#[inline]
pub unsafe fn construct_at_tf_data_and_pipeline(
    __location: Ptr<TFDataAndPipeline>,
    job: Ptr<CodeAssemblerCompilationJob>,
) -> Ptr<TFDataAndPipeline> {
    __location.construct(job);
    __location
}

#[inline]
pub unsafe fn construct_at_node_origin_table(
    __location: Ptr<NodeOriginTable>,
    graph: Ptr<TFGraph>,
) -> Ptr<NodeOriginTable> {
    __location.construct(graph);
    __location
}

#[inline]
pub unsafe fn construct_at_osr_helper(
    __location: Ptr<OsrHelper>,
    info: Ptr<OptimizedCompilationInfo>,
) -> Ptr<OsrHelper> {
    __location.construct(info);
    __location
}

#[inline]
pub unsafe fn construct_at_pipeline_state(
    __location: Ptr<PipelineState>,
    isolate: Ptr<isolate::Isolate>,
    compilation_info: Ptr<OptimizedCompilationInfo>,
    zone_stats: Ptr<ZoneStats>,
    pipeline_statistics: Ptr<TurbofanPipelineStatistics>,
) -> Ptr<PipelineState> {
    __location.construct(isolate, compilation_info, zone_stats, pipeline_statistics);
    __location
}

#[inline]
pub unsafe fn construct_at_operation_state_liveness(
    __location: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
    p1: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
) -> Ptr<FixedOpIndexSidetable<OperationStateLiveness>> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_memory_analyzer(
    __location: Ptr<MemoryAnalyzer>,
    data: Ptr<PipelineData>,
    phase_zone: Ptr<Zone>,
    input_graph: Ptr<Graph>,
    allocation_folding: AllocationFolding,
    is_wasm: bool,
) -> Ptr<MemoryAnalyzer> {
    __location.construct(data, phase_zone, input_graph, allocation_folding, is_wasm);
    __location
}

#[inline]
pub unsafe fn construct_at_pipeline_data(
    __location: Ptr<PipelineData>,
    zone_stats: Ptr<ZoneStats>,
    pipeline_kind: TurboshaftPipelineKind,
    isolate: Ptr<isolate::Isolate>,
    info: Ptr<OptimizedCompilationInfo>,
    assembler_options: Ptr<AssemblerOptions>,
    start_source_position: i32,
) -> Ptr<PipelineData> {
    __location.construct(zone_stats, pipeline_kind, isolate, info, assembler_options, start_source_position);
    __location
}

#[inline]
pub unsafe fn construct_at_use_map(__location: Ptr<UseMap>, graph: Ptr<Graph>, zone: Ptr<Zone>) -> Ptr<UseMap> {
    __location.construct(graph, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_zone_with_name(
    __location: Ptr<GraphComponent>,
    __args: Ptr<ZoneWithName>,
) -> Ptr<GraphComponent> {
    rt::object!(t = ZoneWithName::construct_move(__args));
    __location.construct(t);
    __location
}

#[inline]
pub unsafe fn construct_at_context_scope(
    __location: Ptr<BytecodeGeneratorContextScope>,
    generator: Ptr<BytecodeGenerator>,
    scope: Ptr<Scope>,
    outer_context_reg: Register,
) -> Ptr<BytecodeGeneratorContextScope> {
    __location.construct(generator, scope, outer_context_reg);
    __location
}

#[inline]
pub unsafe fn construct_at_maglev_graph_labeller_scope(
    __location: Ptr<MaglevGraphLabellerScope>,
    graph_labeller: Ptr<MaglevGraphLabeller>,
) -> Ptr<MaglevGraphLabellerScope> {
    __location.construct(graph_labeller);
    __location
}

#[inline]
pub unsafe fn construct_at_pending_splice(
    __location: Ptr<PendingSplice<MaglevGraphOptimizer>>,
    p1: Ptr<PendingSplice<MaglevGraphOptimizer>>,
) -> Ptr<PendingSplice<MaglevGraphOptimizer>> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_recorder(__location: Ptr<Recorder>) -> Ptr<Recorder> {
    *__location.m() = rt::zeroed!(Recorder);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_trace_function_exit(
    __location: Ptr<TraceFunctionExit>,
    compiler: Ptr<LiftoffCompiler>,
    decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
) -> Ptr<TraceFunctionExit> {
    __location.construct(compiler, decoder);
    __location
}

#[inline]
pub unsafe fn construct_at_u8(
    __location: Ptr<NativeModuleWireBytesStorage>,
    __args: Ptr<shared_ptr<UniqueArray<u8>>>,
) -> Ptr<NativeModuleWireBytesStorage> {
    rt::new_at(__location, NativeModuleWireBytesStorage::new(shared_ptr::new_move(__args)))
}

#[inline]
pub unsafe fn construct_at_name_map(__location: Ptr<NameMap>, other: Ptr<NameMap>) -> Ptr<NameMap> {
    __location.construct_move(other);
    __location
}

#[inline]
pub unsafe fn construct_at_cached_debugging_code(
    __location: Ptr<CachedDebuggingCode>,
    p1: Ptr<CachedDebuggingCode>,
) -> Ptr<CachedDebuggingCode> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_unpublished_wasm_code(
    __location: Ptr<UnpublishedWasmCode>,
    __args: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __args_2: Ptr<unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>>,
) -> Ptr<UnpublishedWasmCode> {
    rt::new_at(__location, {
        let mut v = rt::room!(UnpublishedWasmCode);
        v.code = unique_ptr::new_move(__args);
        v.assumptions = unique_ptr::new_move(__args_2);
        v.for_deopt = false;
        v
    })
}

#[inline]
pub unsafe fn construct_at_wasm_compilation_result(
    __location: Ptr<WasmCompilationResult>,
    p1: Ptr<WasmCompilationResult>,
) -> Ptr<WasmCompilationResult> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_wasm_module(__location: Ptr<WasmModule>) -> Ptr<WasmModule> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_wasm_module_coverage_data(
    __location: Ptr<WasmModuleCoverageData>,
    declared_function_count: u32,
) -> Ptr<WasmModuleCoverageData> {
    __location.construct(declared_function_count);
    __location
}

#[inline]
pub unsafe fn construct_at_wasm_wrapper_handle(
    __location: Ptr<WasmWrapperHandle>,
    addr: usize,
    signature_hash: usize,
) -> Ptr<WasmWrapperHandle> {
    __location.construct(addr, signature_hash);
    __location
}

#[inline]
pub unsafe fn construct_at_default_foreground_task_runner(
    __location: Ptr<DefaultForegroundTaskRunner>,
    idle_task_support: IdleTaskSupport,
    time_function: Option<unsafe fn() -> f64>,
) -> Ptr<DefaultForegroundTaskRunner> {
    __location.construct(idle_task_support, time_function);
    __location
}

#[inline]
pub unsafe fn construct_at_usize_2(
    __location: Ptr<DefaultJobState>,
    __args: Ptr<Platform>,
    __args_2: Ptr<unique_ptr<JobTask, default_delete<JobTask>>>,
    __args_3: Ptr<TaskPriority>,
    __args_4: Ptr<usize>,
) -> Ptr<DefaultJobState> {
    __location.construct(__args, unique_ptr::new_move(__args_2), *__args_3, *__args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_default_worker_threads_task_runner(
    __location: Ptr<DefaultWorkerThreadsTaskRunner>,
    thread_pool_size: u32,
    time_function: Option<unsafe fn() -> f64>,
    priority: ThreadPriority,
    thread_isolation_key: i32,
) -> Ptr<DefaultWorkerThreadsTaskRunner> {
    __location.construct(thread_pool_size, time_function, priority, thread_isolation_key);
    __location
}

#[inline]
pub unsafe fn construct_at_injected_script(
    __location: Ptr<InjectedScript>,
    p1: Ptr<InspectedContext>,
    session_id: i32,
) -> Ptr<InjectedScript> {
    __location.construct(p1, session_id);
    __location
}

#[inline]
pub unsafe fn construct_at_stack_frame(
    __location: Ptr<StackFrame>,
    function_name: Ptr<String16>,
    script_id: i32,
    source_url: Ptr<String16>,
    line_number: i32,
    column_number: i32,
    has_source_url_comment: bool,
    is_script_opaque: bool,
) -> Ptr<StackFrame> {
    __location.construct(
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
pub unsafe fn construct_at_string16(__location: Ptr<String16>, characters: Ptr<i8>) -> Ptr<String16> {
    __location.construct_from_str(characters);
    __location
}

#[inline]
pub unsafe fn construct_at_string16_usize(
    __location: Ptr<String16>,
    characters: Ptr<i8>,
    size: usize,
) -> Ptr<String16> {
    __location.construct_str(characters, size);
    __location
}

#[inline]
pub unsafe fn construct_at_v8_debugger_barrier(
    __location: Ptr<V8DebuggerBarrier>,
    client: Ptr<V8InspectorClient>,
    context_group_id: i32,
) -> Ptr<V8DebuggerBarrier> {
    __location.construct(client, context_group_id);
    __location
}

#[inline]
pub unsafe fn construct_at_async_callbacks(__location: Ptr<AsyncCallbacks>) -> Ptr<AsyncCallbacks> {
    *__location.m() = rt::zeroed!(AsyncCallbacks);
    __location.construct();
    __location
}

#[inline]
pub unsafe fn construct_at_v8_stack_trace_id(__location: Ptr<V8StackTraceId>) -> Ptr<V8StackTraceId> {
    __location.construct();
    __location
}

#[inline]
pub unsafe fn __construct_at_bool_ptr(__location: Ptr<bool>) -> Ptr<bool> { construct_at_with_value(__location, false) }

#[inline]
pub unsafe fn __construct_at_bool_flag_value(__location: Ptr<bool>, __args: FlagValue<bool>) -> Ptr<bool> {
    construct_at_with_value(__location, __args.to_value())
}

#[inline]
pub unsafe fn __construct_at_i8_ptr(__location: Ptr<i8>) -> Ptr<i8> { construct_at_with_value(__location, 0) }

#[inline]
pub unsafe fn __construct_at_space_statistics(
    __location: Ptr<SpaceStatistics>,
    __args: Ptr<SpaceStatistics>,
) -> Ptr<SpaceStatistics> {
    construct_at_space_statistics_space_statistics(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_stack_start_scope(
    __location: Ptr<StackStartScope>,
    __args: StackSlot,
) -> Ptr<StackStartScope> {
    construct_at_stack_start_scope(__location, __args.to_void_ptr())
}

#[inline]
pub unsafe fn __construct_at_swept_page_state(
    __location: Ptr<SweptPageState>,
    __args: Ptr<SweptPageState>,
) -> Ptr<SweptPageState> {
    construct_at_swept_page_state(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f64(__location: Ptr<f64>, __args: i32) -> Ptr<f64> {
    construct_at_with_value(__location, __args as f64)
}

#[inline]
pub unsafe fn __construct_at_worklist_local(
    __location: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
    __args: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
) -> Ptr<WorklistLocal<TaggedHeapObject, 64>> {
    construct_at_worklist_local(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_ptr(__location: Ptr<i32>) -> Ptr<i32> { construct_at_with_value(__location, 0) }

#[inline]
pub unsafe fn __construct_at_isize(__location: Ptr<isize>) -> Ptr<isize> { construct_at_with_value(__location, 0) }

#[inline]
pub unsafe fn __construct_at_usize_hash_value_type_i32(
    __location: Ptr<HashNodeVoidUsize>,
    __args: i32,
    __args_2: allocator<HashNodeVoidUsize>,
    __args_3: usize,
    __args_4: Ptr<rt::c_void>,
) -> Ptr<HashNodeVoidUsize> {
    construct_at_usize(__location, __args as usize, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_usize_hash_value_type_usize(
    __location: Ptr<HashNodeVoidUsize>,
    __args: usize,
    __args_2: allocator<HashNodeVoidUsize>,
    __args_3: usize,
    __args_4: Ptr<rt::c_void>,
) -> Ptr<HashNodeVoidUsize> {
    construct_at_usize(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_hash_value_type_i32(
    __location: Ptr<HashNodeObjectString>,
    __args: i32,
    __args_2: Ptr<ZoneAllocator<HashNodeObjectString>>,
    __args_3: pair<Handle_2<String>, Handle_2<Cell>>,
) -> Ptr<HashNodeObjectString> {
    construct_at_string(__location, __args as usize, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_hash_value_type_usize(
    __location: Ptr<HashNodeObjectString>,
    __args: usize,
    __args_2: Ptr<ZoneAllocator<HashNodeObjectString>>,
    __args_3: pair<Handle_2<String>, Handle_2<Cell>>,
) -> Ptr<HashNodeObjectString> {
    construct_at_string(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string16_hash_value_type_i32(
    __location: Ptr<HashNodePropertyPreview>,
    __args: i32,
    __args_2: allocator<HashNodePropertyPreview>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<Ptr<String16>>,
    __args_5: tuple_0,
) -> Ptr<HashNodePropertyPreview> {
    construct_at_string16_hash_value_type(__location, __args as usize, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_string16_hash_value_type_usize(
    __location: Ptr<HashNodePropertyPreview>,
    __args: usize,
    __args_2: allocator<HashNodePropertyPreview>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<Ptr<String16>>,
    __args_5: tuple_0,
) -> Ptr<HashNodePropertyPreview> {
    construct_at_string16_hash_value_type(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_u32_list_node_base(
    __location: Ptr<__list_node<u32>>,
    __args: Ptr<__list_node_base<u32>>,
    __args_2: Ptr<__list_node_base<u32>>,
) -> Ptr<__list_node<u32>> {
    construct_at_with_value(__location, __list_node::<u32>::new_u32(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_lookaround(
    __location: Ptr<__list_node<Ptr<Lookaround>>>,
    __args: Ptr<__list_node_base<Ptr<Lookaround>>>,
    __args_2: Ptr<__list_node_base<Ptr<Lookaround>>>,
) -> Ptr<__list_node<Ptr<Lookaround>>> {
    construct_at_with_value(__location, __list_node::<Ptr<Lookaround>>::new_lookaround(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_str_pair(
    __location: Ptr<TreeNodeStringConst>,
    __args: allocator<TreeNodeStringConst>,
    __args_2: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
) -> Ptr<TreeNodeStringConst> {
    construct_at_string_str(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_string_pair_2(
    __location: Ptr<TreeNodePhaseStats>,
    __args: allocator<TreeNodePhaseStats>,
    __args_2: Ptr<pair<string, PhaseStats>>,
) -> Ptr<TreeNodePhaseStats> {
    construct_at_string_string(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_slot_kind_ref(
    __location: Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>,
    __args: Ptr<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>,
    __args_2: Ptr<PairSlotKindConst>,
) -> Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>> {
    construct_at_slot_kind(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_isolate_pair(
    __location: Ptr<TreeNodeDefaultForegroundTaskRunner>,
    __args: allocator<TreeNodeDefaultForegroundTaskRunner>,
    __args_2: Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
) -> Ptr<TreeNodeDefaultForegroundTaskRunner> {
    construct_at_isolate(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_top_level_live_range(
    __location: Ptr<TreeNodeComputeStateFromManyPredecessorsVote>,
    __args: Ptr<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
    __args_2: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
) -> Ptr<TreeNodeComputeStateFromManyPredecessorsVote> {
    construct_at_top_level_live_range(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_i32_move(
    __location: Ptr<pair<i32, AllocationTrackerScriptData>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<i32>>,
    __args_3: Ptr<TupleScript>,
) -> Ptr<pair<i32, AllocationTrackerScriptData>> {
    construct_at_with_value_piecewise_construct_t_tuple(__location, __args, __args_2, *__args_3)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_str(
    __location: Ptr<pair<string, string>>,
    __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
) -> Ptr<pair<string, string>> {
    construct_at_with_value(__location, pair::<string, string>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: Ptr<pair<string, string>>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<pair<string, string>> {
    construct_at_with_value(__location, pair::<string, string>::with_t1_string_basic_string(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string_ptr_string(
    __location: Ptr<pair<string, PhaseStats>>,
    __args: Ptr<pair<string, PhaseStats>>,
) -> Ptr<pair<string, PhaseStats>> {
    construct_at_with_value(__location, pair::<string, PhaseStats>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_slot_kind_ptr(
    __location: Ptr<PairSlotKindConst>,
    __args: Ptr<PairSlotKindConst>,
) -> Ptr<PairSlotKindConst> {
    construct_at_with_value(__location, PairSlotKindConst::from_pair_copy_3(__args))
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: Ptr<pair<Handle_2<String>, Handle<Object>>>,
    __args: pair<Handle_2<String>, Handle_2<Cell>>,
) -> Ptr<pair<Handle_2<String>, Handle<Object>>> {
    construct_at_with_value(__location, pair::<Handle_2<String>, Handle<Object>>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_string16_move(
    __location: Ptr<pair<String16, Ptr<PropertyPreview>>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<String16>>,
    __args_3: tuple_0,
) -> Ptr<pair<String16, Ptr<PropertyPreview>>> {
    construct_at_with_value(
        __location,
        pair::<String16, Ptr<PropertyPreview>>::with_pc_property_preview(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_slot_type(
    __location: Ptr<tuple<TaggedHeapObject, SlotType, usize>>,
    __args: TaggedHeapObject,
    __args_2: SlotType,
    __args_3: usize,
) -> Ptr<tuple<TaggedHeapObject, SlotType, usize>> {
    construct_at_with_value(__location, tuple::with_3_values_0(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_updating_item(
    __location: Ptr<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
    __args: Ptr<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>,
) -> Ptr<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>> {
    construct_at_with_value(
        __location,
        unique_ptr::<UpdatingItem, default_delete<UpdatingItem>>::from_unique_ptr(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_heap_object(
    __location: Ptr<UnorderedMapMap>,
    __args: Ptr<UnorderedMapMap>,
) -> Ptr<UnorderedMapMap> {
    construct_at_heap_object(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fn_pair(__location: Ptr<VectorFn_3>, __args: Ptr<VectorFn_3>) -> Ptr<VectorFn_3> {
    construct_at_with_value(__location, VectorFn_3::new_copy_vector_3(__args))
}

#[inline]
pub unsafe fn __construct_at_unit_value(__location: Ptr<UnitValue>, __args: Unit) -> Ptr<UnitValue> {
    construct_at_with_value(__location, __args.to_unit_value())
}

#[inline]
pub unsafe fn __construct_at_u8_u16(__location: Ptr<u8>, __args: u16) -> Ptr<u8> {
    construct_at_with_value(__location, __args as u8)
}

#[inline]
pub unsafe fn __construct_at_u8_u8(__location: Ptr<u8>) -> Ptr<u8> { construct_at_with_value(__location, 0) }

#[inline]
pub unsafe fn __construct_at_u32_ptr(__location: Ptr<u32>) -> Ptr<u32> { construct_at_with_value(__location, 0) }

#[inline]
pub unsafe fn __construct_at_usize_ptr_i32(__location: Ptr<usize>, __args: i32) -> Ptr<usize> {
    construct_at_with_value(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_u32(__location: Ptr<usize>, __args: u32) -> Ptr<usize> {
    construct_at_with_value(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_usize(__location: Ptr<usize>) -> Ptr<usize> {
    construct_at_with_value(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_mutex_guard(__location: Ptr<MutexGuard>, __args: Ptr<Mutex>) -> Ptr<MutexGuard> {
    construct_at_with_value(__location, MutexGuard::from_mutex(__args))
}

#[inline]
pub unsafe fn __construct_at_random_number_generator_isize(
    __location: Ptr<RandomNumberGenerator>,
    __args: isize,
) -> Ptr<RandomNumberGenerator> {
    construct_at_random_number_generator(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_random_number_generator_i32(
    __location: Ptr<RandomNumberGenerator>,
    __args: FlagValue<i32>,
) -> Ptr<RandomNumberGenerator> {
    construct_at_random_number_generator(__location, __args.to_value() as isize)
}

#[inline]
pub unsafe fn __construct_at_u32_ref(
    __location: Ptr<BreakLocation>,
    __args: i32,
    __args_2: u32,
    __args_3: BreakLocationType,
) -> Ptr<BreakLocation> {
    construct_at_break_location(__location, __args, __args_2 as i32, __args_3)
}

#[inline]
pub unsafe fn __construct_at_side_effect_check_scope(
    __location: Ptr<SideEffectCheckScope>,
    __args: Ptr<Isolate>,
) -> Ptr<SideEffectCheckScope> {
    construct_at_side_effect_check_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_default_in_sandbox_allocator(
    __location: Ptr<DefaultInSandboxAllocator>,
    __args: Ptr<Sandbox>,
) -> Ptr<DefaultInSandboxAllocator> {
    construct_at_default_in_sandbox_allocator(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_part(__location: Ptr<Part>, __args: Ptr<Part>) -> Ptr<Part> {
    construct_at_part(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_sweeping_on_mutator_thread_for_global_handles_scope(
    __location: Ptr<SweepingOnMutatorThreadForGlobalHandlesScope>,
    __args: Ptr<isolate::Isolate>,
) -> Ptr<SweepingOnMutatorThreadForGlobalHandlesScope> {
    construct_at_sweeping_on_mutator_thread_for_global_handles_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_weak_processing_for_global_handles_scope(
    __location: Ptr<WeakProcessingForGlobalHandlesScope>,
    __args: Ptr<TracedHandles>,
) -> Ptr<WeakProcessingForGlobalHandlesScope> {
    construct_at_weak_processing_for_global_handles_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_counters(__location: Ptr<Counters>, __args: Ptr<isolate::Isolate>) -> Ptr<Counters> {
    construct_at_counters(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32(
    __location: Ptr<CoverageBlock>,
    __args: i32,
    __args_2: i32,
    __args_3: i32,
) -> Ptr<CoverageBlock> {
    construct_at_with_value(__location, CoverageBlock::with_start(__args, __args_2, __args_3 as u32))
}

#[inline]
pub unsafe fn __construct_at_u32(
    __location: Ptr<CoverageBlock>,
    __args: u32,
    __args_2: u32,
    __args_3: u32,
) -> Ptr<CoverageBlock> {
    construct_at_with_value(__location, CoverageBlock::with_start(__args as i32, __args_2 as i32, __args_3))
}

#[inline]
pub unsafe fn __construct_at_coverage_function(
    __location: Ptr<CoverageFunction>,
    __args: Ptr<CoverageFunction>,
) -> Ptr<CoverageFunction> {
    construct_at_with_value(__location, CoverageFunction::new_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_context_chain_element(
    __location: Ptr<ContextChainElement>,
    __args: Ptr<ContextChainElement>,
) -> Ptr<ContextChainElement> {
    construct_at_with_value(__location, ContextChainElement::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_disallow_side_effects_in_interrupt_handler(
    __location: Ptr<DisallowSideEffectsInInterruptHandler>,
    __args: Ptr<isolate::Isolate>,
) -> Ptr<DisallowSideEffectsInInterruptHandler> {
    construct_at_disallow_side_effects_in_interrupt_handler(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_u16(
    __location: Ptr<FastJsonStringifier<u16>>,
    __args: Ptr<isolate::Isolate>,
) -> Ptr<FastJsonStringifier<u16>> {
    construct_at_u16(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_global_safepoint_scope(
    __location: Ptr<GlobalSafepointScope>,
    __args: Ptr<isolate::Isolate>,
) -> Ptr<GlobalSafepointScope> {
    construct_at_global_safepoint_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_handler_table(
    __location: Ptr<HandlerTable>,
    __args: Tagged<BytecodeArray>,
) -> Ptr<HandlerTable> {
    construct_at_handler_table(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: Ptr<EntryInfo>,
    __args: i32,
    __args_2: usize,
    __args_3: i32,
    __args_4: bool,
) -> Ptr<EntryInfo> {
    construct_at_with_value(__location, EntryInfo::new(__args as u32, __args_2, __args_3 as u32, __args_4))
}

#[inline]
pub unsafe fn __construct_at_isolate_safepoint_scope(
    __location: Ptr<IsolateSafepointScope>,
    __args: Ptr<Heap>,
) -> Ptr<IsolateSafepointScope> {
    construct_at_isolate_safepoint_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_old_space(
    __location: Ptr<MainAllocator>,
    __args: Ptr<LocalHeap>,
    __args_2: Ptr<OldSpace>,
    __args_3: StrongAlias<IsNewGenerationTag, bool>,
    __args_4: Ptr<LinearAllocationArea>,
) -> Ptr<MainAllocator> {
    construct_at_main_allocator_local_heap(__location, __args, __args_2.cast(), __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_memory_chunk_allocation_result(
    __location: Ptr<MemoryChunkAllocationResult>,
    __args: Ptr<MemoryChunkAllocationResult>,
) -> Ptr<MemoryChunkAllocationResult> {
    construct_at_memory_chunk_allocation_result(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pooled_virtual_memory(
    __location: Ptr<PooledVirtualMemory>,
    __args: Ptr<PooledVirtualMemory>,
) -> Ptr<PooledVirtualMemory> {
    construct_at_pooled_virtual_memory(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_of_stream(__location: Ptr<OFStream>, __args: Ptr<IOFILE>) -> Ptr<OFStream> {
    construct_at_of_stream(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_per_client_safepoint_data_isolate(
    __location: Ptr<PerClientSafepointData>,
    __args: Ptr<isolate::Isolate>,
) -> Ptr<PerClientSafepointData> {
    construct_at_per_client_safepoint_data_isolate(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_per_client_safepoint_data_per_client_safepoint_data(
    __location: Ptr<PerClientSafepointData>,
    __args: Ptr<PerClientSafepointData>,
) -> Ptr<PerClientSafepointData> {
    construct_at_per_client_safepoint_data_per_client_safepoint_data(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pooled_page(__location: Ptr<PooledPage>, __args: Ptr<PooledPage>) -> Ptr<PooledPage> {
    construct_at_pooled_page(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_scanner(
    __location: Ptr<PreParser>,
    __args: Ptr<Zone>,
    __args_2: Ptr<Scanner>,
    __args_3: usize,
    __args_4: Ptr<AstValueFactory>,
    __args_5: Ptr<PendingCompilationErrorHandler>,
    __args_6: Ptr<Ptr<rt::c_void>>,
    __args_7: Ptr<Ptr<rt::c_void>>,
    __args_8: UnoptimizedCompileFlags,
    __args_9: bool,
) -> Ptr<PreParser> {
    construct_at_pre_parser(
        __location,
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
        Ptr::null(),
        Ptr::null(),
        __args_8,
        __args_9,
    )
}

#[inline]
pub unsafe fn __construct_at_allocation_type(
    __location: Ptr<SharedObjectConditionalSafePublishGuard>,
    __args: Ptr<HeapObject>,
    __args_2: AllocationType,
) -> Ptr<SharedObjectConditionalSafePublishGuard> {
    construct_at_with_value(
        __location,
        SharedObjectConditionalSafePublishGuard::with_allocation(TaggedHeapObject::from_heap_object(__args), __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_serialize_embedder_fields_callback(
    __location: Ptr<SerializableContext>,
    __args: Ptr<usize>,
    __args_2: Ptr<SerializeEmbedderFieldsCallback>,
) -> Ptr<SerializableContext> {
    construct_at_with_value(__location, SerializableContext::with_handle_location(__args, *__args_2))
}

#[inline]
pub unsafe fn __construct_at_isolate_ref(
    __location: Ptr<TimedHistogramScope>,
    __args: Ptr<TimedHistogram>,
    __args_2: Ptr<isolate::Isolate>,
) -> Ptr<TimedHistogramScope> {
    construct_at_with_value(__location, TimedHistogramScope::new(__args, __args_2, Ptr::null()))
}

#[inline]
pub unsafe fn __construct_at_timed_histogram_scope(
    __location: Ptr<TimedHistogramScope>,
    __args: Ptr<TimedHistogram>,
) -> Ptr<TimedHistogramScope> {
    construct_at_with_value(__location, TimedHistogramScope::new(__args, Ptr::null(), Ptr::null()))
}

#[inline]
pub unsafe fn __construct_at_usize_ref(
    __location: Ptr<Utf8ExternalStreamingStreamChunk>,
    __args: Ptr<u8>,
    __args_2: usize,
    __args_3: Ptr<StreamPosition>,
) -> Ptr<Utf8ExternalStreamingStreamChunk> {
    construct_at_with_value(__location, Utf8ExternalStreamingStreamChunk::new(__args, __args_2, *__args_3))
}

#[inline]
pub unsafe fn __construct_at_virtual_memory(
    __location: Ptr<VirtualMemory>,
    __args: Ptr<VirtualMemory>,
) -> Ptr<VirtualMemory> {
    construct_at_virtual_memory(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i8_array(
    __location: Ptr<Zone>,
    __args: Ptr<AccountingAllocator>,
    __args_2: Ptr<[i8; 22]>,
) -> Ptr<Zone> {
    construct_at_zone(__location, __args, __args_2.cast())
}

#[inline]
pub unsafe fn __construct_at_op_index_zone_absl_flat_hash_map(
    __location: Ptr<ZoneAbslFlatHashMapInstructionSelectorSum>,
    __args: Ptr<Zone>,
) -> Ptr<ZoneAbslFlatHashMapInstructionSelectorSum> {
    construct_at_op_index_zone_absl_flat_hash_map(__location, __args, 0)
}

#[inline]
pub unsafe fn __construct_at_i32_zone_map_zone(
    __location: Ptr<ZoneMapLess<i32, i32>>,
    __args: Ptr<Zone>,
) -> Ptr<ZoneMapLess<i32, i32>> {
    construct_at_i32_zone(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_zone_map_i32(
    __location: Ptr<ZoneMapLess<i32, i32>>,
    __args: Ptr<ZoneMapLess<i32, i32>>,
) -> Ptr<ZoneMapLess<i32, i32>> {
    construct_at_i32_i32(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_variable_ref(
    __location: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
    __args: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
) -> Ptr<ZoneVector<pair<Variable, OpIndex>>> {
    construct_at_variable(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_variable(
    __location: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
    __args: Ptr<ZoneVector<pair<Variable, OpIndex>>>,
) -> Ptr<ZoneVector<pair<Variable, OpIndex>>> {
    construct_at_variable_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_str(
    __location: Ptr<ZoneVector<u8>>,
    __args: Ptr<u8>,
    __args_2: Ptr<u8>,
    __args_3: Ptr<Zone>,
) -> Ptr<ZoneVector<u8>> {
    construct_at_with_value(__location, ZoneVector::with_first(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_tf_data_and_pipeline(
    __location: Ptr<TFDataAndPipeline>,
    __args: Ptr<CodeAssemblerTurboshaftCompilationJob>,
) -> Ptr<TFDataAndPipeline> {
    construct_at_tf_data_and_pipeline(__location, __args.cast())
}

#[inline]
pub unsafe fn __construct_at_node_origin_table(
    __location: Ptr<NodeOriginTable>,
    __args: Ptr<TFGraph>,
) -> Ptr<NodeOriginTable> {
    construct_at_node_origin_table(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_osr_helper(
    __location: Ptr<OsrHelper>,
    __args: Ptr<OptimizedCompilationInfo>,
) -> Ptr<OsrHelper> {
    construct_at_osr_helper(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_operation_state_liveness(
    __location: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
    __args: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
) -> Ptr<FixedOpIndexSidetable<OperationStateLiveness>> {
    construct_at_operation_state_liveness(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_op_index_ptr(__location: Ptr<OpIndex>, __args: V<Word32>) -> Ptr<OpIndex> {
    construct_at_with_value(__location, __args.base)
}

#[inline]
pub unsafe fn __construct_at_turboshaft_pipeline_kind(
    __location: Ptr<PipelineData>,
    __args: Ptr<ZoneStats>,
    __args_2: TurboshaftPipelineKind,
    __args_3: Ptr<isolate::Isolate>,
    __args_4: Ptr<OptimizedCompilationInfo>,
    __args_5: Ptr<AssemblerOptions>,
    __args_6: i32,
) -> Ptr<PipelineData> {
    construct_at_pipeline_data(__location, __args, __args_2, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_maglev_graph_labeller_scope(
    __location: Ptr<MaglevGraphLabellerScope>,
    __args: Ptr<MaglevGraphLabeller>,
) -> Ptr<MaglevGraphLabellerScope> {
    construct_at_maglev_graph_labeller_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pending_splice(
    __location: Ptr<PendingSplice<MaglevGraphOptimizer>>,
    __args: Ptr<PendingSplice<MaglevGraphOptimizer>>,
) -> Ptr<PendingSplice<MaglevGraphOptimizer>> {
    construct_at_pending_splice(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_wasm_compilation_unit(
    __location: Ptr<NonblockingPriorityUnit>,
    __args: usize,
    __args_2: WasmCompilationUnit,
) -> Ptr<NonblockingPriorityUnit> {
    construct_at_with_value(__location, NonblockingPriorityUnit::new(__args as i32, __args_2))
}

#[inline]
pub unsafe fn __construct_at_name_map(__location: Ptr<NameMap>, __args: Ptr<NameMap>) -> Ptr<NameMap> {
    construct_at_name_map(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cached_debugging_code(
    __location: Ptr<CachedDebuggingCode>,
    __args: Ptr<CachedDebuggingCode>,
) -> Ptr<CachedDebuggingCode> {
    construct_at_cached_debugging_code(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ref_type_kind(__location: Ptr<RefTypeKind>) -> Ptr<RefTypeKind> {
    construct_at_with_value(__location, RefTypeKind::Other)
}

#[inline]
pub unsafe fn __construct_at_wasm_compilation_result(
    __location: Ptr<WasmCompilationResult>,
    __args: Ptr<WasmCompilationResult>,
) -> Ptr<WasmCompilationResult> {
    construct_at_wasm_compilation_result(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_wasm_module_coverage_data(
    __location: Ptr<WasmModuleCoverageData>,
    __args: u32,
) -> Ptr<WasmModuleCoverageData> {
    construct_at_wasm_module_coverage_data(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_well_known_import(__location: Ptr<WellKnownImport>) -> Ptr<WellKnownImport> {
    construct_at_with_value(__location, WellKnownImport::Uninstantiated)
}

#[inline]
pub unsafe fn __construct_at_fn(
    __location: Ptr<DefaultWorkerThreadsTaskRunner>,
    __args: i32,
    __args_2: Option<unsafe fn() -> f64>,
    __args_3: ThreadPriority,
    __args_4: i32,
) -> Ptr<DefaultWorkerThreadsTaskRunner> {
    construct_at_default_worker_threads_task_runner(__location, __args as u32, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string16_ptr(__location: Ptr<String16>, __args: Ptr<String16>) -> Ptr<String16> {
    construct_at_with_value(__location, String16::new_move(__args))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_script_data(__loc: Ptr<LogOutstandingCodesForIsolateScriptData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_stack_trace_debug_details(__loc: Ptr<StackTraceDebugDetails>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_page_statistics(__loc: Ptr<PageStatistics>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_space_statistics(__loc: Ptr<SpaceStatistics>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_swept_page_state(__loc: Ptr<SweptPageState>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_sweeping_state(__loc: Ptr<SweepingState>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_worklist_local(__loc: Ptr<WorklistLocal<TaggedHeapObject, 64>>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_locale(__loc: Ptr<Locale>) { ((*__loc.cast::<Ptr<LocaleVtable>>()).destroy)(__loc.raw()); }

#[inline]
pub unsafe fn __destroy_at_measure_unit(__loc: Ptr<MeasureUnit>) {
    ((*__loc.cast::<Ptr<MeasureUnitVtable>>()).destroy)(__loc.raw());
}

#[inline]
pub unsafe fn __destroy_at_relative_date_time_formatter(__loc: Ptr<RelativeDateTimeFormatter>) {
    ((*__loc.cast::<Ptr<RelativeDateTimeFormatterVtable>>()).destroy)(__loc.raw());
}

#[inline]
pub unsafe fn __destroy_at_unicode_string(__loc: Ptr<UnicodeString>) {
    ((*__loc.cast::<Ptr<UnicodeStringVtable>>()).destroy)(__loc.raw());
}

#[inline]
pub unsafe fn __destroy_at_localized_number_formatter(__loc: Ptr<LocalizedNumberFormatter>) { dispose_27(__loc.raw()); }

#[inline]
pub unsafe fn __destroy_at_i8(__loc: Ptr<__state>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_thread(__loc: Ptr<thread>) { dispose_46(__loc.raw()); }

#[inline]
pub unsafe fn __destroy_at_heap_object(__loc: Ptr<UnorderedMapMap>) { __loc.destroy_2(); }

#[inline]
pub unsafe fn __destroy_at_native_module(__loc: Ptr<weak_ptr<NativeModule>>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_allocation_profile_node(__loc: Ptr<AllocationProfileNode>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_compiled_wasm_module(__loc: Ptr<CompiledWasmModule>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cpu_profile_deopt_info(__loc: Ptr<CpuProfileDeoptInfo>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_impl_resolver(__loc: Ptr<ImplResolver>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_streaming(__loc: Ptr<WasmStreaming>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_op_index(__loc: Ptr<SmallVector<OpIndex, 2>>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_async_compilation_resolver(__loc: Ptr<AsyncCompilationResolver>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_async_instantiate_compile_result_resolver(
    __loc: Ptr<AsyncInstantiateCompileResultResolver>,
) {
    __loc.dyn_destroy();
}

#[inline]
pub unsafe fn __destroy_at_code_cache_for_testing(__loc: Ptr<CodeCacheForTesting>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_default_in_sandbox_allocator(__loc: Ptr<DefaultInSandboxAllocator>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_part(__loc: Ptr<Part>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_pattern_data(__loc: Ptr<PatternData>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_pattern_item(__loc: Ptr<PatternItem>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_pattern_map(__loc: Ptr<PatternMap>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_code_comment_entry(__loc: Ptr<CodeCommentEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_context_worklist_pair(__loc: Ptr<ContextWorklistPair>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_counters(__loc: Ptr<Counters>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_coverage_function(__loc: Ptr<CoverageFunction>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_coverage_script(__loc: Ptr<CoverageScript>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_context_chain_element(__loc: Ptr<ContextChainElement>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_deferred_finalization_job_data(__loc: Ptr<DeferredFinalizationJobData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_frame_summary(__loc: Ptr<FrameSummary>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_icu_break_iterator_with_text(__loc: Ptr<IcuBreakIteratorWithText>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_memory_measurement_request(__loc: Ptr<MemoryMeasurementRequest>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_pooled_virtual_memory(__loc: Ptr<PooledVirtualMemory>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_operations_barrier(__loc: Ptr<OperationsBarrier>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_per_client_safepoint_data(__loc: Ptr<PerClientSafepointData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_pooled_page(__loc: Ptr<PooledPage>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_translated_frame(__loc: Ptr<TranslatedFrame>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_utf8_external_streaming_stream_chunk(__loc: Ptr<Utf8ExternalStreamingStreamChunk>) {
    __loc.destroy();
}

#[inline]
pub unsafe fn __destroy_at_virtual_memory(__loc: Ptr<VirtualMemory>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_dispatch_table_data(__loc: Ptr<WasmDispatchTableData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_recorder(__loc: Ptr<Recorder>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_entry_builder(__loc: Ptr<DebugSideTableBuilderEntryBuilder>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_native_module_wire_bytes_storage(__loc: Ptr<NativeModuleWireBytesStorage>) {
    __loc.destroy();
}

#[inline]
pub unsafe fn __destroy_at_weak_script_handle(__loc: Ptr<WeakScriptHandle>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_name_map(__loc: Ptr<NameMap>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cached_debugging_code(__loc: Ptr<CachedDebuggingCode>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_debug_side_table_entry(__loc: Ptr<DebugSideTableEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_deserialization_unit(__loc: Ptr<DeserializationUnit>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_section_buffer(__loc: Ptr<SectionBuffer>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_unpublished_wasm_code(__loc: Ptr<UnpublishedWasmCode>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cache_entry(__loc: Ptr<CacheEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_compilation_result(__loc: Ptr<WasmCompilationResult>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_module(__loc: Ptr<WasmModule>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_module_coverage_data(__loc: Ptr<WasmModuleCoverageData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_wrapper_handle(__loc: Ptr<WasmWrapperHandle>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_export_data(__loc: Ptr<ExportData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_delayed_entry(__loc: Ptr<DelayedEntry>) { __loc.destroy(); }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __destroy_at_default_foreground_task_runner(__loc: Ptr<DefaultForegroundTaskRunner>) {
    __loc.dyn_destroy();
}

#[inline]
pub unsafe fn __destroy_at_default_job_state(__loc: Ptr<DefaultJobState>) { __loc.dyn_destroy(); }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __destroy_at_default_worker_threads_task_runner(__loc: Ptr<DefaultWorkerThreadsTaskRunner>) {
    __loc.dyn_destroy();
}

#[inline]
pub unsafe fn __destroy_at_entry_mirror(__loc: Ptr<EntryMirror>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_disassembly_chunk(__loc: Ptr<DisassemblyChunk>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_injected_script(__loc: Ptr<InjectedScript>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_internal_property_mirror(__loc: Ptr<InternalPropertyMirror>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_private_property_mirror(__loc: Ptr<PrivatePropertyMirror>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_property_mirror(__loc: Ptr<PropertyMirror>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_stack_frame(__loc: Ptr<StackFrame>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_string16(__loc: Ptr<String16>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cached_script(__loc: Ptr<CachedScript>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_v8_debugger_barrier(__loc: Ptr<V8DebuggerBarrier>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_async_callbacks(__loc: Ptr<AsyncCallbacks>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_profile_descriptor(__loc: Ptr<ProfileDescriptor>) { __loc.destroy(); }

impl __destruct_n {
    #[inline]
    pub unsafe fn __process(&self, mut __p: Ptr<PairU8SpanDomainDispatcher>, p2: false_type) {
        let mut i: usize = 0;
        while i < self.__size {
            __p.destroy_2();
            i += 1;
            __p = __p.add(1);
        }
    }

    #[inline]
    pub unsafe fn __incr(&self) { self.__incr_with_false_type(rt::zeroed!(false_type)); }

    #[inline]
    pub unsafe fn call(&self, __p: Ptr<PairU8SpanDomainDispatcher>) { self.__process(__p, rt::zeroed!(false_type)); }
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
    pub unsafe fn new_i8_array(__p: Ptr<i8>, __d: DefaultDeleteArray<[i8; 0]>, __a: allocator<[i8; 0]>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_I8_PTR_VTABLE));
        this
    }
}

impl SharedPtrPointerIncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule(
        __p: Ptr<IncrementalMarkingSchedule>,
        __d: default_delete<IncrementalMarkingSchedule>,
        __a: allocator<IncrementalMarkingSchedule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_INCREMENTAL_MARKING_SCHEDULE_VTABLE));
        this
    }
}

impl SharedPtrPointerBreakIterator {
    #[inline]
    pub unsafe fn new_break_iterator(
        __p: Ptr<BreakIterator>,
        __d: default_delete<BreakIterator>,
        __a: allocator<BreakIterator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_BREAK_ITERATOR_VTABLE));
        this
    }
}

impl SharedPtrPointerCollator {
    #[inline]
    pub unsafe fn new_collator(__p: Ptr<Collator>, __d: default_delete<Collator>, __a: allocator<Collator>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_COLLATOR_VTABLE));
        this
    }
}

impl SharedPtrPointerDateIntervalFormat {
    #[inline]
    pub unsafe fn new_date_interval_format(
        __p: Ptr<DateIntervalFormat>,
        __d: default_delete<DateIntervalFormat>,
        __a: allocator<DateIntervalFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_DATE_INTERVAL_FORMAT_VTABLE));
        this
    }
}

impl SharedPtrPointerListFormatter {
    #[inline]
    pub unsafe fn new_list_formatter(
        __p: Ptr<ListFormatter>,
        __d: shared_ptr_shared_ptr_default_delete<ListFormatter, ListFormatter>,
        __a: allocator<ListFormatter>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_LIST_FORMATTER_VTABLE));
        this
    }
}

impl SharedPtrPointerLocale {
    #[inline]
    pub unsafe fn new_locale(
        __p: Ptr<Locale>,
        __d: shared_ptr_shared_ptr_default_delete<Locale, Locale>,
        __a: allocator<Locale>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_LOCALE_VTABLE));
        this
    }
}

impl SharedPtrPointerSimpleDateFormat {
    #[inline]
    pub unsafe fn new_simple_date_format(
        __p: Ptr<SimpleDateFormat>,
        __d: default_delete<SimpleDateFormat>,
        __a: allocator<SimpleDateFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_SIMPLE_DATE_FORMAT_VTABLE));
        this
    }
}

impl SharedPtrPointerI8EmptyState {
    #[inline]
    pub unsafe fn new_i8(
        __p: Ptr<__empty_state>,
        __d: shared_ptr_shared_ptr_default_delete<__empty_state, __empty_state>,
        __a: allocator<__empty_state>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_I8_EMPTY_STATE_VTABLE));
        this
    }
}

impl SharedPtrPointerU8 {
    #[inline]
    pub unsafe fn new_u8(
        __p: Ptr<vector<u8, allocator<u8>>>,
        __d: SharedPtrSharedPtrDefaultDeleteU8,
        __a: allocator<vector<u8, allocator<u8>>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_U8_VTABLE));
        this
    }
}

impl SharedPtrPointerDuration {
    #[inline]
    pub unsafe fn new_duration(__p: Ptr<Duration>, __d: default_delete<Duration>, __a: allocator<Duration>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_DURATION_VTABLE));
        this
    }
}

impl SharedPtrPointerInstant {
    #[inline]
    pub unsafe fn new_instant(__p: Ptr<Instant>, __d: default_delete<Instant>, __a: allocator<Instant>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_INSTANT_VTABLE));
        this
    }
}

impl SharedPtrPointerPlainDate {
    #[inline]
    pub unsafe fn new_plain_date(
        __p: Ptr<PlainDate>,
        __d: default_delete<PlainDate>,
        __a: allocator<PlainDate>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLAIN_DATE_VTABLE));
        this
    }
}

impl SharedPtrPointerPlainDateTime {
    #[inline]
    pub unsafe fn new_plain_date_time(
        __p: Ptr<PlainDateTime>,
        __d: default_delete<PlainDateTime>,
        __a: allocator<PlainDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLAIN_DATE_TIME_VTABLE));
        this
    }
}

impl SharedPtrPointerPlainMonthDay {
    #[inline]
    pub unsafe fn new_plain_month_day(
        __p: Ptr<PlainMonthDay>,
        __d: default_delete<PlainMonthDay>,
        __a: allocator<PlainMonthDay>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLAIN_MONTH_DAY_VTABLE));
        this
    }
}

impl SharedPtrPointerPlainTime {
    #[inline]
    pub unsafe fn new_plain_time(
        __p: Ptr<PlainTime>,
        __d: default_delete<PlainTime>,
        __a: allocator<PlainTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLAIN_TIME_VTABLE));
        this
    }
}

impl SharedPtrPointerPlainYearMonth {
    #[inline]
    pub unsafe fn new_plain_year_month(
        __p: Ptr<PlainYearMonth>,
        __d: default_delete<PlainYearMonth>,
        __a: allocator<PlainYearMonth>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLAIN_YEAR_MONTH_VTABLE));
        this
    }
}

impl SharedPtrPointerZonedDateTime {
    #[inline]
    pub unsafe fn new_zoned_date_time(
        __p: Ptr<ZonedDateTime>,
        __d: default_delete<ZonedDateTime>,
        __a: allocator<ZonedDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_ZONED_DATE_TIME_VTABLE));
        this
    }
}

impl SharedPtrPointerVirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn new_virtual_address_space_page_allocator(
        __p: Ptr<VirtualAddressSpacePageAllocator>,
        __d: default_delete<VirtualAddressSpacePageAllocator>,
        __a: allocator<VirtualAddressSpacePageAllocator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE));
        this
    }
}

impl SharedPtrPointerAsyncCompilationResolver {
    #[inline]
    pub unsafe fn new_compilation_result_resolver(
        __p: Ptr<AsyncCompilationResolver>,
        __d: shared_ptr_shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
        __a: allocator<AsyncCompilationResolver>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_ASYNC_COMPILATION_RESOLVER_VTABLE));
        this
    }
}

impl SharedPtrPointerBackingStore_2 {
    #[inline]
    pub unsafe fn new_backing_store(
        __p: Ptr<BackingStore>,
        __d: default_delete<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_BACKING_STORE_VTABLE));
        this
    }
}

impl SharedPtrPointerCompilationStatistics {
    #[inline]
    pub unsafe fn new_compilation_statistics(
        __p: Ptr<CompilationStatistics>,
        __d: shared_ptr_shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
        __a: allocator<CompilationStatistics>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_COMPILATION_STATISTICS_VTABLE));
        this
    }
}

impl SharedPtrPointerCoverage {
    #[inline]
    pub unsafe fn new_coverage(__p: Ptr<Coverage>, __d: default_delete<Coverage>, __a: allocator<Coverage>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_COVERAGE_VTABLE));
        this
    }
}

impl SharedPtrPointerDisplayNamesInternal {
    #[inline]
    pub unsafe fn new_display_names_internal(
        __p: Ptr<DisplayNamesInternal>,
        __d: shared_ptr_shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
        __a: allocator<DisplayNamesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_DISPLAY_NAMES_INTERNAL_VTABLE));
        this
    }
}

impl SharedPtrPointerPluralRulesInternal {
    #[inline]
    pub unsafe fn new_plural_rules_internal(
        __p: Ptr<PluralRulesInternal>,
        __d: default_delete<PluralRulesInternal>,
        __a: allocator<PluralRulesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_PLURAL_RULES_INTERNAL_VTABLE));
        this
    }
}

impl SharedPtrPointerJSHeapBroker {
    #[inline]
    pub unsafe fn new_js_heap_broker(
        __p: Ptr<JSHeapBroker>,
        __d: shared_ptr_shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
        __a: allocator<JSHeapBroker>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_JS_HEAP_BROKER_VTABLE));
        this
    }
}

impl __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>> {
    #[inline]
    pub unsafe fn new_fast_api_data(
        __p: Ptr<FastApiData>,
        __d: SharedPtrSharedPtrDefaultDeleteArray,
        __a: allocator<FastApiData>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_FAST_API_DATA_VTABLE));
        this
    }
}

impl SharedPtrPointerNativeModule {
    #[inline]
    pub unsafe fn new_native_module(
        __p: Ptr<NativeModule>,
        __d: shared_ptr_shared_ptr_default_delete<NativeModule, NativeModule>,
        __a: allocator<NativeModule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_NATIVE_MODULE_VTABLE));
        this
    }
}

impl SharedPtrPointerStreamingDecoder {
    #[inline]
    pub unsafe fn new_streaming_decoder(
        __p: Ptr<StreamingDecoder>,
        __d: default_delete<StreamingDecoder>,
        __a: allocator<StreamingDecoder>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_STREAMING_DECODER_VTABLE));
        this
    }
}

impl SharedPtrPointerAwaitPromiseCallback {
    #[inline]
    pub unsafe fn new_await_promise_callback(
        __p: Ptr<EvaluateCallbackWrapper<AwaitPromiseCallback>>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<AwaitPromiseCallback>>,
        __a: allocator<EvaluateCallbackWrapper<AwaitPromiseCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_AWAIT_PROMISE_CALLBACK_VTABLE));
        this
    }
}

impl SharedPtrPointerCallFunctionOnCallback {
    #[inline]
    pub unsafe fn new_call_function_on_callback(
        __p: Ptr<EvaluateCallbackWrapper<CallFunctionOnCallback>>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<CallFunctionOnCallback>>,
        __a: allocator<EvaluateCallbackWrapper<CallFunctionOnCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_CALL_FUNCTION_ON_CALLBACK_VTABLE));
        this
    }
}

impl SharedPtrPointerEvaluateCallback {
    #[inline]
    pub unsafe fn new_evaluate_callback(
        __p: Ptr<EvaluateCallbackWrapper<BackendEvaluateCallback>>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<BackendEvaluateCallback>>,
        __a: allocator<EvaluateCallbackWrapper<BackendEvaluateCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_EVALUATE_CALLBACK_VTABLE));
        this
    }
}

impl SharedPtrPointerRunScriptCallback {
    #[inline]
    pub unsafe fn new_run_script_callback(
        __p: Ptr<EvaluateCallbackWrapper<RunScriptCallback>>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<RunScriptCallback>>,
        __a: allocator<EvaluateCallbackWrapper<RunScriptCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_RUN_SCRIPT_CALLBACK_VTABLE));
        this
    }
}

impl SharedPtrPointerAsyncStackTrace {
    #[inline]
    pub unsafe fn new_async_stack_trace(
        __p: Ptr<AsyncStackTrace>,
        __d: shared_ptr_shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
        __a: allocator<AsyncStackTrace>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_ASYNC_STACK_TRACE_VTABLE));
        this
    }
}

impl SharedPtrPointerInspectedContext {
    #[inline]
    pub unsafe fn new_inspected_context(
        __p: Ptr<InspectedContext>,
        __d: shared_ptr_shared_ptr_default_delete<InspectedContext, InspectedContext>,
        __a: allocator<InspectedContext>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_INSPECTED_CONTEXT_VTABLE));
        this
    }
}

impl SharedPtrPointerV8DebuggerScript {
    #[inline]
    pub unsafe fn new_v8_debugger_script(
        __p: Ptr<V8DebuggerScript>,
        __d: default_delete<V8DebuggerScript>,
        __a: allocator<V8DebuggerScript>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_V8_DEBUGGER_SCRIPT_VTABLE));
        this
    }
}

impl SharedPtrPointerCancelToken {
    #[inline]
    pub unsafe fn new_cancel_token(
        __p: Ptr<CancelToken>,
        __d: shared_ptr_shared_ptr_default_delete<CancelToken, CancelToken>,
        __a: allocator<CancelToken>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_CANCEL_TOKEN_VTABLE));
        this
    }
}

impl SharedPtrPointerV8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new_v8_inspector_session_impl(
        __p: Ptr<V8InspectorSessionImpl>,
        __d: shared_ptr_shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
        __a: allocator<V8InspectorSessionImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE));
        this
    }
}

impl SharedPtrPointerV8StackTraceImpl {
    #[inline]
    pub unsafe fn new_v8_stack_trace_impl(
        __p: Ptr<V8StackTraceImpl>,
        __d: default_delete<V8StackTraceImpl>,
        __a: allocator<V8StackTraceImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE));
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable_destroy(p0: *mut SharedPtrPointerI8Ptr) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable_delete(p0: *mut SharedPtrPointerI8Ptr) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___on_zero_shared(p0: *mut SharedPtrPointerI8Ptr) {
    (*p0).__on_zero_shared_4()
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___get_deleter(
    p0: *const SharedPtrPointerI8Ptr,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerI8Ptr) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_I8_PTR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableI8Ptr>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableI8Ptr {
            destroy: shared_ptr_pointer_i8_ptr_vtable_destroy,
            delete: shared_ptr_pointer_i8_ptr_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_i8_ptr_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_i8_ptr_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_i8_ptr_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable_destroy(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable_delete(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    (*p0).__on_zero_shared_3()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_INCREMENTAL_MARKING_SCHEDULE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableIncrementalMarkingSchedule>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableIncrementalMarkingSchedule {
        destroy: shared_ptr_pointer_incremental_marking_schedule_vtable_destroy,
        delete: shared_ptr_pointer_incremental_marking_schedule_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_incremental_marking_schedule_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable_destroy(p0: *mut SharedPtrPointerBreakIterator) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable_delete(p0: *mut SharedPtrPointerBreakIterator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable___on_zero_shared(p0: *mut SharedPtrPointerBreakIterator) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_BREAK_ITERATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBreakIterator>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableBreakIterator {
            destroy: shared_ptr_pointer_break_iterator_vtable_destroy,
            delete: shared_ptr_pointer_break_iterator_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_break_iterator_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_break_iterator_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_break_iterator_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_collator_vtable_destroy(p0: *mut SharedPtrPointerCollator) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_collator_vtable_delete(p0: *mut SharedPtrPointerCollator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___on_zero_shared(p0: *mut SharedPtrPointerCollator) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___get_deleter(
    p0: *const SharedPtrPointerCollator,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerCollator) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_COLLATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCollator>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableCollator {
            destroy: shared_ptr_pointer_collator_vtable_destroy,
            delete: shared_ptr_pointer_collator_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_collator_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_collator_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_collator_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable_destroy(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable_delete(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_DATE_INTERVAL_FORMAT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableDateIntervalFormat>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableDateIntervalFormat {
        destroy: shared_ptr_pointer_date_interval_format_vtable_destroy,
        delete: shared_ptr_pointer_date_interval_format_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_date_interval_format_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_date_interval_format_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_date_interval_format_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable_destroy(p0: *mut SharedPtrPointerListFormatter) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable_delete(p0: *mut SharedPtrPointerListFormatter) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable___on_zero_shared(p0: *mut SharedPtrPointerListFormatter) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_LIST_FORMATTER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableListFormatter>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableListFormatter {
            destroy: shared_ptr_pointer_list_formatter_vtable_destroy,
            delete: shared_ptr_pointer_list_formatter_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_list_formatter_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_list_formatter_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_list_formatter_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_locale_vtable_destroy(p0: *mut SharedPtrPointerLocale) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_locale_vtable_delete(p0: *mut SharedPtrPointerLocale) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___on_zero_shared(p0: *mut SharedPtrPointerLocale) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___get_deleter(
    p0: *const SharedPtrPointerLocale,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerLocale) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_LOCALE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableLocale>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableLocale {
            destroy: shared_ptr_pointer_locale_vtable_destroy,
            delete: shared_ptr_pointer_locale_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_locale_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_locale_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_locale_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable_destroy(p0: *mut SharedPtrPointerSimpleDateFormat) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable_delete(p0: *mut SharedPtrPointerSimpleDateFormat) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerSimpleDateFormat,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_SIMPLE_DATE_FORMAT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableSimpleDateFormat>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableSimpleDateFormat {
        destroy: shared_ptr_pointer_simple_date_format_vtable_destroy,
        delete: shared_ptr_pointer_simple_date_format_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_simple_date_format_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_simple_date_format_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_simple_date_format_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable_destroy(p0: *mut SharedPtrPointerI8EmptyState) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable_delete(p0: *mut SharedPtrPointerI8EmptyState) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared(p0: *mut SharedPtrPointerI8EmptyState) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable___get_deleter(
    p0: *const SharedPtrPointerI8EmptyState,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerI8EmptyState,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_I8_EMPTY_STATE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableI8EmptyState>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableI8EmptyState {
            destroy: shared_ptr_pointer_i8_empty_state_vtable_destroy,
            delete: shared_ptr_pointer_i8_empty_state_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_i8_empty_state_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_u8_vtable_destroy(p0: *mut SharedPtrPointerU8) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_u8_vtable_delete(p0: *mut SharedPtrPointerU8) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___on_zero_shared(p0: *mut SharedPtrPointerU8) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___get_deleter(
    p0: *const SharedPtrPointerU8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerU8) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_U8_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableU8 {
            destroy: shared_ptr_pointer_u8_vtable_destroy,
            delete: shared_ptr_pointer_u8_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_u8_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_u8_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_u8_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_duration_vtable_destroy(p0: *mut SharedPtrPointerDuration) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_duration_vtable_delete(p0: *mut SharedPtrPointerDuration) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___on_zero_shared(p0: *mut SharedPtrPointerDuration) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___get_deleter(
    p0: *const SharedPtrPointerDuration,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerDuration) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_DURATION_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableDuration>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableDuration {
            destroy: shared_ptr_pointer_duration_vtable_destroy,
            delete: shared_ptr_pointer_duration_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_duration_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_duration_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_duration_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_instant_vtable_destroy(p0: *mut SharedPtrPointerInstant) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_instant_vtable_delete(p0: *mut SharedPtrPointerInstant) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___on_zero_shared(p0: *mut SharedPtrPointerInstant) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___get_deleter(
    p0: *const SharedPtrPointerInstant,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerInstant) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_INSTANT_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableInstant>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableInstant {
            destroy: shared_ptr_pointer_instant_vtable_destroy,
            delete: shared_ptr_pointer_instant_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_instant_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_instant_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_instant_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable_destroy(p0: *mut SharedPtrPointerPlainDate) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable_delete(p0: *mut SharedPtrPointerPlainDate) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___on_zero_shared(p0: *mut SharedPtrPointerPlainDate) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainDate,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerPlainDate) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLAIN_DATE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainDate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtablePlainDate {
            destroy: shared_ptr_pointer_plain_date_vtable_destroy,
            delete: shared_ptr_pointer_plain_date_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_date_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_date_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_date_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable_destroy(p0: *mut SharedPtrPointerPlainDateTime) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable_delete(p0: *mut SharedPtrPointerPlainDateTime) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainDateTime,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLAIN_DATE_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainDateTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtablePlainDateTime {
            destroy: shared_ptr_pointer_plain_date_time_vtable_destroy,
            delete: shared_ptr_pointer_plain_date_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_date_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_date_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_date_time_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable_destroy(p0: *mut SharedPtrPointerPlainMonthDay) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable_delete(p0: *mut SharedPtrPointerPlainMonthDay) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainMonthDay,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLAIN_MONTH_DAY_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainMonthDay>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtablePlainMonthDay {
            destroy: shared_ptr_pointer_plain_month_day_vtable_destroy,
            delete: shared_ptr_pointer_plain_month_day_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_month_day_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_month_day_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_month_day_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable_destroy(p0: *mut SharedPtrPointerPlainTime) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable_delete(p0: *mut SharedPtrPointerPlainTime) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___on_zero_shared(p0: *mut SharedPtrPointerPlainTime) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainTime,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerPlainTime) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLAIN_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtablePlainTime {
            destroy: shared_ptr_pointer_plain_time_vtable_destroy,
            delete: shared_ptr_pointer_plain_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_time_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable_destroy(p0: *mut SharedPtrPointerPlainYearMonth) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable_delete(p0: *mut SharedPtrPointerPlainYearMonth) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainYearMonth,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLAIN_YEAR_MONTH_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainYearMonth>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtablePlainYearMonth {
            destroy: shared_ptr_pointer_plain_year_month_vtable_destroy,
            delete: shared_ptr_pointer_plain_year_month_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_year_month_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_year_month_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_year_month_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable_destroy(p0: *mut SharedPtrPointerZonedDateTime) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable_delete(p0: *mut SharedPtrPointerZonedDateTime) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerZonedDateTime,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_ZONED_DATE_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableZonedDateTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableZonedDateTime {
            destroy: shared_ptr_pointer_zoned_date_time_vtable_destroy,
            delete: shared_ptr_pointer_zoned_date_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_zoned_date_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable_destroy(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable_delete(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableVirtualAddressSpacePageAllocator>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableVirtualAddressSpacePageAllocator {
        destroy: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_destroy,
        delete: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable_destroy(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable_delete(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableAsyncCompilationResolver>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableAsyncCompilationResolver {
        destroy: shared_ptr_pointer_async_compilation_resolver_vtable_destroy,
        delete: shared_ptr_pointer_async_compilation_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_async_compilation_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_destroy(p0: *mut SharedPtrPointerBackingStore_2) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_delete(p0: *mut SharedPtrPointerBackingStore_2) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared(p0: *mut SharedPtrPointerBackingStore_2) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_BACKING_STORE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBackingStore_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableBackingStore_2 {
            destroy: shared_ptr_pointer_backing_store_vtable_destroy,
            delete: shared_ptr_pointer_backing_store_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_backing_store_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_backing_store_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable_destroy(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable_delete(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_COMPILATION_STATISTICS_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCompilationStatistics>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableCompilationStatistics {
        destroy: shared_ptr_pointer_compilation_statistics_vtable_destroy,
        delete: shared_ptr_pointer_compilation_statistics_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_compilation_statistics_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_coverage_vtable_destroy(p0: *mut SharedPtrPointerCoverage) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable_delete(p0: *mut SharedPtrPointerCoverage) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___on_zero_shared(p0: *mut SharedPtrPointerCoverage) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___get_deleter(
    p0: *const SharedPtrPointerCoverage,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerCoverage) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_COVERAGE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCoverage>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableCoverage {
            destroy: shared_ptr_pointer_coverage_vtable_destroy,
            delete: shared_ptr_pointer_coverage_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_coverage_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_coverage_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_coverage_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable_destroy(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable_delete(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_DISPLAY_NAMES_INTERNAL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableDisplayNamesInternal>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableDisplayNamesInternal {
        destroy: shared_ptr_pointer_display_names_internal_vtable_destroy,
        delete: shared_ptr_pointer_display_names_internal_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_display_names_internal_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_display_names_internal_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_display_names_internal_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable_destroy(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable_delete(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_PLURAL_RULES_INTERNAL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtablePluralRulesInternal>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtablePluralRulesInternal {
        destroy: shared_ptr_pointer_plural_rules_internal_vtable_destroy,
        delete: shared_ptr_pointer_plural_rules_internal_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_plural_rules_internal_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable_destroy(p0: *mut SharedPtrPointerJSHeapBroker) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable_delete(p0: *mut SharedPtrPointerJSHeapBroker) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared(p0: *mut SharedPtrPointerJSHeapBroker) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_JS_HEAP_BROKER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableJSHeapBroker>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableJSHeapBroker {
            destroy: shared_ptr_pointer_js_heap_broker_vtable_destroy,
            delete: shared_ptr_pointer_js_heap_broker_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_js_heap_broker_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_destroy(
    p0: *mut __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_delete(
    p0: *mut __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    (*p0).__on_zero_shared_4()
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___get_deleter(
    p0: *const __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_pointer<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_FAST_API_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtable<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtable::<Ptr<FastApiData>, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>> {
        destroy: shared_ptr_pointer_fast_api_data_vtable_destroy,
        delete: shared_ptr_pointer_fast_api_data_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_fast_api_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_fast_api_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_fast_api_data_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_native_module_vtable_destroy(p0: *mut SharedPtrPointerNativeModule) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable_delete(p0: *mut SharedPtrPointerNativeModule) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable___on_zero_shared(p0: *mut SharedPtrPointerNativeModule) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_NATIVE_MODULE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableNativeModule>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableNativeModule {
            destroy: shared_ptr_pointer_native_module_vtable_destroy,
            delete: shared_ptr_pointer_native_module_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_native_module_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_native_module_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_native_module_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable_destroy(p0: *mut SharedPtrPointerStreamingDecoder) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable_delete(p0: *mut SharedPtrPointerStreamingDecoder) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerStreamingDecoder,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_STREAMING_DECODER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableStreamingDecoder>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableStreamingDecoder {
        destroy: shared_ptr_pointer_streaming_decoder_vtable_destroy,
        delete: shared_ptr_pointer_streaming_decoder_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_streaming_decoder_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable_destroy(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable_delete(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_AWAIT_PROMISE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableAwaitPromiseCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableAwaitPromiseCallback {
        destroy: shared_ptr_pointer_await_promise_callback_vtable_destroy,
        delete: shared_ptr_pointer_await_promise_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_await_promise_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable_destroy(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable_delete(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCallFunctionOnCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableCallFunctionOnCallback {
        destroy: shared_ptr_pointer_call_function_on_callback_vtable_destroy,
        delete: shared_ptr_pointer_call_function_on_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_call_function_on_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable_destroy(p0: *mut SharedPtrPointerEvaluateCallback) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable_delete(p0: *mut SharedPtrPointerEvaluateCallback) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerEvaluateCallback,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_EVALUATE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableEvaluateCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableEvaluateCallback {
        destroy: shared_ptr_pointer_evaluate_callback_vtable_destroy,
        delete: shared_ptr_pointer_evaluate_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_evaluate_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable_destroy(p0: *mut SharedPtrPointerRunScriptCallback) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable_delete(p0: *mut SharedPtrPointerRunScriptCallback) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerRunScriptCallback,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableRunScriptCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableRunScriptCallback {
        destroy: shared_ptr_pointer_run_script_callback_vtable_destroy,
        delete: shared_ptr_pointer_run_script_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_run_script_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_run_script_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_run_script_callback_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable_destroy(p0: *mut SharedPtrPointerAsyncStackTrace) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable_delete(p0: *mut SharedPtrPointerAsyncStackTrace) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAsyncStackTrace,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_ASYNC_STACK_TRACE_VTABLE: rt::Const<
    (rt::VTable<SharedPtrPointerVtableAsyncStackTrace>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableAsyncStackTrace {
        destroy: shared_ptr_pointer_async_stack_trace_vtable_destroy,
        delete: shared_ptr_pointer_async_stack_trace_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_async_stack_trace_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable_destroy(p0: *mut SharedPtrPointerInspectedContext) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable_delete(p0: *mut SharedPtrPointerInspectedContext) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerInspectedContext,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_INSPECTED_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableInspectedContext>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableInspectedContext {
        destroy: shared_ptr_pointer_inspected_context_vtable_destroy,
        delete: shared_ptr_pointer_inspected_context_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_inspected_context_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_inspected_context_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_inspected_context_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable_destroy(p0: *mut SharedPtrPointerV8DebuggerScript) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable_delete(p0: *mut SharedPtrPointerV8DebuggerScript) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8DebuggerScript,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_V8_DEBUGGER_SCRIPT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8DebuggerScript>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableV8DebuggerScript {
        destroy: shared_ptr_pointer_v8_debugger_script_vtable_destroy,
        delete: shared_ptr_pointer_v8_debugger_script_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_debugger_script_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable_destroy(p0: *mut SharedPtrPointerCancelToken) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable_delete(p0: *mut SharedPtrPointerCancelToken) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable___on_zero_shared(p0: *mut SharedPtrPointerCancelToken) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_CANCEL_TOKEN_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCancelToken>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableCancelToken {
            destroy: shared_ptr_pointer_cancel_token_vtable_destroy,
            delete: shared_ptr_pointer_cancel_token_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_cancel_token_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_cancel_token_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_cancel_token_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable_destroy(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable_delete(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8InspectorSessionImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableV8InspectorSessionImpl {
        destroy: shared_ptr_pointer_v8_inspector_session_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_inspector_session_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_inspector_session_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable_destroy(p0: *mut SharedPtrPointerV8StackTraceImpl) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable_delete(p0: *mut SharedPtrPointerV8StackTraceImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8StackTraceImpl,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8StackTraceImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableV8StackTraceImpl {
        destroy: shared_ptr_pointer_v8_stack_trace_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_stack_trace_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_stack_trace_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

impl __shared_ptr_emplace<bool> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<bool>, __args: bool) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_BOOL_VTABLE));
        allocator_traits::<allocator<bool>>::construct_with_arg::<_, bool, _, _, 0, 0, false>(
            allocator::<bool> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<RelativeDateTimeFormatter> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<RelativeDateTimeFormatter>,
        __args: Ptr<Locale>,
        __args_2: Ptr<NumberFormat>,
        __args_3: UDateRelativeDateTimeFormatterStyle,
        __args_4: UDisplayContext,
        __args_5: Ptr<UErrorCode>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE));
        allocator_traits::<allocator<RelativeDateTimeFormatter>>::construct_ref_ref::<
            Ptr<Locale>,
            UDateRelativeDateTimeFormatterStyle,
            UDisplayContext,
            Locale,
            NumberFormat,
            Ptr<NumberFormat>,
        >(
            allocator::<RelativeDateTimeFormatter> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace<LocalizedNumberFormatter> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<LocalizedNumberFormatter>, __args: Ptr<LocalizedNumberFormatter>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE));
        allocator_traits::<allocator<LocalizedNumberFormatter>>::construct_with_arg_2(
            allocator::<LocalizedNumberFormatter> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<string> {
    #[inline]
    pub unsafe fn construct_from_string(&self, __a: allocator<string>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_STRING_VTABLE));
        allocator_traits::<allocator<string>>::construct::<string, allocator<string>>(
            allocator::<string> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<vector<u8, allocator<u8>>>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE));
        AllocatorTraitsU8Vector::construct::<vector<u8, allocator<u8>>, allocator<vector<u8, allocator<u8>>>>(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }

    #[inline]
    pub unsafe fn construct_str(
        &self,
        __a: allocator<vector<u8, allocator<u8>>>,
        __args: __wrap_iter<Ptr<u8>>,
        __args_2: __wrap_iter<Ptr<u8>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE));
        AllocatorTraitsU8Vector::construct_vector(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_u8(
        &self,
        __a: allocator<vector<u8, allocator<u8>>>,
        __args: Ptr<vector<u8, allocator<u8>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE));
        AllocatorTraitsU8Vector::construct_with_arg::<_, vector<u8, allocator<u8>>, _, _, 0, 0, false>(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE));
        AllocatorTraitsFlexibleExternalSourceStreamChunk::construct::<
            vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
            allocator<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
        >(
            allocator::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>> {
                _empty: 0,
                _of: PhantomData,
            },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<VectorChunkedStreamChunk> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<VectorChunkedStreamChunk>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE));
        allocator_traits::<allocator<VectorChunkedStreamChunk>>::construct::<
            VectorChunkedStreamChunk,
            allocator<VectorChunkedStreamChunk>,
        >(allocator::<VectorChunkedStreamChunk> { _empty: 0, _of: PhantomData }, self.__get_elem());
    }
}

impl __shared_ptr_emplace<VectorChunkedStreamChunk_2> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<VectorChunkedStreamChunk_2>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE));
        allocator_traits::<allocator<VectorChunkedStreamChunk_2>>::construct::<
            VectorChunkedStreamChunk_2,
            allocator<VectorChunkedStreamChunk_2>,
        >(allocator::<VectorChunkedStreamChunk_2> { _empty: 0, _of: PhantomData }, self.__get_elem());
    }
}

impl __shared_ptr_emplace<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE));
        AllocatorTraitsUtf8ExternalStreamingStreamChunk::construct::<
            vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
            allocator<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
        >(
            allocator::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>> {
                _empty: 0,
                _of: PhantomData,
            },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<Global<Value>> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<Global<Value>>, __args: Ptr<Isolate>, __args_2: Local<Value>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_VALUE_VTABLE));
        allocator_traits::construct_with_2_args_global(
            allocator::<Global<Value>> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<ImplResolver> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<ImplResolver>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE));
        allocator_traits::<allocator<ImplResolver>>::construct::<ImplResolver, allocator<ImplResolver>>(
            allocator::<ImplResolver> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<WasmStreaming> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<WasmStreaming>,
        __args: Ptr<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE));
        allocator_traits::<allocator<WasmStreaming>>::construct_with_arg_2(
            allocator::<WasmStreaming> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<UniqueArray<u8>> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<UniqueArray<u8>>, __args: Ptr<UniqueArray<u8>>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_U8_UNIQUE_ARRAY_VTABLE));
        allocator_traits::<allocator<UniqueArray<u8>>>::construct_with_arg::<_, UniqueArray<u8>, _, _, 0, 0, false>(
            allocator::<UniqueArray<u8>> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<AsyncCompilationResolver>,
        __args: Ptr<Isolate>,
        __args_2: Local<Context>,
        __args_3: Local<PromiseResolver>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE));
        allocator_traits::construct_with_3_args_allocator_ref(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<AsyncInstantiateCompileResultResolver> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<AsyncInstantiateCompileResultResolver>,
        __args: Ptr<Isolate>,
        __args_2: Local<Context>,
        __args_3: Local<PromiseResolver>,
        __args_4: Local<Value>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE));
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::construct_with_4_args_allocator_ref::<
            Ptr<Ptr<Isolate>>,
            Ptr<Local<Context>>,
            Ptr<Local<PromiseResolver>>,
            Local<Value>,
            Ptr<Isolate>,
            Local<Context>,
            Local<PromiseResolver>,
            Local<Value>,
        >(
            allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<CodeCacheForTesting> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<CodeCacheForTesting>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE));
        allocator_traits::<allocator<CodeCacheForTesting>>::construct::<
            CodeCacheForTesting,
            allocator<CodeCacheForTesting>,
        >(allocator::<CodeCacheForTesting> { _empty: 0, _of: PhantomData }, self.__get_elem());
    }
}

impl __shared_ptr_emplace<CppgcPlatformAdapter> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<CppgcPlatformAdapter>, __args: Ptr<Platform>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE));
        allocator_traits::<allocator<CppgcPlatformAdapter>>::construct_with_arg::<
            _,
            Ptr<Ptr<Platform>>,
            _,
            _,
            0,
            0,
            false,
        >(allocator::<CppgcPlatformAdapter> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }
}

impl __shared_ptr_emplace<DefaultInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<DefaultInSandboxAllocator>, __args: Ptr<Sandbox>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE));
        allocator_traits::<allocator<DefaultInSandboxAllocator>>::construct_with_arg::<
            _,
            Ptr<Sandbox>,
            _,
            _,
            0,
            0,
            false,
        >(allocator::<DefaultInSandboxAllocator> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }
}

impl __shared_ptr_emplace<Counters> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<Counters>, __args: Ptr<isolate::Isolate>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_COUNTERS_VTABLE));
        allocator_traits::<allocator<Counters>>::construct_with_arg::<_, Ptr<isolate::Isolate>, _, _, 0, 0, false>(
            allocator::<Counters> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<FutexManagedObjectWaitList> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<FutexManagedObjectWaitList>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE));
        allocator_traits::<allocator<FutexManagedObjectWaitList>>::construct::<
            FutexManagedObjectWaitList,
            allocator<FutexManagedObjectWaitList>,
        >(allocator::<FutexManagedObjectWaitList> { _empty: 0, _of: PhantomData }, self.__get_elem());
    }
}

impl __shared_ptr_emplace<IcuBreakIteratorWithText> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: Ptr<unique_ptr<BreakIterator, default_delete<BreakIterator>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE));
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_with_arg_2(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: Ptr<isolate::Isolate>,
        __args_2: Ptr<unique_ptr<BreakIterator, default_delete<BreakIterator>>>,
        __args_3: Ptr<DirectHandle<String>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE));
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_with_3_args_allocator_ref_2::<
            IcuBreakIteratorWithText,
            Ptr<Ptr<isolate::Isolate>>,
            unique_ptr<BreakIterator, default_delete<BreakIterator>>,
            Ptr<DirectHandle<String>>,
            Ptr<isolate::Isolate>,
            Ptr<unique_ptr<BreakIterator, default_delete<BreakIterator>>>,
            Ptr<DirectHandle<String>>,
        >(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<OperationsBarrier> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<OperationsBarrier>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE));
        allocator_traits::construct_allocator_ref(
            allocator::<OperationsBarrier> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<WasmDispatchTableData> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<WasmDispatchTableData>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE));
        allocator_traits::<allocator<WasmDispatchTableData>>::construct::<
            WasmDispatchTableData,
            allocator<WasmDispatchTableData>,
        >(allocator::<WasmDispatchTableData> { _empty: 0, _of: PhantomData }, self.__get_elem());
    }
}

impl __shared_ptr_emplace<OsrHelper> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<OsrHelper>, __args: Ptr<OptimizedCompilationInfo>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE));
        allocator_traits::<allocator<OsrHelper>>::construct_with_arg::<
            _,
            Ptr<OptimizedCompilationInfo>,
            _,
            _,
            0,
            0,
            false,
        >(allocator::<OsrHelper> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }
}

impl __shared_ptr_emplace<Recorder> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<Recorder>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_RECORDER_VTABLE));
        allocator_traits::construct_allocator_ref(
            allocator::<Recorder> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<NativeModuleWireBytesStorage> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<NativeModuleWireBytesStorage>,
        __args: Ptr<shared_ptr<UniqueArray<u8>>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE));
        allocator_traits::<allocator<NativeModuleWireBytesStorage>>::construct_with_arg_2::<
            _,
            shared_ptr<UniqueArray<u8>>,
            _,
            _,
        >(allocator::<NativeModuleWireBytesStorage> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }
}

impl __shared_ptr_emplace<SectionBuffer> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<SectionBuffer>,
        __args: u32,
        __args_2: u8,
        __args_3: usize,
        __args_4: Vector<u8>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE));
        allocator_traits::<allocator<SectionBuffer>>::construct_with_4_args(
            allocator::<SectionBuffer> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<WasmModule> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<WasmModule>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE));
        allocator_traits::construct_allocator_ref(
            allocator::<WasmModule> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<WasmModuleCoverageData> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<WasmModuleCoverageData>, __args: u32) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE));
        allocator_traits::<allocator<WasmModuleCoverageData>>::construct_with_arg::<_, Ptr<u32>, _, _, 0, 0, false>(
            allocator::<WasmModuleCoverageData> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DefaultForegroundTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<DefaultForegroundTaskRunner>,
        __args: IdleTaskSupport,
        __args_2: Option<unsafe fn() -> f64>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE));
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::construct_with_2_args_ref_2::<
            _,
            _,
            _,
            Option<unsafe fn() -> f64>,
            _,
            _,
        >(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<DefaultWorkerThreadsTaskRunner>,
        __args: i32,
        __args_2: Option<unsafe fn() -> f64>,
        __args_3: ThreadPriority,
        __args_4: i32,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE));
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::construct_0_default_worker_threads_task_runner(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<InjectedScript> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<InjectedScript>, __args: Ptr<InspectedContext>, __args_2: i32) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE));
        allocator_traits::<allocator<InjectedScript>>::construct_with_2_args_ref_2(
            allocator::<InjectedScript> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<StackFrame> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<StackFrame>,
        __args: Ptr<String16>,
        __args_2: i32,
        __args_3: Ptr<String16>,
        __args_4: i32,
        __args_5: i32,
        __args_6: bool,
        __args_7: bool,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE));
        allocator_traits::construct_ref_2(
            allocator::<StackFrame> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
            __args_7,
        );
    }
}

impl __shared_ptr_emplace<V8DebuggerBarrier> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<V8DebuggerBarrier>, __args: Ptr<V8InspectorClient>, __args_2: i32) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE));
        allocator_traits::<allocator<V8DebuggerBarrier>>::construct_with_2_args_ref_2(
            allocator::<V8DebuggerBarrier> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<AsyncCallbacks> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<AsyncCallbacks>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE));
        allocator_traits::construct_allocator_ref(
            allocator::<AsyncCallbacks> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_bool_vtable_destroy(p0: *mut __shared_ptr_emplace<bool>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_bool_vtable_delete(p0: *mut __shared_ptr_emplace<bool>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<bool>) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<bool>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<bool>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_BOOL_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<bool> {
            destroy: shared_ptr_emplace_bool_vtable_destroy,
            delete: shared_ptr_emplace_bool_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_bool_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_bool_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_bool_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable_destroy(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable_delete(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<RelativeDateTimeFormatter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<RelativeDateTimeFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<RelativeDateTimeFormatter> {
        destroy: shared_ptr_emplace_relative_date_time_formatter_vtable_destroy,
        delete: shared_ptr_emplace_relative_date_time_formatter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_relative_date_time_formatter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable_destroy(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable_delete(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<LocalizedNumberFormatter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<LocalizedNumberFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<LocalizedNumberFormatter> {
        destroy: shared_ptr_emplace_localized_number_formatter_vtable_destroy,
        delete: shared_ptr_emplace_localized_number_formatter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_localized_number_formatter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_string_vtable_destroy(p0: *mut __shared_ptr_emplace<string>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_string_vtable_delete(p0: *mut __shared_ptr_emplace<string>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<string>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<string>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<string>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_STRING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<string> {
            destroy: shared_ptr_emplace_string_vtable_destroy,
            delete: shared_ptr_emplace_string_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_string_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_string_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_string_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable_destroy(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable_delete(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<vector<u8, allocator<u8>>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<vector<u8, allocator<u8>>> {
        destroy: shared_ptr_emplace_u8_vector_vtable_destroy,
        delete: shared_ptr_emplace_u8_vector_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_u8_vector_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_u8_vector_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_u8_vector_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_destroy(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<
        SharedPtrEmplaceVtable<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    > {
        destroy: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable_destroy(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<VectorChunkedStreamChunk>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<VectorChunkedStreamChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<VectorChunkedStreamChunk> {
        destroy: shared_ptr_emplace_chunked_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_chunked_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_chunked_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable_destroy(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable_delete(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<VectorChunkedStreamChunk_2> {
        destroy: shared_ptr_emplace_chunked_stream_chunk_2_vtable_destroy,
        delete: shared_ptr_emplace_chunked_stream_chunk_2_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_chunked_stream_chunk_2_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_destroy(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<
        SharedPtrEmplaceVtable<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    > {
        destroy: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_value_vtable_destroy(p0: *mut __shared_ptr_emplace<Global<Value>>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable_delete(p0: *mut __shared_ptr_emplace<Global<Value>>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Global<Value>>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Global<Value>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<Global<Value>>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_VALUE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Global<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<Global<Value>> {
            destroy: shared_ptr_emplace_value_vtable_destroy,
            delete: shared_ptr_emplace_value_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_value_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_value_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_value_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_destroy(p0: *mut __shared_ptr_emplace<ImplResolver>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_delete(p0: *mut __shared_ptr_emplace<ImplResolver>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<ImplResolver>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<ImplResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<ImplResolver>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<ImplResolver>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<ImplResolver> {
            destroy: shared_ptr_emplace_impl_resolver_vtable_destroy,
            delete: shared_ptr_emplace_impl_resolver_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_impl_resolver_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_destroy(p0: *mut __shared_ptr_emplace<WasmStreaming>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_delete(p0: *mut __shared_ptr_emplace<WasmStreaming>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmStreaming>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<WasmStreaming>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<WasmStreaming>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<WasmStreaming>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<WasmStreaming> {
            destroy: shared_ptr_emplace_wasm_streaming_vtable_destroy,
            delete: shared_ptr_emplace_wasm_streaming_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_wasm_streaming_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable_destroy(p0: *mut __shared_ptr_emplace<UniqueArray<u8>>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable_delete(p0: *mut __shared_ptr_emplace<UniqueArray<u8>>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8>>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<UniqueArray<u8>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8>>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_U8_UNIQUE_ARRAY_VTABLE: rt::Const<
    (rt::VTable<SharedPtrEmplaceVtable<UniqueArray<u8>>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<UniqueArray<u8>> {
        destroy: shared_ptr_emplace_u8_unique_array_vtable_destroy,
        delete: shared_ptr_emplace_u8_unique_array_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_u8_unique_array_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable_destroy(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<AsyncCompilationResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<AsyncCompilationResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<AsyncCompilationResolver> {
        destroy: shared_ptr_emplace_async_compilation_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_compilation_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_compilation_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_destroy(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<AsyncInstantiateCompileResultResolver> {
        destroy: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___get_deleter,
        __on_zero_shared_weak:
            shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable_destroy(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable_delete(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<CodeCacheForTesting>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CodeCacheForTesting>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<CodeCacheForTesting> {
        destroy: shared_ptr_emplace_code_cache_for_testing_vtable_destroy,
        delete: shared_ptr_emplace_code_cache_for_testing_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_code_cache_for_testing_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable_destroy(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable_delete(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<CppgcPlatformAdapter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CppgcPlatformAdapter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<CppgcPlatformAdapter> {
        destroy: shared_ptr_emplace_cppgc_platform_adapter_vtable_destroy,
        delete: shared_ptr_emplace_cppgc_platform_adapter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_cppgc_platform_adapter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable_destroy(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DefaultInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultInSandboxAllocator> {
        destroy: shared_ptr_emplace_default_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_counters_vtable_destroy(p0: *mut __shared_ptr_emplace<Counters>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable_delete(p0: *mut __shared_ptr_emplace<Counters>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Counters>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Counters>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Counters>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_COUNTERS_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Counters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<Counters> {
            destroy: shared_ptr_emplace_counters_vtable_destroy,
            delete: shared_ptr_emplace_counters_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_counters_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_counters_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_counters_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable_destroy(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable_delete(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<FutexManagedObjectWaitList>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<FutexManagedObjectWaitList>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<FutexManagedObjectWaitList> {
        destroy: shared_ptr_emplace_futex_managed_object_wait_list_vtable_destroy,
        delete: shared_ptr_emplace_futex_managed_object_wait_list_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_futex_managed_object_wait_list_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable_destroy(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable_delete(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<IcuBreakIteratorWithText>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<IcuBreakIteratorWithText>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<IcuBreakIteratorWithText> {
        destroy: shared_ptr_emplace_icu_break_iterator_with_text_vtable_destroy,
        delete: shared_ptr_emplace_icu_break_iterator_with_text_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_icu_break_iterator_with_text_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable_destroy(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable_delete(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<OperationsBarrier>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<OperationsBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<OperationsBarrier> {
        destroy: shared_ptr_emplace_operations_barrier_vtable_destroy,
        delete: shared_ptr_emplace_operations_barrier_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_operations_barrier_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_operations_barrier_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_operations_barrier_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable_destroy(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<WasmDispatchTableData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmDispatchTableData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<WasmDispatchTableData> {
        destroy: shared_ptr_emplace_wasm_dispatch_table_data_vtable_destroy,
        delete: shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_dispatch_table_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_destroy(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_delete(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<OsrHelper>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<OsrHelper>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<OsrHelper>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<OsrHelper> {
            destroy: shared_ptr_emplace_osr_helper_vtable_destroy,
            delete: shared_ptr_emplace_osr_helper_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_osr_helper_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_osr_helper_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_osr_helper_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_destroy(p0: *mut __shared_ptr_emplace<Recorder>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_delete(p0: *mut __shared_ptr_emplace<Recorder>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Recorder>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Recorder>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Recorder>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_RECORDER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Recorder>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<Recorder> {
            destroy: shared_ptr_emplace_recorder_vtable_destroy,
            delete: shared_ptr_emplace_recorder_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_recorder_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_recorder_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_recorder_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable_destroy(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<NativeModuleWireBytesStorage>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage> {
        destroy: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_destroy,
        delete: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_destroy(p0: *mut __shared_ptr_emplace<SectionBuffer>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_delete(p0: *mut __shared_ptr_emplace<SectionBuffer>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<SectionBuffer>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<SectionBuffer>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<SectionBuffer>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<SectionBuffer>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<SectionBuffer> {
            destroy: shared_ptr_emplace_section_buffer_vtable_destroy,
            delete: shared_ptr_emplace_section_buffer_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_section_buffer_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_section_buffer_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_section_buffer_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_destroy(p0: *mut __shared_ptr_emplace<WasmModule>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_delete(p0: *mut __shared_ptr_emplace<WasmModule>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<WasmModule>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<WasmModule>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<WasmModule>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<WasmModule>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<WasmModule> {
            destroy: shared_ptr_emplace_wasm_module_vtable_destroy,
            delete: shared_ptr_emplace_wasm_module_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_wasm_module_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_wasm_module_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_wasm_module_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable_destroy(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<WasmModuleCoverageData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmModuleCoverageData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<WasmModuleCoverageData> {
        destroy: shared_ptr_emplace_wasm_module_coverage_data_vtable_destroy,
        delete: shared_ptr_emplace_wasm_module_coverage_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_module_coverage_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable_destroy(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<WasmWrapperHandle>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WASM_WRAPPER_HANDLE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmWrapperHandle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<WasmWrapperHandle> {
        destroy: shared_ptr_emplace_wasm_wrapper_handle_vtable_destroy,
        delete: shared_ptr_emplace_wasm_wrapper_handle_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_wrapper_handle_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable_destroy(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DefaultForegroundTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner> {
        destroy: shared_ptr_emplace_default_foreground_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_foreground_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_foreground_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable_destroy(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DefaultJobState>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DEFAULT_JOB_STATE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultJobState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultJobState> {
        destroy: shared_ptr_emplace_default_job_state_vtable_destroy,
        delete: shared_ptr_emplace_default_job_state_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_job_state_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_job_state_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_job_state_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner> {
        destroy: shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_destroy(p0: *mut __shared_ptr_emplace<InjectedScript>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_delete(p0: *mut __shared_ptr_emplace<InjectedScript>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<InjectedScript>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<InjectedScript>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<InjectedScript>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<InjectedScript>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<InjectedScript> {
            destroy: shared_ptr_emplace_injected_script_vtable_destroy,
            delete: shared_ptr_emplace_injected_script_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_injected_script_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_injected_script_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_injected_script_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_destroy(p0: *mut __shared_ptr_emplace<StackFrame>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_delete(p0: *mut __shared_ptr_emplace<StackFrame>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<StackFrame>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<StackFrame>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<StackFrame>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<StackFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<StackFrame> {
            destroy: shared_ptr_emplace_stack_frame_vtable_destroy,
            delete: shared_ptr_emplace_stack_frame_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_stack_frame_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_stack_frame_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_stack_frame_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable_destroy(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable_delete(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<V8DebuggerBarrier>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<V8DebuggerBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<V8DebuggerBarrier> {
        destroy: shared_ptr_emplace_v8_debugger_barrier_vtable_destroy,
        delete: shared_ptr_emplace_v8_debugger_barrier_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_v8_debugger_barrier_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_destroy(p0: *mut __shared_ptr_emplace<AsyncCallbacks>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_delete(p0: *mut __shared_ptr_emplace<AsyncCallbacks>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncCallbacks>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<AsyncCallbacks>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<AsyncCallbacks>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<AsyncCallbacks>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<AsyncCallbacks> {
            destroy: shared_ptr_emplace_async_callbacks_vtable_destroy,
            delete: shared_ptr_emplace_async_callbacks_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_async_callbacks_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_async_callbacks_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_async_callbacks_vtable___on_zero_shared_weak,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPtrSharedPtrDefaultDeleteArray {
    pub _empty: u8,
}

impl shared_ptr<UMemory> {
    #[inline]
    pub unsafe fn from_shared_ptr_localized_number_formatter(__r: Ptr<shared_ptr<LocalizedNumberFormatter>>) -> Self {
        let this = Self {
            __ptr: if __r.__ptr.is_null() {
                Ptr::null()
            } else {
                __r.__ptr.cast::<u8>().add(size_of::<NumberFormatterSettings<LocalizedNumberFormatter>>()).cast()
            },
            __cntrl: __r.__cntrl,
            _of: PhantomData,
        };
        __r.m().__ptr = Ptr::null();
        __r.m().__cntrl = Ptr::null();
        this
    }
}

impl shared_ptr<[i8; 0], i8> {
    #[inline]
    pub unsafe fn from_unique_ptr_i8(__r: Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>) -> Self {
        let mut this = Self { __ptr: __r.get(), __cntrl: Ptr::null(), _of: PhantomData };
        this.__cntrl = (if !this.__ptr.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<SharedPtrPointerI8Ptr>()).cast::<SharedPtrPointerI8Ptr>(),
                SharedPtrPointerI8Ptr::new_i8_array(__r.get(), *__r.get_deleter(), rt::zeroed!(allocator<[i8; 0]>)),
            )
        } else {
            Ptr::<SharedPtrPointerI8Ptr>::null()
        })
        .cast();
        __r.release();
        this
    }
}

impl shared_ptr<Allocator> {
    #[inline]
    pub unsafe fn assign_shared_ptr_default_in_sandbox_allocator(
        &self,
        __r: Ptr<shared_ptr<DefaultInSandboxAllocator>>,
    ) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::from_shared_ptr(__r)).0).swap(self.p());
        self.p()
    }
}

impl shared_ptr<PageAllocator> {
    #[inline]
    pub unsafe fn assign_unique_ptr_virtual_address_space_page_allocator(
        &self,
        __r: Ptr<unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>>,
    ) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::from_unique_ptr_2(__r)).0).swap(self.p());
        self.p()
    }
}

impl shared_ptr<[FastApiData; 0], FastApiData> {
    #[inline]
    pub unsafe fn index(self, __i: isize) -> Ptr<FastApiData> { self.__ptr.offset(__i) }
}

impl shared_ptr<DefaultJobState> {
    #[inline]
    pub unsafe fn __create_with_control_block_default_job_state(
        __p: Ptr<DefaultJobState>,
        __cntrl: Ptr<__shared_ptr_emplace<DefaultJobState>>,
    ) -> Self {
        let mut r = Self::new();
        let _r = rt::guard(r.p());
        r.__ptr = __p;
        r.__cntrl = __cntrl.cast();
        r.__enable_weak_this(if r.__ptr.is_null() { Ptr::null() } else { r.__ptr.cast::<u8>().add(8).cast() }, r.__ptr);
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl_relative_date_time_formatter(
    __alloc: allocator<RelativeDateTimeFormatter>,
    __args: Ptr<Locale>,
    __args_2: Ptr<NumberFormat>,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: Ptr<UErrorCode>,
) -> shared_ptr<RelativeDateTimeFormatter> {
    rt::object!(guard = AllocationGuardRelativeDateTimeFormatter::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args, __args_2, __args_3, __args_4, __args_5);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block(control_block.__get_elem(), control_block)
}

pub unsafe fn __allocate_shared_impl_counters(
    __alloc: allocator<Counters>,
    __args: Ptr<isolate::Isolate>,
) -> shared_ptr<Counters> {
    rt::object!(guard = AllocationGuardCounters::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block_2(control_block.__get_elem(), control_block)
}

pub unsafe fn __allocate_shared_impl_recorder(__alloc: allocator<Recorder>) -> shared_ptr<Recorder> {
    rt::object!(guard = AllocationGuardRecorder::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block_2(control_block.__get_elem(), control_block)
}

pub unsafe fn __allocate_shared_impl_stack_frame(
    __alloc: allocator<StackFrame>,
    __args: Ptr<String16>,
    __args_2: i32,
    __args_3: Ptr<String16>,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame> {
    rt::object!(guard = AllocationGuardStackFrame::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block(control_block.__get_elem(), control_block)
}

pub unsafe fn allocate_shared_relative_date_time_formatter(
    __a: allocator<RelativeDateTimeFormatter>,
    __args: Ptr<Locale>,
    __args_2: Ptr<NumberFormat>,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: Ptr<UErrorCode>,
) -> shared_ptr<RelativeDateTimeFormatter> {
    __allocate_shared_impl_relative_date_time_formatter(__a, __args, __args_2, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_counters(
    __a: allocator<Counters>,
    __args: Ptr<isolate::Isolate>,
) -> shared_ptr<Counters> {
    __allocate_shared_impl_counters(__a, __args)
}

pub unsafe fn allocate_shared_recorder(__a: allocator<Recorder>) -> shared_ptr<Recorder> {
    __allocate_shared_impl_recorder(__a)
}

pub unsafe fn allocate_shared_stack_frame(
    __a: allocator<StackFrame>,
    __args: Ptr<String16>,
    __args_2: i32,
    __args_3: Ptr<String16>,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame> {
    __allocate_shared_impl_stack_frame(__a, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

pub unsafe fn make_shared_relative_date_time_formatter(
    __args: Ptr<Locale>,
    __args_2: Ptr<NumberFormat>,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: Ptr<UErrorCode>,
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

pub unsafe fn make_shared_counters(__args: Ptr<isolate::Isolate>) -> shared_ptr<Counters> {
    allocate_shared_counters(rt::zeroed!(allocator<Counters>), __args)
}

pub unsafe fn make_shared_recorder() -> shared_ptr<Recorder> {
    allocate_shared_recorder(rt::zeroed!(allocator<Recorder>))
}

pub unsafe fn make_shared_stack_frame(
    __args: Ptr<String16>,
    __args_2: i32,
    __args_3: Ptr<String16>,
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

pub unsafe fn static_pointer_cast(__r: Ptr<shared_ptr<UMemory>>) -> shared_ptr<LocalizedNumberFormatter> {
    let p = __r.get();
    shared_ptr::with_u_memory(
        __r,
        if p.is_null() {
            Ptr::null()
        } else {
            p.cast::<u8>().sub(size_of::<NumberFormatterSettings<LocalizedNumberFormatter>>()).cast()
        },
    )
}

impl weak_ptr<EvaluateCallback> {
    #[inline]
    pub unsafe fn use_count(self) -> isize { if !self.__cntrl.is_null() { self.__cntrl.use_count() } else { 0 } }
}

pub unsafe fn atomic_load(__p: Ptr<shared_ptr<UniqueArray<u8>>>) -> shared_ptr<UniqueArray<u8>> {
    let m = Ptr::new(__get_sp_mut(__p.raw() as *const rt::c_void));
    lock_3(m.raw());
    let mut q = shared_ptr::new_copy(*__p);
    let _q = rt::guard(q.p());
    unlock_2(m.raw());
    core::mem::forget(_q);
    q
}

pub unsafe fn atomic_store(__p: Ptr<shared_ptr<UniqueArray<u8>>>, mut __r: shared_ptr<UniqueArray<u8>>) {
    let _r = rt::guard(__r.p());
    let m = Ptr::new(__get_sp_mut(__p.raw() as *const rt::c_void));
    lock_3(m.raw());
    __p.swap(__r.p());
    unlock_2(m.raw());
}

// uninitialized_move

#[inline]
pub unsafe fn __uninitialized_move(
    mut __ifirst: Ptr<TranslatedFrame>,
    __ilast: Ptr<TranslatedFrame>,
    mut __ofirst: Ptr<TranslatedFrame>,
    __stop_moving: __always_false,
    __iter_move: UninitializedMoveClosurePtr<Ptr<TranslatedFrame>>,
) -> __in_out_result<Ptr<TranslatedFrame>, Ptr<TranslatedFrame>> {
    let mut idx = __ofirst;
    rt::local!(__exception_guard_noexceptions<UninitializedMoveClosure<TranslatedFrame>>, mut guard = __make_exception_guard::<UninitializedMoveClosure<TranslatedFrame>, __exception_guard_noexceptions<UninitializedMoveClosure<TranslatedFrame>>>(UninitializedMoveClosure::<TranslatedFrame> { __ofirst: __ofirst.p(), __idx: idx.p() }));
    while __ifirst != __ilast && !__stop_moving.call(idx.p()) {
        idx.construct_move(__iter_move.call(__ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    guard.__complete();
    __in_out_result::<Ptr<TranslatedFrame>, Ptr<TranslatedFrame>> { __in: __ifirst, __out: idx }
}

#[inline]
pub unsafe fn uninitialized_move(
    __ifirst: Ptr<TranslatedFrame>,
    __ilast: Ptr<TranslatedFrame>,
    __ofirst: Ptr<TranslatedFrame>,
) -> Ptr<TranslatedFrame> {
    let iter_move = UninitializedMoveClosurePtr::<Ptr<TranslatedFrame>> { _empty: 0, _of: PhantomData };
    let result = __uninitialized_move(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: Ptr<allocator<i32>>,
    __first1: __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>,
    __last1: __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>,
    mut __first2: Ptr<i32>,
) -> Ptr<i32> {
    let mut destruct_first = __first2;
    rt::local!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<i32>, Ptr<i32>>>, mut guard = __make_exception_guard::<AllocatorDestroyRangeReverse<allocator<i32>, Ptr<i32>>, __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<i32>, Ptr<i32>>>>(AllocatorDestroyRangeReverse::new(__alloc, destruct_first.p(), __first2.p())));
    while ne_tree_const_iterator(__first1, __last1) {
        allocator_traits::<allocator<i32>>::construct_with_arg::<_, Ptr<i32>, _, _, 0, 0, false>(
            *__alloc,
            __first2,
            *__first1.deref(),
        );
        __first1.inc();
        __first2 = __first2.add(1);
    }
    guard.__complete();
    __first2
}

impl default_delete<BasicTimeZone> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BasicTimeZone>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<BasicTimeZoneVtable>>()).delete)(__ptr.raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CustomSpaceBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<heap::Heap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<heap::Heap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<Visitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Visitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentMarkingTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentSweepTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FreeHandlerBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FreeHandlerBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<VerificationVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VerificationVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BaseSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BaseSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ClassNameAsHeapObjectNameScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ClassNameAsHeapObjectNameScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CompactionWorklists> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompactionWorklists>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentMarkingVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<GCInvokerImplGCTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCInvokerImplGCTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GCInvokerImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCInvokerImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<crate::src::heap::cppgc_internal::heap::Heap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<crate::src::heap::cppgc_internal::heap::Heap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapGrowingImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapGrowingImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LargePageSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LargePageSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Marker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Marker>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalMarkingTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MarkerBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkerBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MarkingStateBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkingStateBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MetricRecorder> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MetricRecorder>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NormalPageSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NormalPageSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PageBackend> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageBackend>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PageMemoryRegion> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageMemoryRegion>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PreFinalizerHandler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PreFinalizerHandler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StatsCollector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatsCollector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalSweepTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SweeperImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SweeperImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SweepingOnMutatorThreadObserver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SweepingOnMutatorThreadObserver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WeakCallbackJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Stack> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Stack>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<WorklistLocal<Ptr<Ptr<rt::c_void>>, 256>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WorklistLocal<Ptr<Ptr<rt::c_void>>, 256>>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BreakIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BreakIterator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<BreakIteratorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Calendar> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Calendar>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CalendarVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Collator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Collator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CollatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DateIntervalFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DateIntervalFormat>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DateIntervalFormatVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DateTimePatternGenerator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DateTimePatternGenerator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DateTimePatternGeneratorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ListFormatter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ListFormatter>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ListFormatterVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Locale> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Locale>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<LocaleVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<LocaleDisplayNames> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LocaleDisplayNames>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<LocaleDisplayNamesVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<NumberingSystem> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NumberingSystem>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<NumberingSystemVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<PluralRules> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PluralRules>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PluralRulesVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SimpleDateFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SimpleDateFormat>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SimpleDateFormatVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<StringEnumeration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringEnumeration>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StringEnumerationVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TimeZone> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TimeZone>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TimeZoneVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<UnicodeString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnicodeString>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<UnicodeStringVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<__empty_state> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<__empty_state>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<__loop> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<__loop>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<__node> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<__node>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<__thread_struct> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<__thread_struct>) {
        if !__ptr.is_null() {
            dispose_45(__ptr.raw());
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MapWireBytesRef> {
    #[inline]
    pub unsafe fn call_u32(self, __ptr: Ptr<MapWireBytesRef>) {
        if !__ptr.is_null() {
            __ptr.destroy_4();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ostream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ostream>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<OstreamVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<UnorderedMapInspectedContext> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnorderedMapInspectedContext>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<UnorderedSetHeapObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnorderedSetHeapObject>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<AllocationProfile> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationProfile>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ArrayBufferAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ArrayBufferAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConvertableToTraceFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CppHeap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CppHeap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CustomSpaceStatisticsReceiver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DiscardedSamplesDelegate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<EmbedderGraphNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmbedderGraphNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<Extension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Extension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Global<Script>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Global<Script>>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<IdleTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IdleTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JobHandle> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobHandle>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MeasureMemoryDelegate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<PageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<Platform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Platform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PropertyDescriptor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PropertyDescriptor>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopedBlockingCall>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopedBoostablePriority>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CachedData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CachedData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ConsumeCodeCacheTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConsumeCodeCacheTask>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ExternalSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalSourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalSourceStreamBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FlexibleExternalSourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<Task> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Task>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TracingController> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TracingController>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmModuleCompilationImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WasmModuleCompilationImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<WasmStreamingImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WasmStreamingImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BoundedPageAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmulatedVirtualAddressSubspace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Mutex> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Mutex>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MemoryMappedFile> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryMappedFile>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<page_allocator::PageAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RegionAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RegionAllocator>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VirtualAddressSpacePageAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RecursionLevel> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RecursionLevel>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<bigint::Platform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<bigint::Platform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Storage> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Storage>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PropertyIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PropertyIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ScopeIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopeIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StackTraceIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StackTraceIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncCompilationResolver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AsyncGC> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncGC>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BackgroundCollectionInterruptTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackgroundCollectionInterruptTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelableFuncTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CancelableFuncTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelableIdleFuncTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CancelableIdleFuncTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CollectCustomSpaceStatisticsAtLastGCTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DebugWasmScopeIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugWasmScopeIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DefaultAssemblerBuffer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DefaultAssemblerBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternalAssemblerBufferImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalAssemblerBufferImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ICU4CPluralRulesBackend> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ICU4CPluralRulesBackend>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InstantiateBytesResultResolver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InstantiateBytesResultResolver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JsonTraceValue> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JsonTraceValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MoveListenerImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MoveListenerImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelClearingJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ParallelItem> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelItem>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<RememberedSetUpdatingItem> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RememberedSetUpdatingItem>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RunInterruptsTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<SourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SweepingOnMutatorThreadForGlobalHandlesObserver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnifiedHeapVerificationVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ActivateMemoryReducerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ActivateMemoryReducerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AlignedCachedData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AlignedCachedData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AllocationObserver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationObserver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AllocationTracker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationTracker>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AllocatorPolicy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocatorPolicy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<SweepingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SweepingJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ArrayBufferSweeperSweepingState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ArrayBufferSweeperSweepingState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ArrayBufferSweeper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ArrayBufferSweeper>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AssemblerBuffer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AssemblerBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AstValueFactory> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AstValueFactory>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AsyncWaiterTimeoutTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncWaiterTimeoutTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BackgroundCompileTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackgroundCompileTask>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BackgroundDeserializeTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackgroundDeserializeTask>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BackingStore> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackingStore>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BasicBlockProfilerData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BasicBlockProfilerData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BufferedCharacterStream<SharedSourceStream<u8>>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BufferedCharacterStream<SharedSourceStream<u8>>>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelableIdleTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CancelableIdleTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelableTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CancelableTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelableTaskManager> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CancelableTaskManager>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CodeAddressMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeAddressMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeEntryRareData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeEntryRareData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CodeLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeRange> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeRange>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeTracer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeTracer>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<CollectionBarrier> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CollectionBarrier>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CompilationStatistics> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompilationStatistics>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JobTaskMajor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTaskMajor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JobTaskMinor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTaskMinor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TaskState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TaskState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ConcurrentMarking> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentMarking>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentUnifiedHeapMarkingVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConservativeTracedHandlesMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConservativeTracedHandlesMarkingVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConsumedPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConsumedPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Coverage> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Coverage>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MetricRecorderAdapter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MetricRecorderAdapter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<cpp_heap::CppHeap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<cpp_heap::CppHeap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CppMarkingState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CppMarkingState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CpuProfile> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuProfile>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuProfileMaxSamplesCallbackTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CpuProfiler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuProfiler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CpuProfilesCollection> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuProfilesCollection>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuTraceMarkExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TemporaryObjectsTracker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TemporaryObjectsTracker>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DebugPropertyIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugPropertyIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DebugScopeIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugScopeIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DeoptimizedFrameInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DeoptimizedFrameInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<DisableBreak> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DisableBreak>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DisplayNamesInternal> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DisplayNamesInternal>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<EmbedderStackStateScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmbedderStackStateScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<EmbedderState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmbedderState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<EphemeronRememberedSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EphemeronRememberedSet>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Evacuator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Evacuator>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalizeStringExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FinalizationRegistryCleanupTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FinalizationRegistryCleanupTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FrameInspector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FrameInspector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AsyncState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<GCExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GCTracer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCTracer>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<NodeSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NodeSpace>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<GlobalSafepoint> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GlobalSafepoint>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<GlobalSafepointInterruptTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GlobalSafepointInterruptTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AllocationTrackerForDebugging> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationTrackerForDebugging>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapEntriesAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapEntriesAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapObjectsFilter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapObjectsFilter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapObjectsMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapObjectsMap>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<HeapProfiler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapProfiler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapProfilerNativeMoveListener> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapProfilerNativeMoveListener>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<HeapSnapshot> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeapSnapshot>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<HeartbeatTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<HeartbeatTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CanonicalHandlesMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CanonicalHandlesMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IncrementalMarking> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalMarking>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<IncrementalMarkingJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalMarkingJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IncrementalMarkingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalMarkingJob>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<IsolateSafepoint> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IsolateSafepoint>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<JitLogger> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JitLogger>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<JumpOptimizationInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JumpOptimizationInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<LazyCompileDispatcherJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LazyCompileDispatcherJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LazyCompileDispatcher> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LazyCompileDispatcher>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LimitBasedMemoryReducerTimerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LimitBasedMemoryReducerTimerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LimitBasedMemoryReducer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LimitBasedMemoryReducer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LocalHandles> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LocalHandles>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LocalIsolate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LocalIsolate>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LogFileMessageBuilder> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LogFileMessageBuilder>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LogFile> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LogFile>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LowLevelLogger> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LowLevelLogger>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MainMarkingVisitor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MarkCompactCollector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkCompactCollector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MarkingBarrier> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkingBarrier>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MarkingWorklistsLocal> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkingWorklistsLocal>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MarkingWorklists> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MarkingWorklists>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<memory_measurement::MeasureMemoryDelegate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MemoryAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryAllocator>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MemoryMeasurement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryMeasurement>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PreparePagesTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PreparePagesTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ReleasePooledChunksTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReleasePooledChunksTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MemoryPool> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryPool>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MemoryPressureInterruptTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryPressureInterruptTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MemoryReducerTimerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryReducerTimerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MemoryReducer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryReducer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MemoryReducerBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MemoryReducerBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MinorGCHeapGrowing> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorGCHeapGrowing>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MinorGCJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorGCJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MinorGCJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorGCJob>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MinorMarkSweepCollector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorMarkSweepCollector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<NewLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NewLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ObjectIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ObjectIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ObjectStats> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ObjectStats>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<OldLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OldLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OldSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OldSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OnHeapConsumedPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OnHeapConsumedPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OptimizedCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<OptimizingCompileTaskExecutorCompileTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OptimizingCompileTaskExecutorCompileTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OptimizingCompileTaskExecutor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OptimizingCompileTaskExecutor>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageEvacuationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PagedNewSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PagedNewSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PagedSpaceAllocatorPolicy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PagedSpaceAllocatorPolicy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ParallelPreparserJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelPreparserJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ParallelPreparserWorker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelPreparserWorker>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ParallelPreparser> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelPreparser>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PerfBasicLogger> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PerfBasicLogger>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PerfJitLogger> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PerfJitLogger>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PersistentHandles> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PersistentHandles>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PersistentHandlesList> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PersistentHandlesList>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PluralRulesInternal> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PluralRulesInternal>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PointersUpdatingJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PostponeInterruptsScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PostponeInterruptsScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Profiler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Profiler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfilerCodeObserver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProfilerCodeObserver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfilerEventsProcessor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProfilerEventsProcessor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfilerListener> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProfilerListener>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfilingScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProfilingScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ReadOnlyArtifacts> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReadOnlyArtifacts>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ReadOnlyHeap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReadOnlyHeap>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ResolveAsyncWaiterPromisesTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ResolveAsyncWaiterPromisesTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SafepointScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SafepointScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AllocationNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationNode>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SamplingHeapProfilerSample> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SamplingHeapProfilerSample>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SamplingHeapProfiler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SamplingHeapProfiler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SamplingThread> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SamplingThread>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Scavenger> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Scavenger>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<QuarantinedPageSweeperJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<QuarantinedPageSweeperJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<QuarantinedPageSweeper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<QuarantinedPageSweeper>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ScavengerCollector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScavengerCollector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScavengerJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ScriptStreamingData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScriptStreamingData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SemiSpaceNewSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SemiSpaceNewSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SharedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SharedObjectConveyorHandles> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedObjectConveyorHandles>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SharedReadOnlySpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedReadOnlySpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SharedSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SharedTrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedTrustedLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SharedTrustedSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedTrustedSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SourcePositionTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SourcePositionTable>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<Space> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Space>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<StatisticsExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatisticsExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StickySpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StickySpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StressConcurrentAllocationTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StressConcurrentAllocationTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BlockVector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BlockVector>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StringForwardingTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringForwardingTable>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StringTableData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringTableData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            StringTableData::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<StringTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringTable>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StringsStorage> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringsStorage>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<MajorSweeperJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MajorSweeperJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<MinorSweeperJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorSweeperJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Sweeper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Sweeper>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TaskOnContextDispose> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TaskOnContextDispose>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Ticker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Ticker>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TracingCpuProfilerImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TriggerFailureExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TrustedLargeObjectSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TrustedSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TrustedSpace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TurbofanCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TurbofanCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TypedSlots> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TypedSlots>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnbufferedCharacterStream<SharedSourceStream<u16>>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnbufferedCharacterStream<SharedSourceStream<u16>>>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnifiedHeapMarker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnifiedHeapMarker>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnoptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnoptimizedCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnreachableObjectsFilter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnreachableObjectsFilter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UpdatingItem> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UpdatingItem>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Utf16CharacterStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Utf16CharacterStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WeakObjectsLocal> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WeakObjectsLocal>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>> {
    #[inline]
    pub unsafe fn call(
        self,
        __ptr: Ptr<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>,
    ) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<YoungGenerationRememberedSetsMarkingWorklist> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<YoungGenerationRememberedSetsMarkingWorklist>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<YoungPendingAllocations> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<YoungPendingAllocations>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Zone> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Zone>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ZoneConsumedPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ZoneConsumedPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BaselineBatchCompilerJob>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BytecodeOffsetIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BytecodeOffsetIterator>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<JobDispatcher> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobDispatcher>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConcurrentBaselineCompiler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentBaselineCompiler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CodeAssemblerExceptionHandlerLabel> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeAssemblerExceptionHandlerLabel>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CodeAssemblerTurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeAssemblerTurboshaftCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeGenerator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeGenerator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<JSHeapBroker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JSHeapBroker>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PipelineCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PipelineCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TurbofanPipelineStatistics> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TurbofanPipelineStatistics>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<TurboshaftAssemblerBuiltinCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TurboshaftAssemblerBuiltinCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmTurboshaftWrapperCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WasmTurboshaftWrapperCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StatsScope> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatsScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PipelineData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PipelineData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TurboshaftCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InterpreterCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InterpreterCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PrototypeAssignments> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PrototypeAssignments>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MaglevCodeGenerator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevCodeGenerator>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MaglevCompilationInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevCompilationInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MaglevCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<MaglevConcurrentDispatcherJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevConcurrentDispatcherJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MaglevGraphLabeller> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevGraphLabeller>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MaglevPipelineStatistics> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevPipelineStatistics>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<MaglevPrintingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevPrintingVisitor>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DelayedEventBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DelayedEventBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<RecorderTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RecorderTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BytecodeSequenceNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BytecodeSequenceNode>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<RegExpMacroAssembler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RegExpMacroAssembler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackgroundCompileJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallMoreFunctionsCanBeSerializedCallback> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CallMoreFunctionsCanBeSerializedCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ClearWeakScriptHandleTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ClearWeakScriptHandleTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CompilationUnitBuilder> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompilationUnitBuilder>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<QueueImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<QueueImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DebugSideTableBuilder> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugSideTableBuilder>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TriggerCodeCachingAfterTimeoutTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ValidateFunctionsTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmGCForegroundTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WasmGCForegroundTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WriteOutPGOTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AssumptionsJournal> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AssumptionsJournal>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CompilationStateCallback> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompilationStateCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CompileStep> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompileStep>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AsyncCompileJobCompileTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncCompileJobCompileTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AsyncCompileJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncCompileJob>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AsyncStreamingProcessor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncStreamingProcessor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CompilationEventCallback> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompilationEventCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CompilationState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompilationState>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            CompilationState::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<DebugInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DebugInfoImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugInfoImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DebugSideTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugSideTable>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DecodedNameSection> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DecodedNameSection>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DeserializeCodeTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InstantiationResultResolver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InstantiationResultResolver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LiftoffFrameDescriptionForDeopt> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LiftoffFrameDescriptionForDeopt>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ModuleDecoderImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ModuleDecoderImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NamesProvider> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NamesProvider>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<NativeModule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NativeModule>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<OffsetsProvider> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OffsetsProvider>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfileInformation> {
    #[inline]
    pub unsafe fn call_profile_information(self, __ptr: Ptr<ProfileInformation>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StackMemory> {
    #[inline]
    pub unsafe fn call_stack_memory(self, __ptr: Ptr<StackMemory>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            Malloced::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<DecodeFunctionBody> {
    #[inline]
    pub unsafe fn call_decode_function_body(self, __ptr: Ptr<DecodeFunctionBody>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodeFunctionLength> {
    #[inline]
    pub unsafe fn call_decode_function_length(self, __ptr: Ptr<DecodeFunctionLength>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodeNumberOfFunctions> {
    #[inline]
    pub unsafe fn call_decode_number_of_functions(self, __ptr: Ptr<DecodeNumberOfFunctions>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodeSectionID> {
    #[inline]
    pub unsafe fn call_decode_section_id(self, __ptr: Ptr<DecodeSectionID>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodeSectionLength> {
    #[inline]
    pub unsafe fn call_decode_section_length(self, __ptr: Ptr<DecodeSectionLength>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodeSectionPayload> {
    #[inline]
    pub unsafe fn call_decode_section_payload(self, __ptr: Ptr<DecodeSectionPayload>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DecodingState> {
    #[inline]
    pub unsafe fn call_decoding_state(self, __ptr: Ptr<DecodingState>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StreamingDecoder> {
    #[inline]
    pub unsafe fn call_streaming_decoder(self, __ptr: Ptr<StreamingDecoder>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StreamingProcessor> {
    #[inline]
    pub unsafe fn call_streaming_processor(self, __ptr: Ptr<StreamingProcessor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_validate_functions_streaming_job(self, __ptr: Ptr<ValidateFunctionsStreamingJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmCode> {
    #[inline]
    pub unsafe fn call_wasm_code(self, __ptr: Ptr<WasmCode>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CurrentGCInfo> {
    #[inline]
    pub unsafe fn call_current_gc_info(self, __ptr: Ptr<CurrentGCInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<IsolateInfo> {
    #[inline]
    pub unsafe fn call_isolate_info(self, __ptr: Ptr<IsolateInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<LogCodesTask> {
    #[inline]
    pub unsafe fn call_log_codes_task(self, __ptr: Ptr<LogCodesTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NativeModuleInfo> {
    #[inline]
    pub unsafe fn call_native_module_info(self, __ptr: Ptr<NativeModuleInfo>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<WasmFunctionCoverageData> {
    #[inline]
    pub unsafe fn call_wasm_function_coverage_data(self, __ptr: Ptr<WasmFunctionCoverageData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<WasmModuleSourceMap> {
    #[inline]
    pub unsafe fn call_wasm_module_source_map(self, __ptr: Ptr<WasmModuleSourceMap>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_default_job_handle(self, __ptr: Ptr<DefaultJobHandle>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_default_job_worker(self, __ptr: Ptr<DefaultJobWorker>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DefaultPlatform> {
    #[inline]
    pub unsafe fn call_default_platform(self, __ptr: Ptr<DefaultPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread> {
    #[inline]
    pub unsafe fn call_worker_thread(self, __ptr: Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TraceBuffer> {
    #[inline]
    pub unsafe fn call_trace_buffer(self, __ptr: Ptr<TraceBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TraceBufferChunk> {
    #[inline]
    pub unsafe fn call_trace_buffer_chunk(self, __ptr: Ptr<TraceBufferChunk>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TraceConfig> {
    #[inline]
    pub unsafe fn call_trace_config(self, __ptr: Ptr<TraceConfig>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TraceWriter> {
    #[inline]
    pub unsafe fn call_trace_writer(self, __ptr: Ptr<TraceWriter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: Ptr<v8_tracing::TracingController>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Sampler> {
    #[inline]
    pub unsafe fn call_sampler(self, __ptr: Ptr<Sampler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<TracedValue> {
    #[inline]
    pub unsafe fn call_traced_value(self, __ptr: Ptr<TracedValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Notification> {
    #[inline]
    pub unsafe fn call_notification(self, __ptr: Ptr<Notification>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PreSerialized> {
    #[inline]
    pub unsafe fn call_pre_serialized(self, __ptr: Ptr<PreSerialized>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProtocolError> {
    #[inline]
    pub unsafe fn call_protocol_error(self, __ptr: Ptr<ProtocolError>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Response> {
    #[inline]
    pub unsafe fn call_response(self, __ptr: Ptr<Response>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DeferredMessage> {
    #[inline]
    pub unsafe fn call_deferred_message(self, __ptr: Ptr<DeferredMessage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WeakPtr> {
    #[inline]
    pub unsafe fn call_weak_ptr(self, __ptr: Ptr<WeakPtr>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DomainDispatcher> {
    #[inline]
    pub unsafe fn call_domain_dispatcher(self, __ptr: Ptr<DomainDispatcher>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IncomingDeferredMessage> {
    #[inline]
    pub unsafe fn call_incoming_deferred_message(self, __ptr: Ptr<IncomingDeferredMessage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OutgoingDeferredMessage> {
    #[inline]
    pub unsafe fn call_outgoing_deferred_message(self, __ptr: Ptr<OutgoingDeferredMessage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ParserHandler> {
    #[inline]
    pub unsafe fn call_parser_handler(self, __ptr: Ptr<ParserHandler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Serializable> {
    #[inline]
    pub unsafe fn call_serializable(self, __ptr: Ptr<Serializable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BigIntMirror> {
    #[inline]
    pub unsafe fn call_bigint_mirror(self, __ptr: Ptr<BigIntMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_empty_string_buffer(self, __ptr: Ptr<EmptyStringBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FunctionMirror> {
    #[inline]
    pub unsafe fn call_function_mirror(self, __ptr: Ptr<FunctionMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_heap_snapshot_progress(self, __ptr: Ptr<HeapSnapshotProgress>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_inspectable_heap_object(self, __ptr: Ptr<InspectableHeapObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LocationMirror> {
    #[inline]
    pub unsafe fn call_location_mirror(self, __ptr: Ptr<LocationMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NumberMirror> {
    #[inline]
    pub unsafe fn call_number_mirror(self, __ptr: Ptr<NumberMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ObjectMirror> {
    #[inline]
    pub unsafe fn call_object_mirror(self, __ptr: Ptr<ObjectMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PrimitiveValueMirror> {
    #[inline]
    pub unsafe fn call_primitive_value_mirror(self, __ptr: Ptr<PrimitiveValueMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<StringBuffer16> {
    #[inline]
    pub unsafe fn call_string_buffer16(self, __ptr: Ptr<StringBuffer16>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<StringBuffer8> {
    #[inline]
    pub unsafe fn call_string_buffer8(self, __ptr: Ptr<StringBuffer8>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SymbolMirror> {
    #[inline]
    pub unsafe fn call_symbol_mirror(self, __ptr: Ptr<SymbolMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AsyncStackTrace> {
    #[inline]
    pub unsafe fn call_async_stack_trace(self, __ptr: Ptr<AsyncStackTrace>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DeepSerializationResult> {
    #[inline]
    pub unsafe fn call_deep_serialization_result(self, __ptr: Ptr<DeepSerializationResult>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DeepSerializedValue> {
    #[inline]
    pub unsafe fn call_deep_serialized_value(self, __ptr: Ptr<DeepSerializedValue>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DisassemblyCollectorImpl> {
    #[inline]
    pub unsafe fn call_disassembly_collector_impl(self, __ptr: Ptr<DisassemblyCollectorImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ProtocolPromiseHandler> {
    #[inline]
    pub unsafe fn call_protocol_promise_handler(self, __ptr: Ptr<ProtocolPromiseHandler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ContextCollectedCallbacks> {
    #[inline]
    pub unsafe fn call_context_collected_callbacks(self, __ptr: Ptr<ContextCollectedCallbacks>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InspectedContext> {
    #[inline]
    pub unsafe fn call_inspected_context(self, __ptr: Ptr<InspectedContext>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<StringBuffer> {
    #[inline]
    pub unsafe fn call_string_buffer(self, __ptr: Ptr<StringBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CommandLineAPIScope> {
    #[inline]
    pub unsafe fn call_command_line_api_scope(self, __ptr: Ptr<CommandLineAPIScope>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<V8ConsoleAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_console_agent_impl(self, __ptr: Ptr<V8ConsoleAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8ConsoleMessage> {
    #[inline]
    pub unsafe fn call_v8_console_message(self, __ptr: Ptr<V8ConsoleMessage>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<V8ConsoleMessageStorage> {
    #[inline]
    pub unsafe fn call_v8_console_message_storage(self, __ptr: Ptr<V8ConsoleMessageStorage>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<V8Debugger> {
    #[inline]
    pub unsafe fn call_v8_debugger(self, __ptr: Ptr<V8Debugger>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8DebuggerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_debugger_agent_impl(self, __ptr: Ptr<V8DebuggerAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8DebuggerScript> {
    #[inline]
    pub unsafe fn call_v8_debugger_script(self, __ptr: Ptr<V8DebuggerScript>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8HeapProfilerAgentImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: Ptr<V8HeapProfilerAgentImplGCTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_heap_snapshot_task(self, __ptr: Ptr<HeapSnapshotTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8HeapProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_heap_profiler_agent_impl(self, __ptr: Ptr<V8HeapProfilerAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8Inspector> {
    #[inline]
    pub unsafe fn call_v8_inspector(self, __ptr: Ptr<V8Inspector>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CancelToken> {
    #[inline]
    pub unsafe fn call_cancel_token(self, __ptr: Ptr<CancelToken>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<EvaluateScopeTerminateTask> {
    #[inline]
    pub unsafe fn call_terminate_task(self, __ptr: Ptr<EvaluateScopeTerminateTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8InspectorSessionInspectable> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(self, __ptr: Ptr<V8InspectorSessionInspectable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_v8_inspector_session(self, __ptr: Ptr<V8InspectorSession>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_impl(self, __ptr: Ptr<V8InspectorSessionImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8ProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_profiler_agent_impl(self, __ptr: Ptr<V8ProfilerAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8Regex> {
    #[inline]
    pub unsafe fn call_v8_regex(self, __ptr: Ptr<V8Regex>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<V8RuntimeAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_runtime_agent_impl(self, __ptr: Ptr<V8RuntimeAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<V8SchemaAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_schema_agent_impl(self, __ptr: Ptr<V8SchemaAgentImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8StackTrace> {
    #[inline]
    pub unsafe fn call_v8_stack_trace(self, __ptr: Ptr<V8StackTrace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_v8_stack_trace_impl(self, __ptr: Ptr<V8StackTraceImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ValueMirror> {
    #[inline]
    pub unsafe fn call_value_mirror(self, __ptr: Ptr<ValueMirror>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WrapOptions> {
    #[inline]
    pub unsafe fn call_wrap_options(self, __ptr: Ptr<WrapOptions>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<BinaryValue> {
    #[inline]
    pub unsafe fn call_binary_value(self, __ptr: Ptr<BinaryValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConsoleMessage> {
    #[inline]
    pub unsafe fn call_console_message(self, __ptr: Ptr<ConsoleMessage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: Ptr<DomainDispatcherImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: Ptr<SearchMatch>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Debugger::BreakLocation> {
    #[inline]
    pub unsafe fn call_break_location(self, __ptr: Ptr<Debugger::BreakLocation>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallFrame> {
    #[inline]
    pub unsafe fn call_call_frame(self, __ptr: Ptr<CallFrame>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DebugSymbols> {
    #[inline]
    pub unsafe fn call_debug_symbols(self, __ptr: Ptr<DebugSymbols>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Debugger::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: Ptr<Debugger::DomainDispatcherImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Location> {
    #[inline]
    pub unsafe fn call_location(self, __ptr: Ptr<Location>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LocationRange> {
    #[inline]
    pub unsafe fn call_location_range(self, __ptr: Ptr<LocationRange>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn call_resolved_breakpoint(self, __ptr: Ptr<ResolvedBreakpoint>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Debugger::Scope> {
    #[inline]
    pub unsafe fn call_scope(self, __ptr: Ptr<Debugger::Scope>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ScriptPosition> {
    #[inline]
    pub unsafe fn call_script_position(self, __ptr: Ptr<ScriptPosition>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Debugger::SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: Ptr<Debugger::SearchMatch>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn call_wasm_disassembly_chunk(self, __ptr: Ptr<WasmDisassemblyChunk>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DictionaryValue> {
    #[inline]
    pub unsafe fn call_dictionary_value(self, __ptr: Ptr<DictionaryValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FundamentalValue> {
    #[inline]
    pub unsafe fn call_fundamental_value(self, __ptr: Ptr<FundamentalValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CollectGarbageCallback> {
    #[inline]
    pub unsafe fn call_collect_garbage_callback(self, __ptr: Ptr<CollectGarbageCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TakeHeapSnapshotCallback> {
    #[inline]
    pub unsafe fn call_take_heap_snapshot_callback(self, __ptr: Ptr<TakeHeapSnapshotCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CollectGarbageCallbackImpl> {
    #[inline]
    pub unsafe fn call_collect_garbage_callback_impl(self, __ptr: Ptr<CollectGarbageCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(
        self,
        __ptr: Ptr<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>,
    ) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile(self, __ptr: Ptr<SamplingHeapProfile>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile_node(self, __ptr: Ptr<SamplingHeapProfileNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile_sample(self, __ptr: Ptr<SamplingHeapProfileSample>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TakeHeapSnapshotCallbackImpl> {
    #[inline]
    pub unsafe fn call_take_heap_snapshot_callback_impl(self, __ptr: Ptr<TakeHeapSnapshotCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ListValue> {
    #[inline]
    pub unsafe fn call_list_value(self, __ptr: Ptr<ListValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Protocol::Object> {
    #[inline]
    pub unsafe fn call_object(self, __ptr: Ptr<Protocol::Object>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CoverageRange> {
    #[inline]
    pub unsafe fn call_coverage_range(self, __ptr: Ptr<CoverageRange>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(
        self,
        __ptr: Ptr<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>,
    ) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FunctionCoverage> {
    #[inline]
    pub unsafe fn call_function_coverage(self, __ptr: Ptr<FunctionCoverage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PositionTickInfo> {
    #[inline]
    pub unsafe fn call_position_tick_info(self, __ptr: Ptr<PositionTickInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Profile> {
    #[inline]
    pub unsafe fn call_profile(self, __ptr: Ptr<Profile>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfileNode> {
    #[inline]
    pub unsafe fn call_profile_node(self, __ptr: Ptr<ProfileNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ScriptCoverage> {
    #[inline]
    pub unsafe fn call_script_coverage(self, __ptr: Ptr<ScriptCoverage>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AwaitPromiseCallbackImpl> {
    #[inline]
    pub unsafe fn call_await_promise_callback_impl(self, __ptr: Ptr<AwaitPromiseCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AwaitPromiseCallback> {
    #[inline]
    pub unsafe fn call_await_promise_callback(self, __ptr: Ptr<AwaitPromiseCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallFunctionOnCallback> {
    #[inline]
    pub unsafe fn call_call_function_on_callback(self, __ptr: Ptr<CallFunctionOnCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BackendEvaluateCallback> {
    #[inline]
    pub unsafe fn call_evaluate_callback(self, __ptr: Ptr<BackendEvaluateCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RunScriptCallback> {
    #[inline]
    pub unsafe fn call_run_script_callback(self, __ptr: Ptr<RunScriptCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TerminateExecutionCallback> {
    #[inline]
    pub unsafe fn call_terminate_execution_callback(self, __ptr: Ptr<TerminateExecutionCallback>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallArgument> {
    #[inline]
    pub unsafe fn call_call_argument(self, __ptr: Ptr<CallArgument>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Runtime::CallFrame> {
    #[inline]
    pub unsafe fn call_call_frame(self, __ptr: Ptr<Runtime::CallFrame>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallFunctionOnCallbackImpl> {
    #[inline]
    pub unsafe fn call_call_function_on_callback_impl(self, __ptr: Ptr<CallFunctionOnCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CustomPreview> {
    #[inline]
    pub unsafe fn call_custom_preview(self, __ptr: Ptr<CustomPreview>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Runtime::DeepSerializedValue> {
    #[inline]
    pub unsafe fn call_deep_serialized_value(self, __ptr: Ptr<Runtime::DeepSerializedValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Runtime::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: Ptr<Runtime::DomainDispatcherImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<EntryPreview> {
    #[inline]
    pub unsafe fn call_entry_preview(self, __ptr: Ptr<EntryPreview>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<EvaluateCallbackImpl> {
    #[inline]
    pub unsafe fn call_evaluate_callback_impl(self, __ptr: Ptr<EvaluateCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExceptionDetails> {
    #[inline]
    pub unsafe fn call_exception_details(self, __ptr: Ptr<ExceptionDetails>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn call_execution_context_description(self, __ptr: Ptr<ExecutionContextDescription>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn call_internal_property_descriptor(self, __ptr: Ptr<InternalPropertyDescriptor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ObjectPreview> {
    #[inline]
    pub unsafe fn call_object_preview(self, __ptr: Ptr<ObjectPreview>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn call_private_property_descriptor(self, __ptr: Ptr<PrivatePropertyDescriptor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Runtime::PropertyDescriptor> {
    #[inline]
    pub unsafe fn call_property_descriptor(self, __ptr: Ptr<Runtime::PropertyDescriptor>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PropertyPreview> {
    #[inline]
    pub unsafe fn call_property_preview(self, __ptr: Ptr<PropertyPreview>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RemoteObject> {
    #[inline]
    pub unsafe fn call_remote_object(self, __ptr: Ptr<RemoteObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RunScriptCallbackImpl> {
    #[inline]
    pub unsafe fn call_run_script_callback_impl(self, __ptr: Ptr<RunScriptCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SerializationOptions> {
    #[inline]
    pub unsafe fn call_serialization_options(self, __ptr: Ptr<SerializationOptions>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StackTrace> {
    #[inline]
    pub unsafe fn call_stack_trace(self, __ptr: Ptr<StackTrace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StackTraceId> {
    #[inline]
    pub unsafe fn call_stack_trace_id(self, __ptr: Ptr<StackTraceId>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TerminateExecutionCallbackImpl> {
    #[inline]
    pub unsafe fn call_terminate_execution_callback_impl(self, __ptr: Ptr<TerminateExecutionCallbackImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl default_delete<Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: Ptr<Domain>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Schema::Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: Ptr<Schema::Domain>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Schema::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: Ptr<Schema::DomainDispatcherImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StringValue> {
    #[inline]
    pub unsafe fn call_string_value(self, __ptr: Ptr<StringValue>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Protocol::Value> {
    #[inline]
    pub unsafe fn call_value(self, __ptr: Ptr<Protocol::Value>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl DefaultDeleteArray<[u8; 0]> {
    #[inline]
    pub unsafe fn new(p1: DefaultDeleteArray<[u8; 0]>) -> Self { Self { _empty: 0, _of: PhantomData } }
}

impl DefaultDeleteArray<[OptimizingCompileTaskState; 0]> {
    #[inline]
    pub unsafe fn call_optimizing_compile_task_state(self, __ptr: Ptr<OptimizingCompileTaskState>) {
        if !__ptr.is_null() {
            rt::operator_delete_array_aligned(__ptr.cast::<rt::c_void>(), 64usize);
        }
    }
}

impl unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline]
    pub unsafe fn from_unique_ptr_concurrent_marking_visitor(
        __u: Ptr<unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<Visitor>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_unified_heap_verification_visitor(
        __u: Ptr<unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<Visitor>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_idle_task(
        __u: Ptr<unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_idle_task.p() }, _of: PhantomData };
        _ = default_delete::<IdleTask>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<Task, default_delete<Task>> {
    #[inline]
    pub unsafe fn from_unique_ptr_async_gc(__u: Ptr<unique_ptr<AsyncGC, default_delete<AsyncGC>>>) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_background_collection_interrupt_task(
        __u: Ptr<unique_ptr<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_activate_memory_reducer_task(
        __u: Ptr<unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_async_waiter_timeout_task(
        __u: Ptr<unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_task(
        __u: Ptr<unique_ptr<CancelableTask, default_delete<CancelableTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_finalization_registry_cleanup_task(
        __u: Ptr<unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_global_safepoint_interrupt_task(
        __u: Ptr<unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_heartbeat_task(
        __u: Ptr<unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_incremental_marking_job_task(
        __u: Ptr<unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task(
        __u: Ptr<unique_ptr<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_prepare_pages_task(
        __u: Ptr<unique_ptr<PreparePagesTask, default_delete<PreparePagesTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_release_pooled_chunks_task(
        __u: Ptr<unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_memory_pressure_interrupt_task(
        __u: Ptr<unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task_2(
        __u: Ptr<unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_minor_gc_job_task(
        __u: Ptr<unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_resolve_async_waiter_promises_task(
        __u: Ptr<unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_stress_concurrent_allocation_task(
        __u: Ptr<unique_ptr<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_task_on_context_dispose(
        __u: Ptr<unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_clear_weak_script_handle_task(
        __u: Ptr<unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_wasm_gc_foreground_task(
        __u: Ptr<unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_compile_task(
        __u: Ptr<unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_log_codes_task(
        __u: Ptr<unique_ptr<LogCodesTask, default_delete<LogCodesTask>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_task.p() }, _of: PhantomData };
        _ = default_delete::<Task>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>> {
    #[inline]
    pub unsafe fn from_unique_ptr_on_heap_consumed_preparse_data(
        __u: Ptr<unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ConsumedPreparseData>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_zone_consumed_preparse_data(
        __u: Ptr<unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ConsumedPreparseData>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<DecodingState, default_delete<DecodingState>> {
    #[inline]
    pub unsafe fn from_unique_ptr_decode_number_of_functions(
        __u: Ptr<unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<DecodingState>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_decode_section_length(
        __u: Ptr<unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<DecodingState>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    #[inline]
    pub unsafe fn from_unique_ptr_bigint_mirror(
        __u: Ptr<unique_ptr<BigIntMirror, default_delete<BigIntMirror>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ValueMirror>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_function_mirror(
        __u: Ptr<unique_ptr<FunctionMirror, default_delete<FunctionMirror>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ValueMirror>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_location_mirror(
        __u: Ptr<unique_ptr<LocationMirror, default_delete<LocationMirror>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ValueMirror>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_number_mirror(
        __u: Ptr<unique_ptr<NumberMirror, default_delete<NumberMirror>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ValueMirror>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_symbol_mirror(
        __u: Ptr<unique_ptr<SymbolMirror, default_delete<SymbolMirror>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<ValueMirror>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline]
    pub unsafe fn from_unique_ptr_search_match(
        __u: Ptr<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    ) -> Self {
        let p_ = __u.release();
        let this = Self { __ptr: if p_.is_null() { Ptr::null() } else { p_.base_search_match.p() }, _of: PhantomData };
        _ = default_delete::<SearchMatch>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator> {
    #[inline]
    pub unsafe fn destroy_usize(&self) { self.reset_usize(Ptr::null()); }

    #[inline]
    pub unsafe fn reset_usize(&self, __p: Ptr<__tree_node<usize, usize>>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            self.__deleter.call(tmp);
        }
    }
}

impl unique_ptr<Provider, default_delete<Provider>> {
    #[inline]
    pub unsafe fn assign_ptrrtcvoid_provider(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.reset_ptr_2(Ptr::null());
        self.p()
    }
}

impl unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline]
    pub unsafe fn deref_slot_set(self) -> Ptr<SlotSet> { self.__ptr }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }

    #[inline]
    pub unsafe fn reset_slot_set(&self, __p: Ptr<SlotSet>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            self.__deleter.call(tmp);
        }
    }
}

impl UniquePtrStringValueTypeString {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<TreeNodeStringConst> { self.__ptr }
}

impl unique_ptr_2<PairU8SpanDomainDispatcher, Ptr<__destruct_n>> {
    #[inline]
    pub unsafe fn reset_u8(&self, __p: Ptr<PairU8SpanDomainDispatcher>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            self.__deleter.call(tmp);
        }
    }
}

impl SandboxChars {
    #[inline]
    pub unsafe fn reset(&self, __p: Ptr<u8>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            SandboxFreeDeleter { _empty: 0 }.call(tmp.cast());
        }
    }
}

impl unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
    #[inline]
    pub unsafe fn reset(&self, __p: Ptr<KnownNodeAspects>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            KnownNodeAspectsDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFormatterState) { UniquePtrFormatterState::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<BasicTimeZone, default_delete<BasicTimeZone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BasicTimeZone, default_delete<BasicTimeZone>>) {
        unique_ptr::<BasicTimeZone, default_delete<BasicTimeZone>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RegisterConfiguration, default_delete<RegisterConfiguration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegisterConfiguration, default_delete<RegisterConfiguration>>) {
        unique_ptr::<RegisterConfiguration, default_delete<RegisterConfiguration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<heap::Heap, default_delete<heap::Heap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<heap::Heap, default_delete<heap::Heap>>) {
        unique_ptr::<heap::Heap, default_delete<heap::Heap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Visitor, default_delete<Visitor>>) {
        unique_ptr::<Visitor, default_delete<Visitor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>) {
        unique_ptr::<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>) {
        unique_ptr::<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>>) {
        unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>) {
        unique_ptr::<VerificationVisitor, default_delete<VerificationVisitor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BaseSpace, default_delete<BaseSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BaseSpace, default_delete<BaseSpace>>) {
        unique_ptr::<BaseSpace, default_delete<BaseSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>>) {
        unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>) {
        unique_ptr::<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>) {
        unique_ptr::<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        crate::src::heap::cppgc_internal::heap::Heap,
        default_delete<crate::src::heap::cppgc_internal::heap::Heap>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            crate::src::heap::cppgc_internal::heap::Heap,
            default_delete<crate::src::heap::cppgc_internal::heap::Heap>,
        >,
    ) {
        unique_ptr::<
            crate::src::heap::cppgc_internal::heap::Heap,
            default_delete<crate::src::heap::cppgc_internal::heap::Heap>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LargePageSpace, default_delete<LargePageSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LargePageSpace, default_delete<LargePageSpace>>) {
        unique_ptr::<LargePageSpace, default_delete<LargePageSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Marker, default_delete<Marker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Marker, default_delete<Marker>>) {
        unique_ptr::<Marker, default_delete<Marker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>) {
        unique_ptr::<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>) {
        unique_ptr::<MarkingStateBase, default_delete<MarkingStateBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MetricRecorder, default_delete<MetricRecorder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MetricRecorder, default_delete<MetricRecorder>>) {
        unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>>) {
        unique_ptr::<NormalPageSpace, default_delete<NormalPageSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>) {
        unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SlotSet, SlotSetDeleter>) {
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>>) {
        unique_ptr::<IncrementalSweepTask, default_delete<IncrementalSweepTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>) {
        unique_ptr::<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>>) {
        unique_ptr::<ActiveSystemPages, default_delete<ActiveSystemPages>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>) {
        unique_ptr::<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>::destroy_2(&*this)
    }
}

impl rt::Destroy for UniquePtrWorklistLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorklistLocal) { UniquePtrWorklistLocal::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for UniquePtrEphemeronHashTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEphemeronHashTable) {
        UniquePtrEphemeronHashTable::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BreakIterator, default_delete<BreakIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>) {
        unique_ptr::<BreakIterator, default_delete<BreakIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Calendar, default_delete<Calendar>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Calendar, default_delete<Calendar>>) {
        unique_ptr::<Calendar, default_delete<Calendar>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Collator, default_delete<Collator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Collator, default_delete<Collator>>) {
        unique_ptr::<Collator, default_delete<Collator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>) {
        unique_ptr::<DateIntervalFormat, default_delete<DateIntervalFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>) {
        unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ListFormatter, default_delete<ListFormatter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListFormatter, default_delete<ListFormatter>>) {
        unique_ptr::<ListFormatter, default_delete<ListFormatter>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Locale, default_delete<Locale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Locale, default_delete<Locale>>) {
        unique_ptr::<Locale, default_delete<Locale>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NumberingSystem, default_delete<NumberingSystem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NumberingSystem, default_delete<NumberingSystem>>) {
        unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PluralRules, default_delete<PluralRules>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PluralRules, default_delete<PluralRules>>) {
        unique_ptr::<PluralRules, default_delete<PluralRules>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>) {
        unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringEnumeration, default_delete<StringEnumeration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringEnumeration, default_delete<StringEnumeration>>) {
        unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TimeZone, default_delete<TimeZone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TimeZone, default_delete<TimeZone>>) {
        unique_ptr::<TimeZone, default_delete<TimeZone>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32Allocator) { UniquePtrI32Allocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32RecyclingZoneAllocator) {
        UniquePtrI32RecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<__empty_state, default_delete<__empty_state>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__empty_state, default_delete<__empty_state>>) {
        unique_ptr::<__empty_state, default_delete<__empty_state>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrMemoryChunkHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkHashNode) { UniquePtrMemoryChunkHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrMemoryChunkHashNode => __hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>, |this| this.arrow());

impl rt::Destroy for UniquePtrZone {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZone) { UniquePtrZone::destroy(&*this) }
}

rt::leads!(UniquePtrZone => __hash_node<Ptr<Zone>, Ptr<Zone>>, |this| this.arrow());

impl rt::Destroy for UniquePtrCompilationDependency {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationDependency) { UniquePtrCompilationDependency::destroy_2(&*this) }
}

rt::leads!(UniquePtrCompilationDependency => __hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>, |this| this.arrow());

impl rt::Destroy for UniquePtrOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOperation) { UniquePtrOperation::destroy_2(&*this) }
}

rt::leads!(UniquePtrOperation => __hash_node<Ptr<Operation>, Ptr<Operation>>, |this| this.arrow());

impl rt::Destroy for UniquePtrBasicBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashNode) { UniquePtrBasicBlockHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrBasicBlockHashNode => __hash_node<Ptr<BasicBlock>, Ptr<BasicBlock>>, |this| this.arrow());

impl rt::Destroy for UniquePtrDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptFrame) { UniquePtrDeoptFrame::destroy(&*this) }
}

rt::leads!(UniquePtrDeoptFrame => __hash_node<Ptr<DeoptFrame>, Ptr<DeoptFrame>>, |this| this.arrow());

impl rt::Destroy for UniquePtrVirtualObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVirtualObject) { UniquePtrVirtualObject::destroy(&*this) }
}

rt::leads!(UniquePtrVirtualObject => __hash_node<Ptr<VirtualObject>, Ptr<VirtualObject>>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32Ptr) { UniquePtrI32Ptr::destroy(&*this) }
}

rt::leads!(UniquePtrI32Ptr => __hash_node<Ptr<i32>, Ptr<i32>>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashNode) { UniquePtrI32HashNode::destroy(&*this) }
}

rt::leads!(UniquePtrI32HashNode => __hash_node<i32, i32>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>,
    ) {
        <unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>> => HashNodeIterationCount, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>>,
    ) {
        <unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>> => HashNodeLoopInfo, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeSimd128ReplaceLaneOp, __hash_node_destructor<ZoneAllocator<HashNodeSimd128ReplaceLaneOp>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeSimd128ReplaceLaneOp,
            __hash_node_destructor<ZoneAllocator<HashNodeSimd128ReplaceLaneOp>>,
        >,
    ) {
        <unique_ptr_2<HashNodeSimd128ReplaceLaneOp, __hash_node_destructor<ZoneAllocator<HashNodeSimd128ReplaceLaneOp>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeSimd128ReplaceLaneOp, __hash_node_destructor<ZoneAllocator<HashNodeSimd128ReplaceLaneOp>>> => HashNodeSimd128ReplaceLaneOp, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeOpIndexSimd128ReplaceLaneOp,
        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSimd128ReplaceLaneOp>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeOpIndexSimd128ReplaceLaneOp,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSimd128ReplaceLaneOp>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeOpIndexSimd128ReplaceLaneOp,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSimd128ReplaceLaneOp>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeOpIndexSimd128ReplaceLaneOp, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSimd128ReplaceLaneOp>>> => HashNodeOpIndexSimd128ReplaceLaneOp, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeBasicBlockBasicBlock, __hash_node_destructor<allocator<HashNodeBasicBlockBasicBlock>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeBasicBlockBasicBlock,
            __hash_node_destructor<allocator<HashNodeBasicBlockBasicBlock>>,
        >,
    ) {
        <unique_ptr_2<HashNodeBasicBlockBasicBlock, __hash_node_destructor<allocator<HashNodeBasicBlockBasicBlock>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBasicBlockBasicBlock, __hash_node_destructor<allocator<HashNodeBasicBlockBasicBlock>>> => HashNodeBasicBlockBasicBlock, |this| this.arrow());

impl rt::Destroy for UniquePtrBasicBlockHashValueTypeNodeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashValueTypeNodeBase) {
        UniquePtrBasicBlockHashValueTypeNodeBase::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrBasicBlockHashValueTypeNodeBase => __hash_node<HashValueTypeNodeBase, PairBasicBlockConstNodeBase>, |this| this.arrow());

impl rt::Destroy for UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge) {
        UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge => __hash_node<HashValueTypeGeneratorSplitEdge, PairBasicBlockConstGeneratorSplitEdge>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>>) {
        <unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>> => HashNodeBlock, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>>,
    ) {
        <unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>> => HashNodeI32DeoptFrame, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeBasicBlockNodeBase, __hash_node_destructor<allocator<HashNodeBasicBlockNodeBase>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeBasicBlockNodeBase,
            __hash_node_destructor<allocator<HashNodeBasicBlockNodeBase>>,
        >,
    ) {
        <unique_ptr_2<HashNodeBasicBlockNodeBase, __hash_node_destructor<allocator<HashNodeBasicBlockNodeBase>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBasicBlockNodeBase, __hash_node_destructor<allocator<HashNodeBasicBlockNodeBase>>> => HashNodeBasicBlockNodeBase, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeOpIndexNodeBase, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexNodeBase>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeOpIndexNodeBase,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexNodeBase>>,
        >,
    ) {
        <unique_ptr_2<HashNodeOpIndexNodeBase, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexNodeBase>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeOpIndexNodeBase, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexNodeBase>>> => HashNodeOpIndexNodeBase, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>,
    ) {
        <unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>> => HashNodeI32VirtualObject, |this| this.arrow());

impl rt::Destroy for UniquePtrWasmCodeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodeHashValueType) { UniquePtrWasmCodeHashValueType::destroy_3(&*this) }
}

rt::leads!(UniquePtrWasmCodeHashValueType => __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>) {
        <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> => HashNodeU8, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>) {
        <unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>> => HashNodeVoidPtr, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>,
    ) {
        <unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>> => HashNodeBackingStore, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>> => HashNodeUsizeVoid, |this| this.arrow());

impl rt::Destroy for UniquePtrPageMemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageMemoryRegion) { UniquePtrPageMemoryRegion::destroy_3(&*this) }
}

rt::leads!(UniquePtrPageMemoryRegion => __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >,
    ) {
        <unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> => HashNodeI32I32HashValueType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>) {
        <unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> => HashNodeI32Map, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>>) {
        <unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>> => HashNodeBuiltin, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeWasmWrapperHandleSharedPtr,
        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeWasmWrapperHandleSharedPtr,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeWasmWrapperHandleSharedPtr,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>,
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeWasmWrapperHandleSharedPtr, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>> => HashNodeWasmWrapperHandleSharedPtr, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>>,
    ) {
        <unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>> => HashNodeInjectedScript, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>,
    ) {
        <unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>> => HashNodeInspectedContext, |this| this.arrow());

impl rt::Destroy for UniquePtrI32HashValueTypeI32UnorderedMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeI32UnorderedMap) {
        UniquePtrI32HashValueTypeI32UnorderedMap::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrI32HashValueTypeI32UnorderedMap => __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32HashValueTypeV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeV8ConsoleMessageStorage) {
        UniquePtrI32HashValueTypeV8ConsoleMessageStorage::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrI32HashValueTypeV8ConsoleMessageStorage => __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32HashValueTypeI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeI32Vector) {
        UniquePtrI32HashValueTypeI32Vector::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrI32HashValueTypeI32Vector => __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeProfileStackTrace, __hash_node_destructor<allocator<HashNodeProfileStackTrace>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeProfileStackTrace,
            __hash_node_destructor<allocator<HashNodeProfileStackTrace>>,
        >,
    ) {
        <unique_ptr_2<HashNodeProfileStackTrace, __hash_node_destructor<allocator<HashNodeProfileStackTrace>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeProfileStackTrace, __hash_node_destructor<allocator<HashNodeProfileStackTrace>>> => HashNodeProfileStackTrace, |this| this.arrow());

impl rt::Destroy for UniquePtrI32HashValueTypeSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeSampler) {
        UniquePtrI32HashValueTypeSampler::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrI32HashValueTypeSampler => __hash_node<HashValueTypeSampler, PairI32ConstSampler>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeAsyncStackTraceI32,
            __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>,
        >,
    ) {
        <unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>> => HashNodeAsyncStackTraceI32, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeV8DebuggerBarrier,
            __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
        >,
    ) {
        <unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>> => HashNodeV8DebuggerBarrier, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>) {
        <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>> => HashNodeUsizeI32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>>) {
        <unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>> => HashNodeValue, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeOpIndexDoublyThreadedList,
        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeOpIndexDoublyThreadedList,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeOpIndexDoublyThreadedList,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeOpIndexDoublyThreadedList, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>> => HashNodeOpIndexDoublyThreadedList, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>,
    ) {
        <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> => HashNodeI32SmallVector, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>,
    ) {
        <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> => HashNodeScriptData, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>>,
    ) {
        <unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>> => HashNodeObjectI32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>>,
    ) {
        <unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>> => HashNodeScopeInfoHandle, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>>,
    ) {
        <unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>> => HashNodeScopeInfoTagged, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>,
    ) {
        <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> => HashNodeConstant, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeScheduleGraphNode, __hash_node_destructor<ZoneAllocator<HashNodeScheduleGraphNode>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeScheduleGraphNode,
            __hash_node_destructor<ZoneAllocator<HashNodeScheduleGraphNode>>,
        >,
    ) {
        <unique_ptr_2<HashNodeScheduleGraphNode, __hash_node_destructor<ZoneAllocator<HashNodeScheduleGraphNode>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeScheduleGraphNode, __hash_node_destructor<ZoneAllocator<HashNodeScheduleGraphNode>>> => HashNodeScheduleGraphNode, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeNodeI32HashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32HashValueType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeNodeI32HashValueType,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeI32HashValueType>>,
        >,
    ) {
        <unique_ptr_2<HashNodeNodeI32HashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32HashValueType>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeI32HashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32HashValueType>>> => HashNodeNodeI32HashValueType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>>,
    ) {
        <unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>> => HashNodeValueNode, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>>,
    ) {
        <unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>> => HashNodeVariable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>>) {
        <unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> => HashNodeString16, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>,
    ) {
        <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> => HashNodeV8DebuggerId, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeNodeIsizeHashValueType,
        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeNodeIsizeHashValueType,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeNodeIsizeHashValueType,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeIsizeHashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>> => HashNodeNodeIsizeHashValueType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>,
    ) {
        <unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>> => HashNodeNodeI32Pair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>,
    ) {
        <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>> => HashNodeI32I32Pair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>,
    ) {
        <unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>> => HashNodeNodeIsizePair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>,
    ) {
        <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> => HashNodeI32String, |this| this.arrow());

impl rt::Destroy for UniquePtrStringHashValueTypeFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeFlag) {
        UniquePtrStringHashValueTypeFlag::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrStringHashValueTypeFlag => __hash_node<HashValueTypeFlag, PairStringBasicStringFlag>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>>,
    ) {
        <unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> => HashNodeInstanceType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>,
    ) {
        <unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> => HashNodeNodeValueNode, |this| this.arrow());

impl rt::Destroy for UniquePtrU32HashValueTypeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeU32) { UniquePtrU32HashValueTypeU32::destroy_3(&*this) }
}

rt::leads!(UniquePtrU32HashValueTypeU32 => __hash_node<HashValueTypeU32, PairU32ConstU32>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>) {
        <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>> => HashNodeU32U32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>) {
        <unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>> => HashNodeUsizePtr, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>>,
    ) {
        <unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>> => HashNodeBranchHint, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeFixedUInt16Array,
            __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
        >,
    ) {
        <unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>> => HashNodeFixedUInt16Array, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>,
    ) {
        <unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>> => HashNodeCharacterRange, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >,
    ) {
        <unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>> => HashNodeVariableTrackerState, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>>,
    ) {
        <unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>> => HashNodeVirtualObject, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>>,
    ) {
        <unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> => HashNodeBranchHintMap, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeFunctionTypeFeedback,
            __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>,
        >,
    ) {
        <unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>> => HashNodeFunctionTypeFeedback, |this| this.arrow());

impl rt::Destroy for UniquePtrUsizeHashValueTypeI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeI8) { UniquePtrUsizeHashValueTypeI8::destroy_3(&*this) }
}

rt::leads!(UniquePtrUsizeHashValueTypeI8 => __hash_node<HashValueTypeI8, PairUsizeConstI8>, |this| this.arrow());

impl rt::Destroy for UniquePtrUsizeHashValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeUsize) {
        UniquePtrUsizeHashValueTypeUsize::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrUsizeHashValueTypeUsize => __hash_node<HashValueTypeUsizeUsize, PairUsizeConstUsize>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeAsyncStackTraceUsize, __hash_node_destructor<allocator<HashNodeAsyncStackTraceUsize>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeAsyncStackTraceUsize,
            __hash_node_destructor<allocator<HashNodeAsyncStackTraceUsize>>,
        >,
    ) {
        <unique_ptr_2<HashNodeAsyncStackTraceUsize, __hash_node_destructor<allocator<HashNodeAsyncStackTraceUsize>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeAsyncStackTraceUsize, __hash_node_destructor<allocator<HashNodeAsyncStackTraceUsize>>> => HashNodeAsyncStackTraceUsize, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>) {
        <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>> => HashNodeU32Usize, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>) {
        <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> => HashNodeContext, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>>,
    ) {
        <unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>> => HashNodeCancelable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>,
    ) {
        <unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>> => HashNodeVoidUsize, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >,
    ) {
        <unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> => HashNodeU32JSDispatchHandle, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodePerIsolateThreadData,
            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
        >,
    ) {
        <unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>> => HashNodePerIsolateThreadData, |this| this.arrow());

impl rt::Destroy for UniquePtrBasePageHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasePageHashValueType) { UniquePtrBasePageHashValueType::destroy_3(&*this) }
}

rt::leads!(UniquePtrBasePageHashValueType => __hash_node<HashValueTypeHeapObject, PairBasePageConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>>,
    ) {
        <unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>> => HashNodeI32UnorderedMap, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeCallProbabilities, __hash_node_destructor<allocator<HashNodeCallProbabilities>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeCallProbabilities,
            __hash_node_destructor<allocator<HashNodeCallProbabilities>>,
        >,
    ) {
        <unique_ptr_2<HashNodeCallProbabilities, __hash_node_destructor<allocator<HashNodeCallProbabilities>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCallProbabilities, __hash_node_destructor<allocator<HashNodeCallProbabilities>>> => HashNodeCallProbabilities, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>>,
    ) {
        <unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>> => HashNodeU32Builtin, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>,
    ) {
        <unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>> => HashNodeCallProbability, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>>) {
        <unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>> => HashNodeCluster, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>,
    ) {
        <unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>> => HashNodeProfileNode, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>> => HashNodeUsizeHeapObject, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeUnorderedStringSet,
            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
        >,
    ) {
        <unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>> => HashNodeUnorderedStringSet, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>,
    ) {
        <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> => HashNodeObjectString, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeStringUnorderedMap,
            __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
        >,
    ) {
        <unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>> => HashNodeStringUnorderedMap, |this| this.arrow());

impl rt::Destroy for UniquePtrIsolateHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateHashValueType) { UniquePtrIsolateHashValueType::destroy_3(&*this) }
}

rt::leads!(UniquePtrIsolateHashValueType => __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>,
    ) {
        <unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>> => HashNodeCpuProfiler, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeWasmGCForegroundTask, __hash_node_destructor<allocator<HashNodeWasmGCForegroundTask>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeWasmGCForegroundTask,
            __hash_node_destructor<allocator<HashNodeWasmGCForegroundTask>>,
        >,
    ) {
        <unique_ptr_2<HashNodeWasmGCForegroundTask, __hash_node_destructor<allocator<HashNodeWasmGCForegroundTask>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeWasmGCForegroundTask, __hash_node_destructor<allocator<HashNodeWasmGCForegroundTask>>> => HashNodeWasmGCForegroundTask, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodePerIsolateDebugData,
            __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>,
        >,
    ) {
        <unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>> => HashNodePerIsolateDebugData, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>,
    ) {
        <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>> => HashNodeUsizePair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>) {
        <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>> => HashNodeIsize, |this| this.arrow());

impl rt::Destroy for UniquePtrMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutablePage) { UniquePtrMutablePage::destroy_3(&*this) }
}

rt::leads!(UniquePtrMutablePage => __hash_node<HashValueTypeTypedSlots, PairMutablePage>, |this| this.arrow());

impl rt::Destroy for UniquePtrSamplingHeapProfilerSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfilerSample) {
        UniquePtrSamplingHeapProfilerSample::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrSamplingHeapProfilerSample => __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>>) {
        <unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>> => HashNodeI32Scope, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >,
    ) {
        <unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> => HashNodeModuleTypeIndex, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>,
    ) {
        <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> => HashNodeI32FlatHashSet, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeStr, __hash_node_destructor<allocator<HashNodeStr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeStr, __hash_node_destructor<allocator<HashNodeStr>>>) {
        <unique_ptr_2<HashNodeStr, __hash_node_destructor<allocator<HashNodeStr>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeStr, __hash_node_destructor<allocator<HashNodeStr>>> => HashNodeStr, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>>,
    ) {
        <unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>> => HashNodeHeapObject, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>) {
        <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>> => HashNodeMap, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeNativeContextTagInfo,
            __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>,
        >,
    ) {
        <unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>> => HashNodeNativeContextTagInfo, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeJSObjectFieldStats,
            __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
        >,
    ) {
        <unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>> => HashNodeJSObjectFieldStats, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeProcessedFeedback,
            __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
        >,
    ) {
        <unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>> => HashNodeProcessedFeedback, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>>,
    ) {
        <unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>> => HashNodeBoolNode, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>>,
    ) {
        <unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>> => HashNodeI32Node, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>,
    ) {
        <unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>> => HashNodeNodeVector, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodePropertyAccessInfo,
            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
        >,
    ) {
        <unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>> => HashNodePropertyAccessInfo, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeGapJumpRecordRecord,
            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
        >,
    ) {
        <unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>> => HashNodeGapJumpRecordRecord, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodePackNodeZoneVector, __hash_node_destructor<ZoneAllocator<HashNodePackNodeZoneVector>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodePackNodeZoneVector,
            __hash_node_destructor<ZoneAllocator<HashNodePackNodeZoneVector>>,
        >,
    ) {
        <unique_ptr_2<HashNodePackNodeZoneVector, __hash_node_destructor<ZoneAllocator<HashNodePackNodeZoneVector>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodePackNodeZoneVector, __hash_node_destructor<ZoneAllocator<HashNodePackNodeZoneVector>>> => HashNodePackNodeZoneVector, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeShufflePackNode, __hash_node_destructor<ZoneAllocator<HashNodeShufflePackNode>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeShufflePackNode,
            __hash_node_destructor<ZoneAllocator<HashNodeShufflePackNode>>,
        >,
    ) {
        <unique_ptr_2<HashNodeShufflePackNode, __hash_node_destructor<ZoneAllocator<HashNodeShufflePackNode>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeShufflePackNode, __hash_node_destructor<ZoneAllocator<HashNodeShufflePackNode>>> => HashNodeShufflePackNode, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>>,
    ) {
        <unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>> => HashNodePackNode, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>,
    ) {
        <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> => HashNodeBaseData, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>>,
    ) {
        <unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>> => HashNodeValueType, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeOpIndexSnapshotTableKey,
        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeOpIndexSnapshotTableKey,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeOpIndexSnapshotTableKey,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeOpIndexSnapshotTableKey, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>> => HashNodeOpIndexSnapshotTableKey, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeInlinedAllocation,
            __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
        >,
    ) {
        <unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>> => HashNodeInlinedAllocation, |this| this.arrow());

impl rt::Destroy for UniquePtrBytecode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytecode) { UniquePtrBytecode::destroy_3(&*this) }
}

rt::leads!(UniquePtrBytecode => __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>, |this| this.arrow());

impl rt::Destroy for UniquePtrAsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncCompileJob) { UniquePtrAsyncCompileJob::destroy_3(&*this) }
}

rt::leads!(UniquePtrAsyncCompileJob => __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>> => HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeNativeModuleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeNativeModuleInfo) {
        UniquePtrNativeModuleHashValueTypeNativeModuleInfo::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrNativeModuleHashValueTypeNativeModuleInfo => __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeWeakScriptHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeWeakScriptHandle) {
        UniquePtrNativeModuleHashValueTypeWeakScriptHandle::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrNativeModuleHashValueTypeWeakScriptHandle => __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeWasmCode) {
        UniquePtrNativeModuleHashValueTypeWasmCode::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrNativeModuleHashValueTypeWasmCode => __hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeCodeToLogPerModule,
            __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>,
        >,
    ) {
        <unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>> => HashNodeCodeToLogPerModule, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>> => HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>,
    ) {
        <unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>> => HashNodeV8DebuggerScript, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>>) {
        <unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>> => HashNodeScript, |this| this.arrow());

impl rt::Destroy for UniquePtrString16HashValueTypeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeValue) {
        UniquePtrString16HashValueTypeValue::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrString16HashValueTypeValue => __hash_node<HashValueTypeValue, PairString16ConstValue>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>>,
    ) {
        <unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> => HashNodeI32UnorderedSet, |this| this.arrow());

impl rt::Destroy for UniquePtrString16HashValueTypeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeI32) {
        UniquePtrString16HashValueTypeI32::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrString16HashValueTypeI32 => __hash_node<HashValueTypeI32VectorString16, PairString16ConstI32>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>>) {
        <unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>> => HashNodeI32Pair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>,
    ) {
        <unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>> => HashNodePropertyPreview, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>,
    ) {
        <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>> => HashNodeStackFrame, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeI32V8DebuggerAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8DebuggerAgentImpl>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeI32V8DebuggerAgentImpl,
            __hash_node_destructor<allocator<HashNodeI32V8DebuggerAgentImpl>>,
        >,
    ) {
        <unique_ptr_2<HashNodeI32V8DebuggerAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8DebuggerAgentImpl>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32V8DebuggerAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8DebuggerAgentImpl>>> => HashNodeI32V8DebuggerAgentImpl, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeI32V8RuntimeAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8RuntimeAgentImpl>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeI32V8RuntimeAgentImpl,
            __hash_node_destructor<allocator<HashNodeI32V8RuntimeAgentImpl>>,
        >,
    ) {
        <unique_ptr_2<HashNodeI32V8RuntimeAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8RuntimeAgentImpl>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32V8RuntimeAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8RuntimeAgentImpl>>> => HashNodeI32V8RuntimeAgentImpl, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeAsyncStackTraceVoid, __hash_node_destructor<allocator<HashNodeAsyncStackTraceVoid>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeAsyncStackTraceVoid,
            __hash_node_destructor<allocator<HashNodeAsyncStackTraceVoid>>,
        >,
    ) {
        <unique_ptr_2<HashNodeAsyncStackTraceVoid, __hash_node_destructor<allocator<HashNodeAsyncStackTraceVoid>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeAsyncStackTraceVoid, __hash_node_destructor<allocator<HashNodeAsyncStackTraceVoid>>> => HashNodeAsyncStackTraceVoid, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeSerializerReference, __hash_node_destructor<allocator<HashNodeSerializerReference>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeSerializerReference,
            __hash_node_destructor<allocator<HashNodeSerializerReference>>,
        >,
    ) {
        <unique_ptr_2<HashNodeSerializerReference, __hash_node_destructor<allocator<HashNodeSerializerReference>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeSerializerReference, __hash_node_destructor<allocator<HashNodeSerializerReference>>> => HashNodeSerializerReference, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>,
    ) {
        <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> => HashNodeAbstractCode, |this| this.arrow());

impl rt::Destroy for UniquePtrWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmWrapperHandle) { UniquePtrWasmWrapperHandle::destroy_3(&*this) }
}

rt::leads!(UniquePtrWasmWrapperHandle => __hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>, |this| this.arrow());

impl rt::Destroy for UniquePtrEvaluateCallbackSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackSharedPtr) {
        UniquePtrEvaluateCallbackSharedPtr::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrEvaluateCallbackSharedPtr => __hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>, |this| this.arrow());

impl rt::Destroy for UniquePtrU32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashNode) { UniquePtrU32HashNode::destroy(&*this) }
}

rt::leads!(UniquePtrU32HashNode => __hash_node<u32, u32>, |this| this.arrow());

impl rt::Destroy for UniquePtrTraceStateObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTraceStateObserver) { UniquePtrTraceStateObserver::destroy(&*this) }
}

rt::leads!(UniquePtrTraceStateObserver => __hash_node<Ptr<TraceStateObserver>, Ptr<TraceStateObserver>>, |this| this.arrow());

impl rt::Destroy for UniquePtrAllocationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationObserver) { UniquePtrAllocationObserver::destroy(&*this) }
}

rt::leads!(UniquePtrAllocationObserver => __hash_node<Ptr<AllocationObserver>, Ptr<AllocationObserver>>, |this| this.arrow());

impl rt::Destroy for UniquePtrCodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeEntry) { UniquePtrCodeEntry::destroy(&*this) }
}

rt::leads!(UniquePtrCodeEntry => __hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>, |this| this.arrow());

impl rt::Destroy for UniquePtrHeapObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHandle) { UniquePtrHeapObjectHandle::destroy(&*this) }
}

rt::leads!(UniquePtrHeapObjectHandle => __hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>, |this| this.arrow());

impl rt::Destroy for UniquePtrModuleZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrModuleZoneAllocator) { UniquePtrModuleZoneAllocator::destroy_2(&*this) }
}

rt::leads!(UniquePtrModuleZoneAllocator => __hash_node<Handle_2<Module>, Handle_2<Module>>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHandle) { UniquePtrStringHandle::destroy_2(&*this) }
}

rt::leads!(UniquePtrStringHandle => __hash_node<Handle_2<String>, Handle_2<String>>, |this| this.arrow());

impl rt::Destroy for UniquePtrIsolateHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateHashNode) { UniquePtrIsolateHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrIsolateHashNode => __hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>, |this| this.arrow());

impl rt::Destroy for UniquePtrHeapObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTagged) { UniquePtrHeapObjectTagged::destroy(&*this) }
}

rt::leads!(UniquePtrHeapObjectTagged => __hash_node<TaggedHeapObject, TaggedHeapObject>, |this| this.arrow());

impl rt::Destroy for UniquePtrObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectTagged) { UniquePtrObjectTagged::destroy(&*this) }
}

rt::leads!(UniquePtrObjectTagged => __hash_node<TaggedObject, TaggedObject>, |this| this.arrow());

impl rt::Destroy for UniquePtrSourceTextModuleTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleTagged) { UniquePtrSourceTextModuleTagged::destroy_2(&*this) }
}

rt::leads!(UniquePtrSourceTextModuleTagged => __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>, |this| this.arrow());

impl rt::Destroy for UniquePtrNodeHashNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeHashNodeAllocator) { UniquePtrNodeHashNodeAllocator::destroy(&*this) }
}

rt::leads!(UniquePtrNodeHashNodeAllocator => __hash_node<Ptr<Node>, Ptr<Node>>, |this| this.arrow());

impl rt::Destroy for UniquePtrNodeHashNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeHashNodeZoneAllocator) {
        UniquePtrNodeHashNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrNodeHashNodeZoneAllocator => __hash_node<Ptr<Node>, Ptr<Node>>, |this| this.arrow());

impl rt::Destroy for UniquePtrOpIndexHashNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashNodeZoneAllocator) {
        UniquePtrOpIndexHashNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrOpIndexHashNodeZoneAllocator => __hash_node<OpIndex, OpIndex>, |this| this.arrow());

impl rt::Destroy for UniquePtrInlinedAllocationHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationHashNode) {
        UniquePtrInlinedAllocationHashNode::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrInlinedAllocationHashNode => __hash_node<Ptr<InlinedAllocation>, Ptr<InlinedAllocation>>, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashNode) { UniquePtrNativeModuleHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrNativeModuleHashNode => __hash_node<Ptr<NativeModule>, Ptr<NativeModule>>, |this| this.arrow());

impl rt::Destroy for UniquePtrCanonicalGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalGroup) { UniquePtrCanonicalGroup::destroy(&*this) }
}

rt::leads!(UniquePtrCanonicalGroup => __hash_node<CanonicalGroup, CanonicalGroup>, |this| this.arrow());

impl rt::Destroy for UniquePtrCanonicalSingletonGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalSingletonGroup) { UniquePtrCanonicalSingletonGroup::destroy(&*this) }
}

rt::leads!(UniquePtrCanonicalSingletonGroup => __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>, |this| this.arrow());

impl rt::Destroy for UniquePtrWasmCodeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodeHashNode) { UniquePtrWasmCodeHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrWasmCodeHashNode => __hash_node<Ptr<WasmCode>, Ptr<WasmCode>>, |this| this.arrow());

impl rt::Destroy for UniquePtrWeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakPtr) { UniquePtrWeakPtr::destroy(&*this) }
}

rt::leads!(UniquePtrWeakPtr => __hash_node<Ptr<WeakPtr>, Ptr<WeakPtr>>, |this| this.arrow());

impl rt::Destroy for UniquePtrString16HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashNode) { UniquePtrString16HashNode::destroy_3(&*this) }
}

rt::leads!(UniquePtrString16HashNode => __hash_node<String16, String16>, |this| this.arrow());

impl rt::Destroy for UniquePtrVoidHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidHashNode) { UniquePtrVoidHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrVoidHashNode => __hash_node<Ptr<rt::c_void>, Ptr<rt::c_void>>, |this| this.arrow());

impl rt::Destroy for unique_ptr<__loop, default_delete<__loop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__loop, default_delete<__loop>>) {
        unique_ptr::<__loop, default_delete<__loop>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<__node, default_delete<__node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__node, default_delete<__node>>) {
        unique_ptr::<__node, default_delete<__node>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrI8State {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8State) { UniquePtrI8State::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>) {
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>) {
        <unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>>::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16Allocator) { UniquePtrU16Allocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrU16Allocator => __tree_node_2<u16>, |this| this.arrow());

impl rt::Destroy for UniquePtrMemoryChunkTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkTreeNode) { UniquePtrMemoryChunkTreeNode::destroy_3(&*this) }
}

rt::leads!(UniquePtrMemoryChunkTreeNode => __tree_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>, |this| this.arrow());

impl rt::Destroy for UniquePtrAstModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstModuleRequest) { UniquePtrAstModuleRequest::destroy_2(&*this) }
}

rt::leads!(UniquePtrAstModuleRequest => __tree_node<Ptr<AstModuleRequest>, Ptr<AstModuleRequest>>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<__tree_node<Ptr<Block>, Ptr<Block>>, TreeDeleterBlockCmp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node<Ptr<Block>, Ptr<Block>>, TreeDeleterBlockCmp>) {
        <unique_ptr_2<__tree_node<Ptr<Block>, Ptr<Block>>, TreeDeleterBlockCmp>>::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrBlockTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockTreeNode) { UniquePtrBlockTreeNode::destroy_2(&*this) }
}

rt::leads!(UniquePtrBlockTreeNode => __tree_node<Ptr<Block>, Ptr<Block>>, |this| this.arrow());

impl rt::Destroy for UniquePtrHeapObjectHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHeader) { UniquePtrHeapObjectHeader::destroy_3(&*this) }
}

rt::leads!(UniquePtrHeapObjectHeader => __tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>, |this| this.arrow());

impl rt::Destroy for UniquePtrWeakCallbackItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakCallbackItem) { UniquePtrWeakCallbackItem::destroy_3(&*this) }
}

rt::leads!(UniquePtrWeakCallbackItem => __tree_node<WeakCallbackItem, WeakCallbackItem>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32TreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeAllocator) { UniquePtrI32TreeNodeAllocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrI32TreeNodeAllocator => __tree_node_2<i32>, |this| this.arrow());

impl rt::Destroy for UniquePtrI32TreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeZoneAllocator) {
        UniquePtrI32TreeNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrI32TreeNodeZoneAllocator => __tree_node_2<i32>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>) {
        <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>,
    ) {
        <unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> => TreeNodeStringConst, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>,
    ) {
        <unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>> => TreeNodeMeasureUnit, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>,
    ) {
        <unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>> => TreeNodePageMemoryRegion, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeSourceTextModuleDescriptorEntry,
        __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourceTextModuleDescriptorEntry,
            __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeSourceTextModuleDescriptorEntry,
            __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSourceTextModuleDescriptorEntry, __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>>> => TreeNodeSourceTextModuleDescriptorEntry, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>>,
    ) {
        <unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>> => TreeNodeAstRawString, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>>) {
        <unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>> => TreeNodeU8Ptr, |this| this.arrow());

impl rt::Destroy for UniquePtrF64ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrF64ValueType) { UniquePtrF64ValueType::destroy(&*this) }
}

rt::leads!(UniquePtrF64ValueType => __tree_node<ValueTypeTask, PairF64Const>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>>) {
        <unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>> => TreeNodeU32F64, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>>,
    ) {
        <unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>> => TreeNodeOsrScopeState, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>>,
    ) {
        <unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>> => TreeNodeStackSegment, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>,
    ) {
        <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> => TreeNodeI32I32ValueType, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>> => TreeNodeI32I32ValueType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>>,
    ) {
        <unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>> => TreeNodeI32UnorderedSet, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>>,
    ) {
        <unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>> => TreeNodeCaseClause, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>>) {
        <unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>> => TreeNodeScript, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>>) {
        <unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>> => TreeNodeJumpInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>>,
    ) {
        <unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>> => TreeNodeI32ZoneMap, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>>,
    ) {
        <unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>> => TreeNodeBasicBlock, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeBytecodeGraphBuilderEnvironment,
        __tree_node_destructor<ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBytecodeGraphBuilderEnvironment,
            __tree_node_destructor<ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeBytecodeGraphBuilderEnvironment,
            __tree_node_destructor<ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBytecodeGraphBuilderEnvironment, __tree_node_destructor<ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>>> => TreeNodeBytecodeGraphBuilderEnvironment, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeInductionVariable, __tree_node_destructor<ZoneAllocator<TreeNodeInductionVariable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeInductionVariable,
            __tree_node_destructor<ZoneAllocator<TreeNodeInductionVariable>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeInductionVariable, __tree_node_destructor<ZoneAllocator<TreeNodeInductionVariable>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeInductionVariable, __tree_node_destructor<ZoneAllocator<TreeNodeInductionVariable>>> => TreeNodeInductionVariable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>) {
        <unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeNodePersistentMapI32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeNodePersistentMapI32,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeNodePersistentMapI32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodePersistentMapI32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>> => TreeNodeNodePersistentMapI32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>>,
    ) {
        <unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>> => TreeNodePhiMapValue, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeContextScopeInfo, __tree_node_destructor<ZoneAllocator<TreeNodeContextScopeInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeContextScopeInfo,
            __tree_node_destructor<ZoneAllocator<TreeNodeContextScopeInfo>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeContextScopeInfo, __tree_node_destructor<ZoneAllocator<TreeNodeContextScopeInfo>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeContextScopeInfo, __tree_node_destructor<ZoneAllocator<TreeNodeContextScopeInfo>>> => TreeNodeContextScopeInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>>,
    ) {
        <unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>> => TreeNodeInt32Constant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>> => TreeNodeSmiConstant, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeTaggedIndexConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTaggedIndexConstant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeTaggedIndexConstant,
            __tree_node_destructor<ZoneAllocator<TreeNodeTaggedIndexConstant>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeTaggedIndexConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTaggedIndexConstant>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeTaggedIndexConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTaggedIndexConstant>>> => TreeNodeTaggedIndexConstant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>>,
    ) {
        <unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>> => TreeNodePerContextData, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeV8InspectorSessionImpl, __tree_node_destructor<allocator<TreeNodeV8InspectorSessionImpl>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeV8InspectorSessionImpl,
            __tree_node_destructor<allocator<TreeNodeV8InspectorSessionImpl>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeV8InspectorSessionImpl, __tree_node_destructor<allocator<TreeNodeV8InspectorSessionImpl>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeV8InspectorSessionImpl, __tree_node_destructor<allocator<TreeNodeV8InspectorSessionImpl>>> => TreeNodeV8InspectorSessionImpl, |this| this.arrow());

impl rt::Destroy for UniquePtrIsizeValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeValueType) { UniquePtrIsizeValueType::destroy(&*this) }
}

rt::leads!(UniquePtrIsizeValueType => __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>> => TreeNodeIntPtrConstant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeLabelArray, __tree_node_destructor<ZoneAllocator<TreeNodeLabelArray>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeLabelArray, __tree_node_destructor<ZoneAllocator<TreeNodeLabelArray>>>,
    ) {
        <unique_ptr_2<TreeNodeLabelArray, __tree_node_destructor<ZoneAllocator<TreeNodeLabelArray>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeLabelArray, __tree_node_destructor<ZoneAllocator<TreeNodeLabelArray>>> => TreeNodeLabelArray, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>>) {
        <unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>> => TreeNodeF64, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>>,
    ) {
        <unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>> => TreeNodeI32I32Pair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>>) {
        <unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>> => TreeNodeI32Isize, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>>,
    ) {
        <unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>> => TreeNodeU32UsizePair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeLabelPair, __tree_node_destructor<ZoneAllocator<TreeNodeLabelPair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeLabelPair, __tree_node_destructor<ZoneAllocator<TreeNodeLabelPair>>>,
    ) {
        <unique_ptr_2<TreeNodeLabelPair, __tree_node_destructor<ZoneAllocator<TreeNodeLabelPair>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeLabelPair, __tree_node_destructor<ZoneAllocator<TreeNodeLabelPair>>> => TreeNodeLabelPair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>) {
        <unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeBranchCondition, __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBranchCondition,
            __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeBranchCondition, __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBranchCondition, __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>> => TreeNodeBranchCondition, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>) {
        <unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>> => TreeNodeNodeWithType, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeInstructionOperand, __tree_node_destructor<ZoneAllocator<TreeNodeInstructionOperand>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeInstructionOperand,
            __tree_node_destructor<ZoneAllocator<TreeNodeInstructionOperand>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeInstructionOperand, __tree_node_destructor<ZoneAllocator<TreeNodeInstructionOperand>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeInstructionOperand, __tree_node_destructor<ZoneAllocator<TreeNodeInstructionOperand>>> => TreeNodeInstructionOperand, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>> => TreeNodeUsizePairString, |this| this.arrow());

rt::leads!(UniquePtrStringValueTypeString => TreeNodeStringConst, |this| this.arrow());

impl rt::Destroy for UniquePtrStringValueTypeCalendar {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeCalendar) { UniquePtrStringValueTypeCalendar::destroy(&*this) }
}

rt::leads!(UniquePtrStringValueTypeCalendar => __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringValueTypeDateTimePatternGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeDateTimePatternGenerator) {
        UniquePtrStringValueTypeDateTimePatternGenerator::destroy(&*this)
    }
}

rt::leads!(UniquePtrStringValueTypeDateTimePatternGenerator => __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringValueTypeSimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeSimpleDateFormat) {
        UniquePtrStringValueTypeSimpleDateFormat::destroy(&*this)
    }
}

rt::leads!(UniquePtrStringValueTypeSimpleDateFormat => __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>, |this| this.arrow());

rt::leads!(unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>> => TreeNodeUsizeString, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>,
    ) {
        <unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>> => TreeNodeOrderedStats, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>,
    ) {
        <unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>> => TreeNodePhaseStats, |this| this.arrow());

impl rt::Destroy for UniquePtrSlotKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSlotKind) { UniquePtrSlotKind::destroy_2(&*this) }
}

rt::leads!(UniquePtrSlotKind => __tree_node<ValueTypeI32, PairSlotKindConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>>) {
        <unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>> => TreeNodeU8, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>>,
    ) {
        <unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>> => TreeNodeBoolU32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>) {
        <unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>> => TreeNodeI32U32, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeStringBasicStringU32, __tree_node_destructor<allocator<TreeNodeStringBasicStringU32>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringBasicStringU32,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringU32>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeStringBasicStringU32, __tree_node_destructor<allocator<TreeNodeStringBasicStringU32>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeStringBasicStringU32, __tree_node_destructor<allocator<TreeNodeStringBasicStringU32>>> => TreeNodeStringBasicStringU32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>>,
    ) {
        <unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>> => TreeNodeU32PairU8, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeU32PairCallTargetVector,
        __tree_node_destructor<allocator<TreeNodeU32PairCallTargetVector>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeU32PairCallTargetVector,
            __tree_node_destructor<allocator<TreeNodeU32PairCallTargetVector>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeU32PairCallTargetVector,
            __tree_node_destructor<allocator<TreeNodeU32PairCallTargetVector>>,
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32PairCallTargetVector, __tree_node_destructor<allocator<TreeNodeU32PairCallTargetVector>>> => TreeNodeU32PairCallTargetVector, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>>,
    ) {
        <unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>> => TreeNodeI8UniqueArray, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>) {
        <unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> => TreeNodeU32U32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>>,
    ) {
        <unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>> => TreeNodeInliningTree, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeNodeObservation, __tree_node_destructor<ZoneAllocator<TreeNodeNodeObservation>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeNodeObservation,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodeObservation>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeNodeObservation, __tree_node_destructor<ZoneAllocator<TreeNodeNodeObservation>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeObservation, __tree_node_destructor<ZoneAllocator<TreeNodeNodeObservation>>> => TreeNodeNodeObservation, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>) {
        <unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeNodePersistentMapU32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeNodePersistentMapU32,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeNodePersistentMapU32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodePersistentMapU32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>> => TreeNodeNodePersistentMapU32, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>,
    ) {
        <unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>> => TreeNodeUint32Constant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>>,
    ) {
        <unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>> => TreeNodeMovableLabel, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>>) {
        <unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>> => TreeNodeNameMap, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeCompilationPriority,
            __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>> => TreeNodeCompilationPriority, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>>,
    ) {
        <unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>> => TreeNodeWireBytesRef, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>>) {
        <unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>> => TreeNodeI32Usize, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>> => TreeNodeUsizePairUsize, |this| this.arrow());

impl rt::Destroy for UniquePtrUsizeValueTypeAllocationNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeAllocationNode) {
        UniquePtrUsizeValueTypeAllocationNode::destroy(&*this)
    }
}

rt::leads!(UniquePtrUsizeValueTypeAllocationNode => __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>, |this| this.arrow());

impl rt::Destroy for UniquePtrUsizeValueTypeWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeWasmCode) { UniquePtrUsizeValueTypeWasmCode::destroy(&*this) }
}

rt::leads!(UniquePtrUsizeValueTypeWasmCode => __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeU32UsizeValueType, __tree_node_destructor<allocator<TreeNodeU32UsizeValueType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeU32UsizeValueType,
            __tree_node_destructor<allocator<TreeNodeU32UsizeValueType>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeU32UsizeValueType, __tree_node_destructor<allocator<TreeNodeU32UsizeValueType>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32UsizeValueType, __tree_node_destructor<allocator<TreeNodeU32UsizeValueType>>> => TreeNodeU32UsizeValueType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>> => TreeNodeUsizeUsize, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>>,
    ) {
        <unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>> => TreeNodeRangeStack, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>> => TreeNodeCodeEntryMapInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>,
    ) {
        <unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> => TreeNodeJitAllocation, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>) {
        <unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>> => TreeNodeJitPage, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>>,
    ) {
        <unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>> => TreeNodeWasmCodePointer, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeFloat64Constant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeFloat64Constant,
            __tree_node_destructor<ZoneAllocator<TreeNodeFloat64Constant>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeFloat64Constant>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeFloat64Constant>>> => TreeNodeFloat64Constant, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeHeapConstantUsize, __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantUsize>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeHeapConstantUsize,
            __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantUsize>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeHeapConstantUsize, __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantUsize>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeHeapConstantUsize, __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantUsize>>> => TreeNodeHeapConstantUsize, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeHoleyFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeHoleyFloat64Constant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeHoleyFloat64Constant,
            __tree_node_destructor<ZoneAllocator<TreeNodeHoleyFloat64Constant>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeHoleyFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeHoleyFloat64Constant>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeHoleyFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeHoleyFloat64Constant>>> => TreeNodeHoleyFloat64Constant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>) {
        <unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>> => TreeNodeWasmCode, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeDefaultForegroundTaskRunner,
        __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeDefaultForegroundTaskRunner,
            __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeDefaultForegroundTaskRunner,
            __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>,
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeDefaultForegroundTaskRunner, __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>> => TreeNodeDefaultForegroundTaskRunner, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeWasmCompileControls, __tree_node_destructor<allocator<TreeNodeWasmCompileControls>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeWasmCompileControls,
            __tree_node_destructor<allocator<TreeNodeWasmCompileControls>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeWasmCompileControls, __tree_node_destructor<allocator<TreeNodeWasmCompileControls>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeWasmCompileControls, __tree_node_destructor<allocator<TreeNodeWasmCompileControls>>> => TreeNodeWasmCompileControls, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>) {
        <unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>> => TreeNodeTree, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeHeadAndTailIsolate, __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeHeadAndTailIsolate,
            __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeHeadAndTailIsolate, __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeHeadAndTailIsolate, __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>> => TreeNodeHeadAndTailIsolate, |this| this.arrow());

impl rt::Destroy for UniquePtrLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLabel) { UniquePtrLabel::destroy(&*this) }
}

rt::leads!(UniquePtrLabel => __tree_node<ValueTypeI32Vector, PairLabelConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>> => TreeNodeRootConstant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>>) {
        <unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>> => TreeNodeU32Smi, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>> => TreeNodeUsizeZone, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeAstNodeSourceRanges, __tree_node_destructor<ZoneAllocator<TreeNodeAstNodeSourceRanges>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeAstNodeSourceRanges,
            __tree_node_destructor<ZoneAllocator<TreeNodeAstNodeSourceRanges>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeAstNodeSourceRanges, __tree_node_destructor<ZoneAllocator<TreeNodeAstNodeSourceRanges>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeAstNodeSourceRanges, __tree_node_destructor<ZoneAllocator<TreeNodeAstNodeSourceRanges>>> => TreeNodeAstNodeSourceRanges, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeMigrateMovesDummy, __tree_node_destructor<ZoneAllocator<TreeNodeMigrateMovesDummy>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeMigrateMovesDummy,
            __tree_node_destructor<ZoneAllocator<TreeNodeMigrateMovesDummy>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeMigrateMovesDummy, __tree_node_destructor<ZoneAllocator<TreeNodeMigrateMovesDummy>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeMigrateMovesDummy, __tree_node_destructor<ZoneAllocator<TreeNodeMigrateMovesDummy>>> => TreeNodeMigrateMovesDummy, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>> => TreeNodeUsizeMoveKey, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>> => TreeNodeNodeBasicBlock, |this| this.arrow());

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplValueType) {
        UniquePtrCodeAssemblerVariableImplValueType::destroy(&*this)
    }
}

rt::leads!(UniquePtrCodeAssemblerVariableImplValueType => __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeNodeCodeAssemblerVariableImpl,
        __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeNodeCodeAssemblerVariableImpl,
            __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeNodeCodeAssemblerVariableImpl,
            __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>,
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeCodeAssemblerVariableImpl, __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>> => TreeNodeNodeCodeAssemblerVariableImpl, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeHeapConstantHeapObjectRef,
        __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeHeapConstantHeapObjectRef,
            __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeHeapConstantHeapObjectRef,
            __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeHeapConstantHeapObjectRef, __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>>> => TreeNodeHeapConstantHeapObjectRef, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeTrustedConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTrustedConstant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeTrustedConstant,
            __tree_node_destructor<ZoneAllocator<TreeNodeTrustedConstant>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeTrustedConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTrustedConstant>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeTrustedConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTrustedConstant>>> => TreeNodeTrustedConstant, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>>,
    ) {
        <unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>> => TreeNodeUsePosition, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeI32InstructionOperand,
        __tree_node_destructor<ZoneAllocator<TreeNodeI32InstructionOperand>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeI32InstructionOperand,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32InstructionOperand>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeI32InstructionOperand,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32InstructionOperand>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32InstructionOperand, __tree_node_destructor<ZoneAllocator<TreeNodeI32InstructionOperand>>> => TreeNodeI32InstructionOperand, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>,
    ) {
        <unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> => TreeNodeAssessment, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeMapRefZoneVector, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneVector>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeMapRefZoneVector,
            __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneVector>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeMapRefZoneVector, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneVector>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeMapRefZoneVector, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneVector>>> => TreeNodeMapRefZoneVector, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>) {
        <unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeMapRefZoneCompactSet, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeMapRefZoneCompactSet,
            __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeMapRefZoneCompactSet, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeMapRefZoneCompactSet, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>> => TreeNodeMapRefZoneCompactSet, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>> => TreeNodeNodeVector, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>) {
        <unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>> => TreeNodeFieldInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>) {
        <unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>>,
    ) {
        <unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>> => TreeNodeFieldInfo_2, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>,
    ) {
        <unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeNodePersistentMapNodeFieldInfo,
        __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeNodePersistentMapNodeFieldInfo,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeNodePersistentMapNodeFieldInfo,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>> => TreeNodeNodePersistentMapNodeFieldInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>) {
        <unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeFieldOrElementValue, __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeFieldOrElementValue,
            __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeFieldOrElementValue, __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeFieldOrElementValue, __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>> => TreeNodeFieldOrElementValue, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeBlockAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeBlockAssessments>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBlockAssessments,
            __tree_node_destructor<ZoneAllocator<TreeNodeBlockAssessments>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeBlockAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeBlockAssessments>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBlockAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeBlockAssessments>>> => TreeNodeBlockAssessments, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeDelayedAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeDelayedAssessments>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeDelayedAssessments,
            __tree_node_destructor<ZoneAllocator<TreeNodeDelayedAssessments>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeDelayedAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeDelayedAssessments>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeDelayedAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeDelayedAssessments>>> => TreeNodeDelayedAssessments, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeChooseOneOfTwoPredecessorStatesDummy,
        __tree_node_destructor<ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeChooseOneOfTwoPredecessorStatesDummy,
            __tree_node_destructor<ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeChooseOneOfTwoPredecessorStatesDummy,
            __tree_node_destructor<ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeChooseOneOfTwoPredecessorStatesDummy, __tree_node_destructor<ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>>> => TreeNodeChooseOneOfTwoPredecessorStatesDummy, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeComputeStateFromManyPredecessorsVote,
        __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeComputeStateFromManyPredecessorsVote,
            __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeComputeStateFromManyPredecessorsVote,
            __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
        >>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeComputeStateFromManyPredecessorsVote, __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>> => TreeNodeComputeStateFromManyPredecessorsVote, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeI32TopLevelLiveRange, __tree_node_destructor<ZoneAllocator<TreeNodeI32TopLevelLiveRange>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeI32TopLevelLiveRange,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32TopLevelLiveRange>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeI32TopLevelLiveRange, __tree_node_destructor<ZoneAllocator<TreeNodeI32TopLevelLiveRange>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32TopLevelLiveRange, __tree_node_destructor<ZoneAllocator<TreeNodeI32TopLevelLiveRange>>> => TreeNodeI32TopLevelLiveRange, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeAllocatedOperand, __tree_node_destructor<ZoneAllocator<TreeNodeAllocatedOperand>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeAllocatedOperand,
            __tree_node_destructor<ZoneAllocator<TreeNodeAllocatedOperand>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeAllocatedOperand, __tree_node_destructor<ZoneAllocator<TreeNodeAllocatedOperand>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeAllocatedOperand, __tree_node_destructor<ZoneAllocator<TreeNodeAllocatedOperand>>> => TreeNodeAllocatedOperand, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>) {
        <unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>> => TreeNodeNodeVariable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>> => TreeNodeUsizeOpIndex, |this| this.arrow());

impl rt::Destroy for UniquePtrOpIndexValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexValueType) { UniquePtrOpIndexValueType::destroy(&*this) }
}

rt::leads!(UniquePtrOpIndexValueType => __tree_node<ValueTypeOpIndex, PairOpIndexConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>>) {
        <unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>> => TreeNodeOpIndex, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeInlinedAllocation,
            __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>> => TreeNodeInlinedAllocation, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodeBoundsCheckInfo, __tree_node_destructor<ZoneAllocator<TreeNodeBoundsCheckInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBoundsCheckInfo,
            __tree_node_destructor<ZoneAllocator<TreeNodeBoundsCheckInfo>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeBoundsCheckInfo, __tree_node_destructor<ZoneAllocator<TreeNodeBoundsCheckInfo>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeBoundsCheckInfo, __tree_node_destructor<ZoneAllocator<TreeNodeBoundsCheckInfo>>> => TreeNodeBoundsCheckInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>>) {
        <unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>>>::destroy_2(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>> => TreeNodeRange, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>,
    ) {
        <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::destroy_2(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>> => TreeNodeI32ZoneList, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleCacheKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleCacheKey) { UniquePtrNativeModuleCacheKey::destroy(&*this) }
}

rt::leads!(UniquePtrNativeModuleCacheKey => __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, |this| this.arrow());

impl rt::Destroy for UniquePtrString16ValueTypeDisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeDisassemblyCollectorImpl) {
        UniquePtrString16ValueTypeDisassemblyCollectorImpl::destroy(&*this)
    }
}

rt::leads!(UniquePtrString16ValueTypeDisassemblyCollectorImpl => __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>, |this| this.arrow());

impl rt::Destroy for UniquePtrString16ValueTypeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeLocation) {
        UniquePtrString16ValueTypeLocation::destroy(&*this)
    }
}

rt::leads!(UniquePtrString16ValueTypeLocation => __tree_node<ValueTypeLocation, PairString16ConstLocation>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>> => TreeNodeBreakpointInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>>,
    ) {
        <unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>> => TreeNodeHeadAndTailVoid, |this| this.arrow());

impl rt::Destroy for UniquePtrNativeModuleTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleTreeNode) { UniquePtrNativeModuleTreeNode::destroy(&*this) }
}

rt::leads!(UniquePtrNativeModuleTreeNode => __tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>, |this| this.arrow());

rt::leads!(UniquePtrStringTreeNode => __tree_node<string, string>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringView) { UniquePtrStringView::destroy_3(&*this) }
}

rt::leads!(UniquePtrStringView => __tree_node<string_view, string_view>, |this| this.arrow());

impl rt::Destroy for UniquePtrValueNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeTuple) { UniquePtrValueNodeTuple::destroy_2(&*this) }
}

rt::leads!(UniquePtrValueNodeTuple => __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>, |this| this.arrow());

impl rt::Destroy for UniquePtrU32TreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeAllocator) { UniquePtrU32TreeNodeAllocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrU32TreeNodeAllocator => __tree_node_2<u32>, |this| this.arrow());

impl rt::Destroy for UniquePtrU32TreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeZoneAllocator) {
        UniquePtrU32TreeNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrU32TreeNodeZoneAllocator => __tree_node_2<u32>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>) {
        <unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>>::destroy_usize(&*this)
    }
}

impl rt::Destroy for UniquePtrUsizeTreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeTreeNodeAllocator) { UniquePtrUsizeTreeNodeAllocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrUsizeTreeNodeAllocator => __tree_node<usize, usize>, |this| this.arrow());

impl rt::Destroy for UniquePtrAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAddressRegion) { UniquePtrAddressRegion::destroy_3(&*this) }
}

rt::leads!(UniquePtrAddressRegion => __tree_node<AddressRegion, AddressRegion>, |this| this.arrow());

impl rt::Destroy for UniquePtrElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrElementsKind) { UniquePtrElementsKind::destroy_3(&*this) }
}

rt::leads!(UniquePtrElementsKind => __tree_node_2<ElementsKind>, |this| this.arrow());

impl rt::Destroy for UniquePtrSourceTextModuleHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleHandle) { UniquePtrSourceTextModuleHandle::destroy_2(&*this) }
}

rt::leads!(UniquePtrSourceTextModuleHandle => __tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>, |this| this.arrow());

impl rt::Destroy for UniquePtrSegmentedTableSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment) { UniquePtrSegmentedTableSegment::destroy_3(&*this) }
}

rt::leads!(UniquePtrSegmentedTableSegment => __tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>, |this| this.arrow());

impl rt::Destroy for UniquePtrSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_2) {
        UniquePtrSegmentedTableSegment_2::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrSegmentedTableSegment_2 => __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>, |this| this.arrow());

impl rt::Destroy for UniquePtrSegmentedTableSegment_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_3) {
        UniquePtrSegmentedTableSegment_3::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrSegmentedTableSegment_3 => __tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>, |this| this.arrow());

impl rt::Destroy for UniquePtrSegmentedTableSegment_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_4) {
        UniquePtrSegmentedTableSegment_4::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrSegmentedTableSegment_4 => __tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>, |this| this.arrow());

impl rt::Destroy for UniquePtrAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAccessorPair) { UniquePtrAccessorPair::destroy_3(&*this) }
}

rt::leads!(UniquePtrAccessorPair => __tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>, |this| this.arrow());

impl rt::Destroy for UniquePtrVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVariable) { UniquePtrVariable::destroy_3(&*this) }
}

rt::leads!(UniquePtrVariable => __tree_node<Ptr<variables::Variable>, Ptr<variables::Variable>>, |this| this.arrow());

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplTreeNode) {
        UniquePtrCodeAssemblerVariableImplTreeNode::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrCodeAssemblerVariableImplTreeNode => __tree_node<Ptr<CodeAssemblerVariableImpl>, Ptr<CodeAssemblerVariableImpl>>, |this| this.arrow());

impl rt::Destroy for UniquePtrInstructionOperandZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionOperandZoneAllocator) {
        UniquePtrInstructionOperandZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrInstructionOperandZoneAllocator => __tree_node<InstructionOperand, InstructionOperand>, |this| this.arrow());

impl rt::Destroy for UniquePtrJSInliningHeuristicCandidate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJSInliningHeuristicCandidate) {
        UniquePtrJSInliningHeuristicCandidate::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrJSInliningHeuristicCandidate => __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>, |this| this.arrow());

impl rt::Destroy for UniquePtrNodeTreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeTreeNodeAllocator) { UniquePtrNodeTreeNodeAllocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrNodeTreeNodeAllocator => __tree_node<Ptr<Node>, Ptr<Node>>, |this| this.arrow());

impl rt::Destroy for UniquePtrNodeTreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeTreeNodeZoneAllocator) {
        UniquePtrNodeTreeNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrNodeTreeNodeZoneAllocator => __tree_node<Ptr<Node>, Ptr<Node>>, |this| this.arrow());

impl rt::Destroy for UniquePtrRpoNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberAllocator) { UniquePtrRpoNumberAllocator::destroy_3(&*this) }
}

rt::leads!(UniquePtrRpoNumberAllocator => __tree_node_2<RpoNumber>, |this| this.arrow());

impl rt::Destroy for UniquePtrRpoNumberZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberZoneAllocator) { UniquePtrRpoNumberZoneAllocator::destroy_2(&*this) }
}

rt::leads!(UniquePtrRpoNumberZoneAllocator => __tree_node_2<RpoNumber>, |this| this.arrow());

impl rt::Destroy for UniquePtrOpIndexTreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexTreeNodeZoneAllocator) {
        UniquePtrOpIndexTreeNodeZoneAllocator::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrOpIndexTreeNodeZoneAllocator => __tree_node_2<OpIndex>, |this| this.arrow());

impl rt::Destroy for UniquePtrStoreOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreOp) { UniquePtrStoreOp::destroy_2(&*this) }
}

rt::leads!(UniquePtrStoreOp => __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>, |this| this.arrow());

impl rt::Destroy for UniquePtrBasicBlockTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockTreeNode) { UniquePtrBasicBlockTreeNode::destroy_3(&*this) }
}

rt::leads!(UniquePtrBasicBlockTreeNode => __tree_node<Ptr<BasicBlock>, Ptr<BasicBlock>>, |this| this.arrow());

impl rt::Destroy for UniquePtrInlinedAllocationTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationTreeNode) {
        UniquePtrInlinedAllocationTreeNode::destroy_2(&*this)
    }
}

rt::leads!(UniquePtrInlinedAllocationTreeNode => __tree_node<Ptr<InlinedAllocation>, Ptr<InlinedAllocation>>, |this| this.arrow());

impl rt::Destroy for UniquePtrPropertyKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyKey) { UniquePtrPropertyKey::destroy_2(&*this) }
}

rt::leads!(UniquePtrPropertyKey => __tree_node<PropertyKey, PropertyKey>, |this| this.arrow());

impl rt::Destroy for UniquePtrValueNodeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeTreeNode) { UniquePtrValueNodeTreeNode::destroy_2(&*this) }
}

rt::leads!(UniquePtrValueNodeTreeNode => __tree_node<Ptr<ValueNode>, Ptr<ValueNode>>, |this| this.arrow());

impl rt::Destroy for UniquePtrString16TreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16TreeNode) { UniquePtrString16TreeNode::destroy(&*this) }
}

rt::leads!(UniquePtrString16TreeNode => __tree_node<String16, String16>, |this| this.arrow());

impl rt::Destroy for UniquePtrVoidTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidTreeNode) { UniquePtrVoidTreeNode::destroy_3(&*this) }
}

rt::leads!(UniquePtrVoidTreeNode => __tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>, |this| this.arrow());

impl rt::Destroy for UniquePtrPersistentNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPersistentNode) { UniquePtrPersistentNode::destroy_2(&*this) }
}

impl rt::Destroy for unique_ptr<ostream, default_delete<ostream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ostream, default_delete<ostream>>) {
        unique_ptr::<ostream, default_delete<ostream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrPendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPendingAssessment) { UniquePtrPendingAssessment::destroy(&*this) }
}

impl rt::Destroy for unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>>) {
        <unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for UniquePtrI32PairTemporaryBufferDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairTemporaryBufferDeleter) {
        UniquePtrI32PairTemporaryBufferDeleter::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrI32PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairAllocator) { UniquePtrI32PairAllocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrDestructN {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDestructN) { UniquePtrDestructN::destroy_2(&*this) }
}

impl rt::Destroy for UniquePtrU8Span {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8Span) { UniquePtrU8Span::destroy(&*this) }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanDomainDispatcher, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanDomainDispatcher, Ptr<__destruct_n>>) {
        <unique_ptr_2<PairU8SpanDomainDispatcher, Ptr<__destruct_n>>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>>,
    ) {
        <unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrUsizePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePairAllocator) { UniquePtrUsizePairAllocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrStringTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringTagged) { UniquePtrStringTagged::destroy(&*this) }
}

impl rt::Destroy for UniquePtrDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultForegroundTaskRunnerNestability) {
        UniquePtrDefaultForegroundTaskRunnerNestability::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrFnPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFnPair) { UniquePtrFnPair::destroy(&*this) }
}

impl rt::Destroy for UniquePtrIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdleTask) { UniquePtrIdleTask::destroy(&*this) }
}

impl rt::Destroy for UniquePtrTaskAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskAllocator) { UniquePtrTaskAllocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobUniquePtr) {
        UniquePtrTurbofanCompilationJobUniquePtr::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedEventBase) { UniquePtrDelayedEventBase::destroy(&*this) }
}

impl rt::Destroy for UniquePtrV8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8ConsoleMessage) { UniquePtrV8ConsoleMessage::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
    ) {
        unique_ptr::<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>) {
        unique_ptr::<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrI32VectorDefaultDelete {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32VectorDefaultDelete) {
        UniquePtrI32VectorDefaultDelete::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>) {
        unique_ptr::<VectorBreakLocation, default_delete<VectorBreakLocation>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>) {
        unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>) {
        unique_ptr::<VectorDebugSymbols, default_delete<VectorDebugSymbols>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorLocation, default_delete<VectorLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorLocation, default_delete<VectorLocation>>) {
        unique_ptr::<VectorLocation, default_delete<VectorLocation>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>) {
        unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>) {
        unique_ptr::<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<VectorScope, default_delete<VectorScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScope, default_delete<VectorScope>>) {
        unique_ptr::<VectorScope, default_delete<VectorScope>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>) {
        unique_ptr::<VectorScriptPosition, default_delete<VectorScriptPosition>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>) {
        unique_ptr::<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) {
        unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) {
        unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>) {
        unique_ptr::<VectorCoverageRange, default_delete<VectorCoverageRange>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>) {
        unique_ptr::<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>) {
        unique_ptr::<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>) {
        unique_ptr::<VectorProfileNode, default_delete<VectorProfileNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>) {
        unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>) {
        unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>) {
        unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>) {
        unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
    ) {
        unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
    ) {
        unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>) {
        unique_ptr::<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>) {
        unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>) {
        unique_ptr::<VectorRemoteObject, default_delete<VectorRemoteObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>) {
        unique_ptr::<VectorDomain_2, default_delete<VectorDomain_2>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8Vector) { UniquePtrU8Vector::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for UniquePtrUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeVector) { UniquePtrUsizeVector::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for UniquePtrDeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeserializationUnit) { UniquePtrDeserializationUnit::destroy(&*this) }
}

impl rt::Destroy for UniquePtrString16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16Vector) { UniquePtrString16Vector::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for unique_ptr<Duration, default_delete<Duration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Duration, default_delete<Duration>>) {
        unique_ptr::<Duration, default_delete<Duration>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<Instant, default_delete<Instant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Instant, default_delete<Instant>>) {
        unique_ptr::<Instant, default_delete<Instant>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParsedDate, default_delete<ParsedDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedDate, default_delete<ParsedDate>>) {
        unique_ptr::<ParsedDate, default_delete<ParsedDate>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>) {
        unique_ptr::<ParsedDateTime, default_delete<ParsedDateTime>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>) {
        unique_ptr::<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlainDate, default_delete<PlainDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainDate, default_delete<PlainDate>>) {
        unique_ptr::<PlainDate, default_delete<PlainDate>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlainDateTime, default_delete<PlainDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainDateTime, default_delete<PlainDateTime>>) {
        unique_ptr::<PlainDateTime, default_delete<PlainDateTime>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>) {
        unique_ptr::<PlainMonthDay, default_delete<PlainMonthDay>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlainTime, default_delete<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainTime, default_delete<PlainTime>>) {
        unique_ptr::<PlainTime, default_delete<PlainTime>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>) {
        unique_ptr::<PlainYearMonth, default_delete<PlainYearMonth>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<Provider, default_delete<Provider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Provider, default_delete<Provider>>) {
        unique_ptr::<Provider, default_delete<Provider>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>) {
        unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::destroy_3(&*this)
    }
}

impl rt::Destroy for SandboxChars {
    #[inline(always)]
    unsafe fn destroy(this: *mut SandboxChars) { SandboxChars::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for UniquePtrUsizeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeRecyclingZoneAllocator) {
        UniquePtrUsizeRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>) {
        unique_ptr::<Ptr<usize>, default_delete<Ptr<usize>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<AllocationProfile, default_delete<AllocationProfile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocationProfile, default_delete<AllocationProfile>>) {
        unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationProfileNode) { UniquePtrAllocationProfileNode::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>) {
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>) {
        unique_ptr::<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>) {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CppHeap, default_delete<CppHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppHeap, default_delete<CppHeap>>) {
        unique_ptr::<CppHeap, default_delete<CppHeap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>) {
        unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>) {
        unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Extension, default_delete<Extension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Extension, default_delete<Extension>>) {
        unique_ptr::<Extension, default_delete<Extension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScript) { UniquePtrScript::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IdleTask, default_delete<IdleTask>>) {
        unique_ptr::<IdleTask, default_delete<IdleTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>) {
        unique_ptr::<wasm_source_info_t, default_delete<wasm_source_info_t>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<JobHandle, default_delete<JobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobHandle, default_delete<JobHandle>>) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<JobTask, default_delete<JobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTask, default_delete<JobTask>>) {
        unique_ptr::<JobTask, default_delete<JobTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>) {
        unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Platform, default_delete<Platform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Platform, default_delete<Platform>>) {
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>) {
        unique_ptr::<PropertyDescriptor, default_delete<PropertyDescriptor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>) {
        unique_ptr::<ScopedBlockingCall, default_delete<ScopedBlockingCall>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>) {
        unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CachedData, default_delete<CachedData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CachedData, default_delete<CachedData>>) {
        unique_ptr::<CachedData, default_delete<CachedData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>) {
        unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>) {
        unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>,
    ) {
        unique_ptr::<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>) {
        unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<Task, default_delete<Task>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Task, default_delete<Task>>) {
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TracingController, default_delete<TracingController>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracingController, default_delete<TracingController>>) {
        unique_ptr::<TracingController, default_delete<TracingController>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>) {
        unique_ptr::<WasmStreamingImpl, default_delete<WasmStreamingImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>) {
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>,
    ) {
        unique_ptr::<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>) {
        unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>,
    ) {
        unique_ptr::<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<RegionAllocator, default_delete<RegionAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegionAllocator, default_delete<RegionAllocator>>) {
        unique_ptr::<RegionAllocator, default_delete<RegionAllocator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>,
    ) {
        unique_ptr::<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<RecursionLevel, default_delete<RecursionLevel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecursionLevel, default_delete<RecursionLevel>>) {
        unique_ptr::<RecursionLevel, default_delete<RecursionLevel>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PropertyIterator, default_delete<PropertyIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyIterator, default_delete<PropertyIterator>>) {
        unique_ptr::<PropertyIterator, default_delete<PropertyIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScopeIterator, default_delete<ScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopeIterator, default_delete<ScopeIterator>>) {
        unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>) {
        unique_ptr::<StackTraceIterator, default_delete<StackTraceIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>>) {
        unique_ptr::<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AsyncGC, default_delete<AsyncGC>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncGC, default_delete<AsyncGC>>) {
        unique_ptr::<AsyncGC, default_delete<AsyncGC>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>>,
    ) {
        unique_ptr::<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<CancelableFuncTask, default_delete<CancelableFuncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableFuncTask, default_delete<CancelableFuncTask>>) {
        unique_ptr::<CancelableFuncTask, default_delete<CancelableFuncTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>>) {
        unique_ptr::<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            CollectCustomSpaceStatisticsAtLastGCTask,
            default_delete<CollectCustomSpaceStatisticsAtLastGCTask>,
        >,
    ) {
        unique_ptr::<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>>) {
        unique_ptr::<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>) {
        unique_ptr::<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>) {
        unique_ptr::<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>>) {
        unique_ptr::<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<InstantiateBytesResultResolver, default_delete<InstantiateBytesResultResolver>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<InstantiateBytesResultResolver, default_delete<InstantiateBytesResultResolver>>,
    ) {
        unique_ptr::<InstantiateBytesResultResolver, default_delete<InstantiateBytesResultResolver>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>>) {
        unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>>) {
        unique_ptr::<MoveListenerImpl, default_delete<MoveListenerImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>) {
        unique_ptr::<ParallelClearingJob, default_delete<ParallelClearingJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParallelItem, default_delete<ParallelItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelItem, default_delete<ParallelItem>>) {
        unique_ptr::<ParallelItem, default_delete<ParallelItem>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob) {
        UniquePtrParallelWeakHandlesProcessorJob::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob_2) {
        UniquePtrParallelWeakHandlesProcessorJob_2::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>) {
        unique_ptr::<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>) {
        unique_ptr::<RunInterruptsTask, default_delete<RunInterruptsTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SourceStream, default_delete<SourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SourceStream, default_delete<SourceStream>>) {
        unique_ptr::<SourceStream, default_delete<SourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        SweepingOnMutatorThreadForGlobalHandlesObserver,
        default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            SweepingOnMutatorThreadForGlobalHandlesObserver,
            default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
        >,
    ) {
        unique_ptr::<
            SweepingOnMutatorThreadForGlobalHandlesObserver,
            default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>,
    ) {
        unique_ptr::<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>) {
        unique_ptr::<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>) {
        unique_ptr::<AlignedCachedData, default_delete<AlignedCachedData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>,
    ) {
        unique_ptr::<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<SweepingJob, default_delete<SweepingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SweepingJob, default_delete<SweepingJob>>) {
        unique_ptr::<SweepingJob, default_delete<SweepingJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>) {
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>) {
        unique_ptr::<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>) {
        unique_ptr::<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<BackingStore, default_delete<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStore, default_delete<BackingStore>>) {
        unique_ptr::<BackingStore, default_delete<BackingStore>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>) {
        unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>) {
        unique_ptr::<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBufferedCharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBufferedCharacterStream) {
        UniquePtrBufferedCharacterStream::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>>) {
        unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CancelableTask, default_delete<CancelableTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableTask, default_delete<CancelableTask>>) {
        unique_ptr::<CancelableTask, default_delete<CancelableTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>>) {
        unique_ptr::<CodeAddressMap, default_delete<CodeAddressMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>) {
        unique_ptr::<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CodeSpace, default_delete<CodeSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeSpace, default_delete<CodeSpace>>) {
        unique_ptr::<CodeSpace, default_delete<CodeSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CompilationStatistics, default_delete<CompilationStatistics>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationStatistics, default_delete<CompilationStatistics>>) {
        unique_ptr::<CompilationStatistics, default_delete<CompilationStatistics>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>) {
        unique_ptr::<JobTaskMajor, default_delete<JobTaskMajor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>) {
        unique_ptr::<JobTaskMinor, default_delete<JobTaskMinor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>>) {
        unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<TaskState, default_delete<TaskState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskState, default_delete<TaskState>>) {
        unique_ptr::<TaskState, default_delete<TaskState>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>,
    ) {
        unique_ptr::<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            ConservativeTracedHandlesMarkingVisitor,
            default_delete<ConservativeTracedHandlesMarkingVisitor>,
        >,
    ) {
        unique_ptr::<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>) {
        unique_ptr::<ConsumedPreparseData, default_delete<ConsumedPreparseData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Coverage, default_delete<Coverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Coverage, default_delete<Coverage>>) {
        unique_ptr::<Coverage, default_delete<Coverage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>>) {
        unique_ptr::<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>>) {
        unique_ptr::<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppMarkingState, default_delete<CppMarkingState>>) {
        unique_ptr::<CppMarkingState, default_delete<CppMarkingState>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrSampleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSampleInfo) { UniquePtrSampleInfo::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>,
    ) {
        unique_ptr::<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>) {
        unique_ptr::<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugPropertyIterator, default_delete<DebugPropertyIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugPropertyIterator, default_delete<DebugPropertyIterator>>) {
        unique_ptr::<DebugPropertyIterator, default_delete<DebugPropertyIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>>) {
        unique_ptr::<DebugScopeIterator, default_delete<DebugScopeIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptimizationLiteral) { UniquePtrDeoptimizationLiteral::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<DisplayNamesInternal, default_delete<DisplayNamesInternal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DisplayNamesInternal, default_delete<DisplayNamesInternal>>) {
        unique_ptr::<DisplayNamesInternal, default_delete<DisplayNamesInternal>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>) {
        unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Evacuator, default_delete<Evacuator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Evacuator, default_delete<Evacuator>>) {
        unique_ptr::<Evacuator, default_delete<Evacuator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>) {
        unique_ptr::<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>,
    ) {
        unique_ptr::<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<FreeList, default_delete<FreeList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FreeList, default_delete<FreeList>>) {
        unique_ptr::<FreeList, default_delete<FreeList>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<GCExtension, default_delete<GCExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCExtension, default_delete<GCExtension>>) {
        unique_ptr::<GCExtension, default_delete<GCExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>>) {
        unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>,
    ) {
        unique_ptr::<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrSourceTextModuleInState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleInState) { UniquePtrSourceTextModuleInState::destroy(&*this) }
}

impl rt::Destroy for UniquePtrTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTrustedObject) { UniquePtrTrustedObject::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>,
    ) {
        unique_ptr::<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrHeapEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapEntryAllocator) { UniquePtrHeapEntryAllocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapGraphEdge) { UniquePtrHeapGraphEdge::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<HeapProfiler, default_delete<HeapProfiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapProfiler, default_delete<HeapProfiler>>) {
        unique_ptr::<HeapProfiler, default_delete<HeapProfiler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>,
    ) {
        unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>) {
        unique_ptr::<HeapSnapshot, default_delete<HeapSnapshot>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>>) {
        unique_ptr::<HeartbeatTask, default_delete<HeartbeatTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>) {
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>) {
        unique_ptr::<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<JitLogger, default_delete<JitLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JitLogger, default_delete<JitLogger>>) {
        unique_ptr::<JitLogger, default_delete<JitLogger>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>) {
        unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
    ) {
        unique_ptr::<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>>) {
        unique_ptr::<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>>,
    ) {
        unique_ptr::<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<LogFile, default_delete<LogFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogFile, default_delete<LogFile>>) {
        unique_ptr::<LogFile, default_delete<LogFile>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>) {
        unique_ptr::<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>>) {
        unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>>) {
        unique_ptr::<MainMarkingVisitor, default_delete<MainMarkingVisitor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>>) {
        unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>>) {
        unique_ptr::<MarkingWorklists, default_delete<MarkingWorklists>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>) {
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            memory_measurement::MeasureMemoryDelegate,
            default_delete<memory_measurement::MeasureMemoryDelegate>,
        >,
    ) {
        unique_ptr::<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MemoryPool, default_delete<MemoryPool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryPool, default_delete<MemoryPool>>) {
        unique_ptr::<MemoryPool, default_delete<MemoryPool>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PreparePagesTask, default_delete<PreparePagesTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PreparePagesTask, default_delete<PreparePagesTask>>) {
        unique_ptr::<PreparePagesTask, default_delete<PreparePagesTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>) {
        unique_ptr::<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>) {
        unique_ptr::<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<MemoryReducer, default_delete<MemoryReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducer, default_delete<MemoryReducer>>) {
        unique_ptr::<MemoryReducer, default_delete<MemoryReducer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>) {
        unique_ptr::<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MemoryReducerBase, default_delete<MemoryReducerBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducerBase, default_delete<MemoryReducerBase>>) {
        unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>) {
        unique_ptr::<MinorGCJobTask, default_delete<MinorGCJobTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>>) {
        unique_ptr::<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectIterator, default_delete<ObjectIterator>>) {
        unique_ptr::<ObjectIterator, default_delete<ObjectIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>) {
        unique_ptr::<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OldSpace, default_delete<OldSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OldSpace, default_delete<OldSpace>>) {
        unique_ptr::<OldSpace, default_delete<OldSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>) {
        unique_ptr::<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>,
    ) {
        unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            OptimizingCompileTaskExecutorCompileTask,
            default_delete<OptimizingCompileTaskExecutorCompileTask>,
        >,
    ) {
        unique_ptr::<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>) {
        unique_ptr::<PageEvacuationJob, default_delete<PageEvacuationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>>) {
        unique_ptr::<PagedNewSpace, default_delete<PagedNewSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParallelPreparser, default_delete<ParallelPreparser>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelPreparser, default_delete<ParallelPreparser>>) {
        unique_ptr::<ParallelPreparser, default_delete<ParallelPreparser>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParallelPreparserJob, default_delete<ParallelPreparserJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelPreparserJob, default_delete<ParallelPreparserJob>>) {
        unique_ptr::<ParallelPreparserJob, default_delete<ParallelPreparserJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>) {
        unique_ptr::<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrBlockState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState) { UniquePtrBlockState::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for UniquePtrBlockState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState_2) { UniquePtrBlockState_2::destroy::<(), (), (), ()>(&*this) }
}

impl rt::Destroy for unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>>) {
        unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>>) {
        unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PersistentHandles, default_delete<PersistentHandles>>) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PluralRulesInternal, default_delete<PluralRulesInternal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PluralRulesInternal, default_delete<PluralRulesInternal>>) {
        unique_ptr::<PluralRulesInternal, default_delete<PluralRulesInternal>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>) {
        unique_ptr::<PointersUpdatingJob, default_delete<PointersUpdatingJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Profiler, default_delete<Profiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Profiler, default_delete<Profiler>>) {
        unique_ptr::<Profiler, default_delete<Profiler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>) {
        unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>) {
        unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>,
    ) {
        unique_ptr::<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrCompressedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompressedEntry) { UniquePtrCompressedEntry::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<AllocationNode, default_delete<AllocationNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) {
        unique_ptr::<AllocationNode, default_delete<AllocationNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>) {
        unique_ptr::<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Scavenger, default_delete<Scavenger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Scavenger, default_delete<Scavenger>>) {
        unique_ptr::<Scavenger, default_delete<Scavenger>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>,
    ) {
        unique_ptr::<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>) {
        unique_ptr::<ScavengerJobTask, default_delete<ScavengerJobTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>) {
        unique_ptr::<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>>) {
        unique_ptr::<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>) {
        unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SharedSpace, default_delete<SharedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedSpace, default_delete<SharedSpace>>) {
        unique_ptr::<SharedSpace, default_delete<SharedSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>>,
    ) {
        unique_ptr::<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<SharedTrustedSpace, default_delete<SharedTrustedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedTrustedSpace, default_delete<SharedTrustedSpace>>) {
        unique_ptr::<SharedTrustedSpace, default_delete<SharedTrustedSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>) {
        unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Space, default_delete<Space>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Space, default_delete<Space>>) {
        unique_ptr::<Space, default_delete<Space>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>>) {
        unique_ptr::<StatisticsExtension, default_delete<StatisticsExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StickySpace, default_delete<StickySpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StickySpace, default_delete<StickySpace>>) {
        unique_ptr::<StickySpace, default_delete<StickySpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>>,
    ) {
        unique_ptr::<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>) {
        unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>) {
        unique_ptr::<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>::destroy_3(&*this)
    }
}

impl rt::Destroy for unique_ptr<BlockVector, default_delete<BlockVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BlockVector, default_delete<BlockVector>>) {
        unique_ptr::<BlockVector, default_delete<BlockVector>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringTable, default_delete<StringTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringTable, default_delete<StringTable>>) {
        unique_ptr::<StringTable, default_delete<StringTable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringTableData, default_delete<StringTableData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringTableData, default_delete<StringTableData>>) {
        unique_ptr::<StringTableData, default_delete<StringTableData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>) {
        unique_ptr::<MajorSweeperJob, default_delete<MajorSweeperJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>) {
        unique_ptr::<MinorSweeperJob, default_delete<MinorSweeperJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Symbolizer, default_delete<Symbolizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Symbolizer, default_delete<Symbolizer>>) {
        unique_ptr::<Symbolizer, default_delete<Symbolizer>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>>) {
        unique_ptr::<TaskOnContextDispose, default_delete<TaskOnContextDispose>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Ticker, default_delete<Ticker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Ticker, default_delete<Ticker>>) {
        unique_ptr::<Ticker, default_delete<Ticker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>>) {
        unique_ptr::<TriggerFailureExtension, default_delete<TriggerFailureExtension>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>>) {
        unique_ptr::<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TrustedSpace, default_delete<TrustedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TrustedSpace, default_delete<TrustedSpace>>) {
        unique_ptr::<TrustedSpace, default_delete<TrustedSpace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobPtr) {
        UniquePtrTurbofanCompilationJobPtr::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>) {
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TypedSlots, default_delete<TypedSlots>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>) {
        unique_ptr::<TypedSlots, default_delete<TypedSlots>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrUnbufferedCharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnbufferedCharacterStream) {
        UniquePtrUnbufferedCharacterStream::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>>) {
        unique_ptr::<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>) {
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>>) {
        unique_ptr::<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>) {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>>) {
        unique_ptr::<WeakObjectsLocal, default_delete<WeakObjectsLocal>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrYoungGenerationMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrYoungGenerationMarkingVisitor) {
        UniquePtrYoungGenerationMarkingVisitor::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        YoungGenerationRememberedSetsMarkingWorklist,
        default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            YoungGenerationRememberedSetsMarkingWorklist,
            default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
        >,
    ) {
        unique_ptr::<
            YoungGenerationRememberedSetsMarkingWorklist,
            default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>>) {
        unique_ptr::<YoungPendingAllocations, default_delete<YoungPendingAllocations>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Zone, default_delete<Zone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Zone, default_delete<Zone>>) {
        unique_ptr::<Zone, default_delete<Zone>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>) {
        unique_ptr::<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>) {
        unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>) {
        unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>) {
        unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<JobDispatcher, default_delete<JobDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobDispatcher, default_delete<JobDispatcher>>) {
        unique_ptr::<JobDispatcher, default_delete<JobDispatcher>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockRecyclingZoneAllocator) {
        UniquePtrBasicBlockRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrLoopStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLoopStackEntry) { UniquePtrLoopStackEntry::destroy(&*this) }
}

impl rt::Destroy for UniquePtrExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExceptionHandler) { UniquePtrExceptionHandler::destroy(&*this) }
}

impl rt::Destroy for UniquePtrIteratorsStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIteratorsStates) { UniquePtrIteratorsStates::destroy(&*this) }
}

impl rt::Destroy for unique_ptr_2<CaseInfo, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<CaseInfo, Ptr<__destruct_n>>) {
        <unique_ptr_2<CaseInfo, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>>) {
        <unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>,
    ) {
        unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            CodeAssemblerTurboshaftCompilationJob,
            default_delete<CodeAssemblerTurboshaftCompilationJob>,
        >,
    ) {
        unique_ptr::<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CodeGenerator, default_delete<CodeGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeGenerator, default_delete<CodeGenerator>>) {
        unique_ptr::<CodeGenerator, default_delete<CodeGenerator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrDFSStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDFSStackEntry) { UniquePtrDFSStackEntry::destroy(&*this) }
}

impl rt::Destroy for UniquePtrDeoptimizationExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptimizationExit) { UniquePtrDeoptimizationExit::destroy(&*this) }
}

impl rt::Destroy for UniquePtrNodeState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState) { UniquePtrNodeState::destroy(&*this) }
}

impl rt::Destroy for UniquePtrNodeState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState_2) { UniquePtrNodeState_2::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<JSHeapBroker, default_delete<JSHeapBroker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JSHeapBroker, default_delete<JSHeapBroker>>) {
        unique_ptr::<JSHeapBroker, default_delete<JSHeapBroker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeAllocator) { UniquePtrNodeAllocator::destroy(&*this) }
}

impl rt::Destroy for UniquePtrNodeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeRecyclingZoneAllocator) {
        UniquePtrNodeRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>>) {
        unique_ptr::<PipelineCompilationJob, default_delete<PipelineCompilationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrNodeState_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState_3) { UniquePtrNodeState_3::destroy(&*this) }
}

impl rt::Destroy for UniquePtrRpoNumberAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberAllocatorDestructor) {
        UniquePtrRpoNumberAllocatorDestructor::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>) {
        unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy
    for unique_ptr<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            TurboshaftAssemblerBuiltinCompilationJob,
            default_delete<TurboshaftAssemblerBuiltinCompilationJob>,
        >,
    ) {
        unique_ptr::<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<WasmTurboshaftWrapperCompilationJob, default_delete<WasmTurboshaftWrapperCompilationJob>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<WasmTurboshaftWrapperCompilationJob, default_delete<WasmTurboshaftWrapperCompilationJob>>,
    ) {
        unique_ptr::<WasmTurboshaftWrapperCompilationJob, default_delete<WasmTurboshaftWrapperCompilationJob>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrOpIndexRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexRecyclingZoneAllocator) {
        UniquePtrOpIndexRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrSnapshotData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_2) { UniquePtrSnapshotData_2::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_3) { UniquePtrSnapshotData_3::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_6) { UniquePtrSnapshotData_6::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_7) { UniquePtrSnapshotData_7::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_8) { UniquePtrSnapshotData_8::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_9) { UniquePtrSnapshotData_9::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_10) { UniquePtrSnapshotData_10::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_11) { UniquePtrSnapshotData_11::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_12) { UniquePtrSnapshotData_12::destroy(&*this) }
}

impl rt::Destroy for UniquePtrSnapshotData_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_13) { UniquePtrSnapshotData_13::destroy(&*this) }
}

impl rt::Destroy for UniquePtrBoolSnapshotTableEntryNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBoolSnapshotTableEntryNoKeyData) {
        UniquePtrBoolSnapshotTableEntryNoKeyData::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrValueNodeSnapshotTableEntryNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeSnapshotTableEntryNoKeyData) {
        UniquePtrValueNodeSnapshotTableEntryNoKeyData::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrMapMaskAndOr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMapMaskAndOr) { UniquePtrMapMaskAndOr::destroy(&*this) }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryKeyData) {
        UniquePtrOpIndexSnapshotTableEntryKeyData::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryVariableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryVariableData) {
        UniquePtrOpIndexSnapshotTableEntryVariableData::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryKeyData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryKeyData_2) {
        UniquePtrOpIndexSnapshotTableEntryKeyData_2::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrStoreObservability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreObservability) { UniquePtrStoreObservability::destroy(&*this) }
}

impl rt::Destroy for UniquePtrTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeSnapshotTableEntry) { UniquePtrTypeSnapshotTableEntry::destroy(&*this) }
}

impl rt::Destroy for UniquePtrValueNodeSnapshotTableEntryObjectField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeSnapshotTableEntryObjectField) {
        UniquePtrValueNodeSnapshotTableEntryObjectField::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrValueTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueTypeSnapshotTableEntry) {
        UniquePtrValueTypeSnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>>) {
        <unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>>) {
        <unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>) {
        unique_ptr::<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrRegisterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegisterInfo) { UniquePtrRegisterInfo::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>>) {
        unique_ptr::<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>>) {
        unique_ptr::<PrototypeAssignments, default_delete<PrototypeAssignments>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrLoopEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLoopEffects) { UniquePtrLoopEffects::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>) {
        unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>) {
        unique_ptr::<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>) {
        unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>,
    ) {
        unique_ptr::<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrHandlerTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHandlerTableEntry) { UniquePtrHandlerTableEntry::destroy(&*this) }
}

impl rt::Destroy for UniquePtrWasmModuleCompiled {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleCompiled) {
        UniquePtrWasmModuleCompiled::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmModuleInstantiated {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleInstantiated) {
        UniquePtrWasmModuleInstantiated::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>) {
        unique_ptr::<DelayedEventBase, default_delete<DelayedEventBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RecorderTask, default_delete<RecorderTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecorderTask, default_delete<RecorderTask>>) {
        unique_ptr::<RecorderTask, default_delete<RecorderTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>) {
        unique_ptr::<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>) {
        unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>>) {
        <unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<Tree>, __temporary_buffer_deleter<Ptr<Tree>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<Tree>, __temporary_buffer_deleter<Ptr<Tree>>>) {
        <unique_ptr_2<Ptr<Tree>, __temporary_buffer_deleter<Ptr<Tree>>>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>>) {
        unique_ptr::<BackgroundCompileJob, default_delete<BackgroundCompileJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            CallMoreFunctionsCanBeSerializedCallback,
            default_delete<CallMoreFunctionsCanBeSerializedCallback>,
        >,
    ) {
        unique_ptr::<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>) {
        unique_ptr::<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>) {
        unique_ptr::<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<QueueImpl, default_delete<QueueImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<QueueImpl, default_delete<QueueImpl>>) {
        unique_ptr::<QueueImpl, default_delete<QueueImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>) {
        unique_ptr::<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>,
    ) {
        unique_ptr::<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>) {
        unique_ptr::<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>) {
        unique_ptr::<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>>) {
        unique_ptr::<WriteOutPGOTask, default_delete<WriteOutPGOTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>) {
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>) {
        unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CompilationStateCallback, default_delete<CompilationStateCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationStateCallback, default_delete<CompilationStateCallback>>) {
        unique_ptr::<CompilationStateCallback, default_delete<CompilationStateCallback>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>) {
        unique_ptr::<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>>) {
        unique_ptr::<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>) {
        unique_ptr::<CompilationEventCallback, default_delete<CompilationEventCallback>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CompilationState, default_delete<CompilationState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationState, default_delete<CompilationState>>) {
        unique_ptr::<CompilationState, default_delete<CompilationState>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugInfo, default_delete<DebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugInfo, default_delete<DebugInfo>>) {
        unique_ptr::<DebugInfo, default_delete<DebugInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>) {
        unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>>) {
        unique_ptr::<DeserializeCodeTask, default_delete<DeserializeCodeTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FastApiData, default_delete<FastApiData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FastApiData, default_delete<FastApiData>>) {
        unique_ptr::<FastApiData, default_delete<FastApiData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>>) {
        unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
    ) {
        unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<NamesProvider, default_delete<NamesProvider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamesProvider, default_delete<NamesProvider>>) {
        unique_ptr::<NamesProvider, default_delete<NamesProvider>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NativeModule, default_delete<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeModule, default_delete<NativeModule>>) {
        unique_ptr::<NativeModule, default_delete<NativeModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>) {
        unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfileInformation, default_delete<ProfileInformation>>) {
        unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StackMemory, default_delete<StackMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackMemory, default_delete<StackMemory>>) {
        unique_ptr::<StackMemory, default_delete<StackMemory>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>) {
        unique_ptr::<StreamingDecoder, default_delete<StreamingDecoder>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>>) {
        unique_ptr::<DecodeFunctionBody, default_delete<DecodeFunctionBody>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>>) {
        unique_ptr::<DecodeFunctionLength, default_delete<DecodeFunctionLength>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>) {
        unique_ptr::<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>) {
        unique_ptr::<DecodeSectionID, default_delete<DecodeSectionID>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>) {
        unique_ptr::<DecodeSectionLength, default_delete<DecodeSectionLength>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>>) {
        unique_ptr::<DecodeSectionPayload, default_delete<DecodeSectionPayload>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DecodingState, default_delete<DecodingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodingState, default_delete<DecodingState>>) {
        unique_ptr::<DecodingState, default_delete<DecodingState>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>) {
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>,
    ) {
        unique_ptr::<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmCode, default_delete<WasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmCode, default_delete<WasmCode>>) {
        unique_ptr::<WasmCode, default_delete<WasmCode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrNoValidationTagLiftoffCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNoValidationTagLiftoffCompiler) {
        UniquePtrNoValidationTagLiftoffCompiler::destroy_2(&*this)
    }
}

impl rt::Destroy for UniquePtrNoValidationTagTurboshaftGraphBuildingInterface {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNoValidationTagTurboshaftGraphBuildingInterface) {
        UniquePtrNoValidationTagTurboshaftGraphBuildingInterface::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<IsolateInfo, default_delete<IsolateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IsolateInfo, default_delete<IsolateInfo>>) {
        unique_ptr::<IsolateInfo, default_delete<IsolateInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LogCodesTask, default_delete<LogCodesTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogCodesTask, default_delete<LogCodesTask>>) {
        unique_ptr::<LogCodesTask, default_delete<LogCodesTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>) {
        unique_ptr::<NativeModuleInfo, default_delete<NativeModuleInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<WasmExport, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<WasmExport, Ptr<__destruct_n>>) {
        <unique_ptr_2<WasmExport, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>>) {
        <unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>) {
        unique_ptr::<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>) {
        unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>>) {
        unique_ptr::<DefaultJobHandle, default_delete<DefaultJobHandle>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>>) {
        unique_ptr::<DefaultJobWorker, default_delete<DefaultJobWorker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>) {
        unique_ptr::<DefaultPlatform, default_delete<DefaultPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        DefaultWorkerThreadsTaskRunnerWorkerThread,
        default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    ) {
        unique_ptr::<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>,
    ) {
        unique_ptr::<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TracedValue, default_delete<TracedValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracedValue, default_delete<TracedValue>>) {
        unique_ptr::<TracedValue, default_delete<TracedValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Notification, default_delete<Notification>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Notification, default_delete<Notification>>) {
        unique_ptr::<Notification, default_delete<Notification>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PreSerialized, default_delete<PreSerialized>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PreSerialized, default_delete<PreSerialized>>) {
        unique_ptr::<PreSerialized, default_delete<PreSerialized>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProtocolError, default_delete<ProtocolError>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProtocolError, default_delete<ProtocolError>>) {
        unique_ptr::<ProtocolError, default_delete<ProtocolError>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Response, default_delete<Response>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Response, default_delete<Response>>) {
        unique_ptr::<Response, default_delete<Response>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DeferredMessage, default_delete<DeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeferredMessage, default_delete<DeferredMessage>>) {
        unique_ptr::<DeferredMessage, default_delete<DeferredMessage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>) {
        unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WeakPtr, default_delete<WeakPtr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakPtr, default_delete<WeakPtr>>) {
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>) {
        unique_ptr::<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>>) {
        unique_ptr::<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ParserHandler, default_delete<ParserHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParserHandler, default_delete<ParserHandler>>) {
        unique_ptr::<ParserHandler, default_delete<ParserHandler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Serializable, default_delete<Serializable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Serializable, default_delete<Serializable>>) {
        unique_ptr::<Serializable, default_delete<Serializable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrState) { UniquePtrState::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<BigIntMirror, default_delete<BigIntMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BigIntMirror, default_delete<BigIntMirror>>) {
        unique_ptr::<BigIntMirror, default_delete<BigIntMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>) {
        unique_ptr::<EmptyStringBuffer, default_delete<EmptyStringBuffer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrAwaitPromiseCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAwaitPromiseCallback) {
        UniquePtrAwaitPromiseCallback::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrCallFunctionOnCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFunctionOnCallback) {
        UniquePtrCallFunctionOnCallback::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrEvaluateCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackEvaluateCallbackWrapper) {
        UniquePtrEvaluateCallbackEvaluateCallbackWrapper::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrRunScriptCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunScriptCallback) {
        UniquePtrRunScriptCallback::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FunctionMirror, default_delete<FunctionMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionMirror, default_delete<FunctionMirror>>) {
        unique_ptr::<FunctionMirror, default_delete<FunctionMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>) {
        unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>>) {
        unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LocationMirror, default_delete<LocationMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LocationMirror, default_delete<LocationMirror>>) {
        unique_ptr::<LocationMirror, default_delete<LocationMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NumberMirror, default_delete<NumberMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NumberMirror, default_delete<NumberMirror>>) {
        unique_ptr::<NumberMirror, default_delete<NumberMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ObjectMirror, default_delete<ObjectMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectMirror, default_delete<ObjectMirror>>) {
        unique_ptr::<ObjectMirror, default_delete<ObjectMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>) {
        unique_ptr::<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringBuffer16, default_delete<StringBuffer16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer16, default_delete<StringBuffer16>>) {
        unique_ptr::<StringBuffer16, default_delete<StringBuffer16>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringBuffer8, default_delete<StringBuffer8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer8, default_delete<StringBuffer8>>) {
        unique_ptr::<StringBuffer8, default_delete<StringBuffer8>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SymbolMirror, default_delete<SymbolMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SymbolMirror, default_delete<SymbolMirror>>) {
        unique_ptr::<SymbolMirror, default_delete<SymbolMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AsyncStackTrace, default_delete<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncStackTrace, default_delete<AsyncStackTrace>>) {
        unique_ptr::<AsyncStackTrace, default_delete<AsyncStackTrace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>) {
        unique_ptr::<DeepSerializationResult, default_delete<DeepSerializationResult>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>) {
        unique_ptr::<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<InspectedContext, default_delete<InspectedContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InspectedContext, default_delete<InspectedContext>>) {
        unique_ptr::<InspectedContext, default_delete<InspectedContext>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>) {
        unique_ptr::<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>>) {
        unique_ptr::<RemoteCallFrameId, default_delete<RemoteCallFrameId>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>) {
        unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>) {
        unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>) {
        unique_ptr::<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrCachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCachedScript) { UniquePtrCachedScript::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>) {
        unique_ptr::<V8DebuggerScript, default_delete<V8DebuggerScript>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>,
    ) {
        unique_ptr::<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>) {
        unique_ptr::<HeapSnapshotTask, default_delete<HeapSnapshotTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8Inspector, default_delete<V8Inspector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8Inspector, default_delete<V8Inspector>>) {
        unique_ptr::<V8Inspector, default_delete<V8Inspector>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CancelToken, default_delete<CancelToken>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelToken, default_delete<CancelToken>>) {
        unique_ptr::<CancelToken, default_delete<CancelToken>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>) {
        unique_ptr::<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>) {
        unique_ptr::<V8InspectorSession, default_delete<V8InspectorSession>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>) {
        unique_ptr::<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8Regex, default_delete<V8Regex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8Regex, default_delete<V8Regex>>) {
        unique_ptr::<V8Regex, default_delete<V8Regex>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTrace, default_delete<V8StackTrace>>) {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>) {
        unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValueMirror, default_delete<ValueMirror>>) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WrapOptions, default_delete<WrapOptions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WrapOptions, default_delete<WrapOptions>>) {
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BinaryValue, default_delete<BinaryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BinaryValue, default_delete<BinaryValue>>) {
        unique_ptr::<BinaryValue, default_delete<BinaryValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>) {
        unique_ptr::<ConsoleMessage, default_delete<ConsoleMessage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>) {
        unique_ptr::<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>) {
        unique_ptr::<SearchMatch, default_delete<SearchMatch>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>) {
        unique_ptr::<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CallFrame, default_delete<CallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFrame, default_delete<CallFrame>>) {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugSymbols, default_delete<DebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSymbols, default_delete<DebugSymbols>>) {
        unique_ptr::<DebugSymbols, default_delete<DebugSymbols>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::DomainDispatcherImpl, default_delete<Debugger::DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Debugger::DomainDispatcherImpl, default_delete<Debugger::DomainDispatcherImpl>>,
    ) {
        unique_ptr::<Debugger::DomainDispatcherImpl, default_delete<Debugger::DomainDispatcherImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<Location, default_delete<Location>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Location, default_delete<Location>>) {
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LocationRange, default_delete<LocationRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LocationRange, default_delete<LocationRange>>) {
        unique_ptr::<LocationRange, default_delete<LocationRange>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>) {
        unique_ptr::<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>) {
        unique_ptr::<Debugger::Scope, default_delete<Debugger::Scope>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScriptPosition, default_delete<ScriptPosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptPosition, default_delete<ScriptPosition>>) {
        unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>) {
        unique_ptr::<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>) {
        unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>) {
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FundamentalValue, default_delete<FundamentalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FundamentalValue, default_delete<FundamentalValue>>) {
        unique_ptr::<FundamentalValue, default_delete<FundamentalValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>) {
        unique_ptr::<CollectGarbageCallback, default_delete<CollectGarbageCallback>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>) {
        unique_ptr::<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>>) {
        unique_ptr::<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy
    for unique_ptr<
        crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
        default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
            default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>,
        >,
    ) {
        unique_ptr::<
            crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
            default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>) {
        unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>) {
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>) {
        unique_ptr::<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>>,
    ) {
        unique_ptr::<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ListValue, default_delete<ListValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListValue, default_delete<ListValue>>) {
        unique_ptr::<ListValue, default_delete<ListValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Protocol::Object, default_delete<Protocol::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Protocol::Object, default_delete<Protocol::Object>>) {
        unique_ptr::<Protocol::Object, default_delete<Protocol::Object>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CoverageRange, default_delete<CoverageRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CoverageRange, default_delete<CoverageRange>>) {
        unique_ptr::<CoverageRange, default_delete<CoverageRange>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
        default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
            default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>,
        >,
    ) {
        unique_ptr::<
            crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
            default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>) {
        unique_ptr::<FunctionCoverage, default_delete<FunctionCoverage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>) {
        unique_ptr::<PositionTickInfo, default_delete<PositionTickInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Profile, default_delete<Profile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Profile, default_delete<Profile>>) {
        unique_ptr::<Profile, default_delete<Profile>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProfileNode, default_delete<ProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfileNode, default_delete<ProfileNode>>) {
        unique_ptr::<ProfileNode, default_delete<ProfileNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>) {
        unique_ptr::<ScriptCoverage, default_delete<ScriptCoverage>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>>) {
        unique_ptr::<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) {
        unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>) {
        unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>) {
        unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) {
        unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>) {
        unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CallArgument, default_delete<CallArgument>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallArgument, default_delete<CallArgument>>) {
        unique_ptr::<CallArgument, default_delete<CallArgument>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>) {
        unique_ptr::<Runtime::CallFrame, default_delete<Runtime::CallFrame>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>) {
        unique_ptr::<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CustomPreview, default_delete<CustomPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CustomPreview, default_delete<CustomPreview>>) {
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::DeepSerializedValue, default_delete<Runtime::DeepSerializedValue>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Runtime::DeepSerializedValue, default_delete<Runtime::DeepSerializedValue>>,
    ) {
        unique_ptr::<Runtime::DeepSerializedValue, default_delete<Runtime::DeepSerializedValue>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>>,
    ) {
        unique_ptr::<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<EntryPreview, default_delete<EntryPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EntryPreview, default_delete<EntryPreview>>) {
        unique_ptr::<EntryPreview, default_delete<EntryPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>) {
        unique_ptr::<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) {
        unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>) {
        unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>) {
        unique_ptr::<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ObjectPreview, default_delete<ObjectPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>) {
        unique_ptr::<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>) {
        unique_ptr::<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<PropertyPreview, default_delete<PropertyPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>) {
        unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RemoteObject, default_delete<RemoteObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>) {
        unique_ptr::<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SerializationOptions, default_delete<SerializationOptions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SerializationOptions, default_delete<SerializationOptions>>) {
        unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StackTrace, default_delete<StackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTrace, default_delete<StackTrace>>) {
        unique_ptr::<StackTrace, default_delete<StackTrace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StackTraceId, default_delete<StackTraceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>) {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TerminateExecutionCallbackImpl, default_delete<TerminateExecutionCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TerminateExecutionCallbackImpl, default_delete<TerminateExecutionCallbackImpl>>,
    ) {
        unique_ptr::<TerminateExecutionCallbackImpl, default_delete<TerminateExecutionCallbackImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<Domain, default_delete<Domain>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Domain, default_delete<Domain>>) {
        unique_ptr::<Domain, default_delete<Domain>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Schema::Domain, default_delete<Schema::Domain>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Schema::Domain, default_delete<Schema::Domain>>) {
        unique_ptr::<Schema::Domain, default_delete<Schema::Domain>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>>,
    ) {
        unique_ptr::<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringValue, default_delete<StringValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringValue, default_delete<StringValue>>) {
        unique_ptr::<StringValue, default_delete<StringValue>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Protocol::Value, default_delete<Protocol::Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>) {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self { Self { __ptr: Ptr::null(), _of: PhantomData } }
}

impl UniquePtrArrayArray<PlatformDeleter, usize> {
    #[inline]
    pub unsafe fn with_ptrrtcvoid(p1: Ptr<rt::c_void>, __deleter: PlatformDeleter) -> Self {
        Self { __ptr: Ptr::null(), __deleter }
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }

    #[inline]
    pub unsafe fn reset_with_ptr(&self, __ptr: Ptr<usize>) {
        let tmp = self.__ptr;
        self.m().__ptr = __ptr;
        if !tmp.is_null() {
            self.__deleter.call(tmp);
        }
    }

    #[inline]
    pub unsafe fn reset(&self) {
        let tmp = self.__ptr;
        self.m().__ptr = Ptr::null();
        if !tmp.is_null() {
            self.__deleter.call(tmp);
        }
    }
}

impl UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8> {
    #[inline]
    pub unsafe fn from_u8(__u: Ptr<UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>>) -> Self {
        let this = Self { __ptr: __u.release(), _of: PhantomData };
        _ = DefaultDeleteArray::<[u8; 0]>::new(*__u.get_deleter());
        this
    }
}

impl UniquePtrArray<FreeDeleter, StubCacheEntry> {
    #[inline]
    pub unsafe fn reset(&self) {
        let tmp = self.__ptr;
        self.m().__ptr = Ptr::null();
        if !tmp.is_null() {
            FreeDeleter { _empty: 0 }.call(tmp.cast());
        }
    }
}

impl rt::Destroy for UniquePtrArrayArray<PlatformDeleter, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayArray<PlatformDeleter, usize>) {
        UniquePtrArrayArray::<PlatformDeleter, usize>::destroy_2(&*this)
    }
}

#[inline]
pub unsafe fn eq(
    __x: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    __y: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn make_unique_class_name_as_heap_object_name_scope(
    heap: Ptr<HeapBase>,
) -> unique_ptr<ClassNameAsHeapObjectNameScope, default_delete<ClassNameAsHeapObjectNameScope>> {
    let p = rt::operator_new(size_of::<ClassNameAsHeapObjectNameScope>()).cast::<ClassNameAsHeapObjectNameScope>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_compaction_worklists() -> unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>>
{
    let p = rt::operator_new(size_of::<CompactionWorklists>()).cast::<CompactionWorklists>();
    *p.m() = rt::zeroed!(CompactionWorklists);
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_concurrent_marking_visitor(
    p1: Ptr<HeapBase>,
    p2: Ptr<ConcurrentMarkingState>,
) -> unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>> {
    let p = rt::operator_new(size_of::<ConcurrentMarkingVisitor>()).cast::<ConcurrentMarkingVisitor>();
    p.construct(p1, p2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_gc_invoker_impl(
    collector: Ptr<GarbageCollector>,
    platform: Ptr<platform::Platform>,
    stack_support: StackSupport,
) -> unique_ptr<GCInvokerImpl, default_delete<GCInvokerImpl>> {
    let p = rt::operator_new(size_of::<GCInvokerImpl>()).cast::<GCInvokerImpl>();
    p.construct(collector, platform, stack_support);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_heap(
    __args: Ptr<shared_ptr<platform::Platform>>,
    __args_2: Ptr<HeapOptions>,
) -> unique_ptr<
    crate::src::heap::cppgc_internal::heap::Heap,
    default_delete<crate::src::heap::cppgc_internal::heap::Heap>,
> {
    let p = rt::operator_new(size_of::<crate::src::heap::cppgc_internal::heap::Heap>())
        .cast::<crate::src::heap::cppgc_internal::heap::Heap>();
    let a = shared_ptr::new_move(__args);
    rt::scoped!(HeapOptions, t = HeapOptions::new_move(__args_2));
    p.construct(a, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_heap_growing_impl(
    collector: Ptr<GarbageCollector>,
    stats_collector: Ptr<StatsCollector>,
    constraints: HeapResourceConstraints,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
) -> unique_ptr<HeapGrowingImpl, default_delete<HeapGrowingImpl>> {
    let p = rt::operator_new(size_of::<HeapGrowingImpl>()).cast::<HeapGrowingImpl>();
    p.construct(collector, stats_collector, constraints, marking_support, sweeping_support);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_large_page_space(
    heap: Ptr<RawHeap>,
    index: usize,
) -> unique_ptr<LargePageSpace, default_delete<LargePageSpace>> {
    let p = rt::operator_new(size_of::<LargePageSpace>()).cast::<LargePageSpace>();
    p.construct(heap, index);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_marker(
    p1: Ptr<HeapBase>,
    p2: Ptr<platform::Platform>,
    p3: MarkingConfig,
) -> unique_ptr<Marker, default_delete<Marker>> {
    let p = rt::operator_new(size_of::<Marker>()).cast::<Marker>();
    p.construct(p1, p2, p3);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_task(
    marker: Ptr<MarkerBase>,
    stack_state: EmbedderStackState,
) -> unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    let p = rt::operator_new(size_of::<IncrementalMarkingTask>()).cast::<IncrementalMarkingTask>();
    p.construct(marker, stack_state);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_normal_page_space(
    heap: Ptr<RawHeap>,
    index: usize,
    is_compactable: bool,
) -> unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>> {
    let p = rt::operator_new(size_of::<NormalPageSpace>()).cast::<NormalPageSpace>();
    p.construct(heap, index, is_compactable);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_page_backend(
    normal_page_allocator: Ptr<PageAllocator>,
    large_page_allocator: Ptr<PageAllocator>,
) -> unique_ptr<PageBackend, default_delete<PageBackend>> {
    let p = rt::operator_new(size_of::<PageBackend>()).cast::<PageBackend>();
    p.construct(normal_page_allocator, large_page_allocator);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_pre_finalizer_handler(
    heap: Ptr<HeapBase>,
) -> unique_ptr<PreFinalizerHandler, default_delete<PreFinalizerHandler>> {
    let p = rt::operator_new(size_of::<PreFinalizerHandler>()).cast::<PreFinalizerHandler>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_stats_collector(
    p1: Ptr<platform::Platform>,
) -> unique_ptr<StatsCollector, default_delete<StatsCollector>> {
    let p = rt::operator_new(size_of::<StatsCollector>()).cast::<StatsCollector>();
    p.construct(p1);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_sweeper_impl(heap: Ptr<HeapBase>) -> unique_ptr<SweeperImpl, default_delete<SweeperImpl>> {
    let p = rt::operator_new(size_of::<SweeperImpl>()).cast::<SweeperImpl>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_stack() -> unique_ptr<Stack, default_delete<Stack>> {
    let p = rt::operator_new(size_of::<Stack>()).cast::<Stack>();
    *p.m() = rt::zeroed!(Stack);
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_persistent_node() -> UniquePtrPersistentNode {
    let p = rt::operator_new(size_of::<array<PersistentNode, 256>>()).cast::<array<PersistentNode, 256>>();
    *p.m() = rt::zeroed!(array<PersistentNode, 256>);
    p.construct();
    UniquePtrPersistentNode::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_wasm_module_compilation_impl(
    __args: WasmEnabledFeatures,
    __args_2: Ptr<CompileTimeImports>,
) -> unique_ptr<WasmModuleCompilationImpl, default_delete<WasmModuleCompilationImpl>> {
    let p = rt::operator_new(size_of::<WasmModuleCompilationImpl>()).cast::<WasmModuleCompilationImpl>();
    rt::object!(t = CompileTimeImports::construct_move(__args_2));
    p.construct(__args, t);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_wasm_streaming(
    __args: Ptr<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>>,
) -> unique_ptr<WasmStreaming, default_delete<WasmStreaming>> {
    let p = rt::operator_new(size_of::<WasmStreaming>()).cast::<WasmStreaming>();
    p.construct(unique_ptr::new_move(__args));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_wasm_streaming_impl_i8(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<[i8; 25]>,
    __args_3: Ptr<CompileTimeImports>,
    __args_4: Ptr<shared_ptr<CompilationResultResolver>>,
) -> unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    let a = rt::operator_new(size_of::<WasmStreamingImpl>()).cast::<WasmStreamingImpl>();
    rt::object!(t = CompileTimeImports::construct_move(__args_3));
    unique_ptr::with_ptr(rt::new_at(
        a,
        WasmStreamingImpl::new(__args, __args_2.cast(), t, shared_ptr::new_copy(*__args_4)),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_wasm_streaming_impl_str(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<i8>,
    __args_3: Ptr<CompileTimeImports>,
    __args_4: Ptr<shared_ptr<CompilationResultResolver>>,
) -> unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    let a = rt::operator_new(size_of::<WasmStreamingImpl>()).cast::<WasmStreamingImpl>();
    rt::object!(t = CompileTimeImports::construct_move(__args_3));
    unique_ptr::with_ptr(rt::new_at(a, WasmStreamingImpl::new(__args, __args_2, t, shared_ptr::new_copy(*__args_4))))
}

#[inline]
pub unsafe fn make_unique_bounded_page_allocator(
    page_allocator: Ptr<PageAllocator>,
    start: usize,
    size: usize,
    allocate_page_size: usize,
    page_initialization_mode: PageInitializationMode,
    page_freeing_mode: PageFreeingMode,
) -> unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
    let p = rt::operator_new(size_of::<BoundedPageAllocator>()).cast::<BoundedPageAllocator>();
    p.construct(page_allocator, start, size, allocate_page_size, page_initialization_mode, page_freeing_mode);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_emulated_virtual_address_subspace(
    parent_space: Ptr<VirtualAddressSpace>,
    base: usize,
    mapped_size: usize,
    total_size: usize,
) -> unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>()).cast::<EmulatedVirtualAddressSubspace>();
    p.construct(parent_space, base, mapped_size, total_size);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_page_allocator()
-> unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>> {
    let p = rt::operator_new(size_of::<page_allocator::PageAllocator>()).cast::<page_allocator::PageAllocator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_region_allocator(
    address: usize,
    size: usize,
    page_size: usize,
) -> unique_ptr<RegionAllocator, default_delete<RegionAllocator>> {
    let p = rt::operator_new(size_of::<RegionAllocator>()).cast::<RegionAllocator>();
    p.construct(address, size, page_size);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_virtual_address_space_page_allocator(
    vas: Ptr<VirtualAddressSpace>,
) -> unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    let p = rt::operator_new(size_of::<VirtualAddressSpacePageAllocator>()).cast::<VirtualAddressSpacePageAllocator>();
    p.construct(vas);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_async_gc(
    __args: Ptr<Isolate>,
    __args_2: Local<PromiseResolver>,
    __args_3: Ptr<GCOptions>,
) -> unique_ptr<AsyncGC, default_delete<AsyncGC>> {
    let p = rt::operator_new(size_of::<AsyncGC>()).cast::<AsyncGC>();
    rt::scoped!(GCOptions, t = GCOptions::new_copy(__args_3));
    p.construct(__args, __args_2, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_background_collection_interrupt_task(
    heap: Ptr<Heap>,
) -> unique_ptr<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>> {
    let p =
        rt::operator_new(size_of::<BackgroundCollectionInterruptTask>()).cast::<BackgroundCollectionInterruptTask>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_collect_custom_space_statistics_at_last_gc_task(
    __args: Ptr<HeapBase>,
    __args_2: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
    __args_3: Ptr<unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>>,
) -> unique_ptr<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<CollectCustomSpaceStatisticsAtLastGCTask>())
            .cast::<CollectCustomSpaceStatisticsAtLastGCTask>(),
        CollectCustomSpaceStatisticsAtLastGCTask::new(
            __args,
            Ptr::to(&mut rt::scoped(vector::new_move(__args_2)).0),
            unique_ptr::new_move(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_external_assembler_buffer_impl(
    __args: Ptr<u8>,
    __args_2: i32,
) -> unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>> {
    unique_ptr::with_ptr(rt::new_at(
        ExternalAssemblerBufferImpl::operator_new(size_of::<ExternalAssemblerBufferImpl>())
            .cast::<ExternalAssemblerBufferImpl>(),
        ExternalAssemblerBufferImpl::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_icu4_c_plural_rules_backend(
    __args: Ptr<unique_ptr<PluralRules, default_delete<PluralRules>>>,
    __args_2: Ptr<LocalizedNumberFormatter>,
) -> unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>> {
    let p = rt::operator_new(size_of::<ICU4CPluralRulesBackend>()).cast::<ICU4CPluralRulesBackend>();
    rt::temp!(t, LocalizedNumberFormatter);
    p.construct(unique_ptr::new_move(__args), {
        construct_move_localized_number_formatter(t.p().raw(), __args_2.raw());
        t.live()
    });
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_instantiate_bytes_result_resolver(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
    module: Local<Value>,
) -> unique_ptr<InstantiateBytesResultResolver, default_delete<InstantiateBytesResultResolver>> {
    let p = rt::operator_new(size_of::<InstantiateBytesResultResolver>()).cast::<InstantiateBytesResultResolver>();
    p.construct(isolate, context, promise_resolver, module);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_parallel_clearing_job(
    collector: Ptr<MarkCompactCollector>,
) -> unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    let p = rt::operator_new(size_of::<ParallelClearingJob>()).cast::<ParallelClearingJob>();
    p.construct(collector);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_parallel_item(
    __args: Ptr<i8>,
    __args_2: Ptr<function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>>,
    __args_3: Ptr<ParallelItemList>,
) -> unique_ptr<ParallelItem, default_delete<ParallelItem>> {
    let p = rt::operator_new(size_of::<ParallelItem>()).cast::<ParallelItem>();
    rt::scoped!(
        function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
        t = function_5::new_move(__args_2)
    );
    rt::object!(ParallelItemList, t_2 = ParallelItemList::construct_move::<{ INLINE_SIZE_4 }, 32>(__args_3));
    p.construct(__args, t.p(), t_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_on_mutator_thread_for_global_handles_observer(
    cpp_heap: Ptr<cpp_heap::CppHeap>,
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<
    SweepingOnMutatorThreadForGlobalHandlesObserver,
    default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
> {
    let p = rt::operator_new(size_of::<SweepingOnMutatorThreadForGlobalHandlesObserver>())
        .cast::<SweepingOnMutatorThreadForGlobalHandlesObserver>();
    p.construct(cpp_heap, isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_activate_memory_reducer_task(
    heap: Ptr<Heap>,
) -> unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>> {
    let p = rt::operator_new(size_of::<ActivateMemoryReducerTask>()).cast::<ActivateMemoryReducerTask>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_aligned_cached_data(
    data: Ptr<u8>,
    length: i32,
) -> unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>> {
    let p = rt::operator_new(size_of::<AlignedCachedData>()).cast::<AlignedCachedData>();
    p.construct(data, length);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_state(
    heap: Ptr<Heap>,
    young: ArrayBufferList,
    old: ArrayBufferList,
    type_: ArrayBufferSweeperSweepingType,
    treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    trace_id: usize,
) -> unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>> {
    let p = rt::operator_new(size_of::<ArrayBufferSweeperSweepingState>()).cast::<ArrayBufferSweeperSweepingState>();
    p.construct(heap, young, old, type_, treat_all_young_as_promoted, trace_id);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_async_waiter_timeout_task(
    cancelable_task_manager: Ptr<CancelableTaskManager>,
    node: Ptr<FutexWaitListNode>,
) -> unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>> {
    let p = rt::operator_new(size_of::<AsyncWaiterTimeoutTask>()).cast::<AsyncWaiterTimeoutTask>();
    p.construct(cancelable_task_manager, node);
    unique_ptr::with_ptr(p)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: Ptr<ScriptStreamingData>,
    isolate: Ptr<isolate::Isolate>,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: Ptr<CompilationDetails>,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()).cast::<BackgroundCompileTask>();
    p.construct_with_streamed_data(
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_background_compile_task(
    __args: Ptr<isolate::Isolate>,
    __args_2: Handle_2<SharedFunctionInfo>,
    __args_3: Ptr<unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>>,
    __args_4: Ptr<Ptr<WorkerThreadRuntimeCallStats>>,
    __args_5: Ptr<Ptr<TimedHistogram>>,
    __args_6: Ptr<i32>,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()).cast::<BackgroundCompileTask>();
    p.construct(__args, __args_2, unique_ptr::new_move(__args_3), *__args_4, *__args_5, *__args_6);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_background_deserialize_task(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<unique_ptr<CachedData, default_delete<CachedData>>>,
) -> unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>> {
    let p = rt::operator_new(size_of::<BackgroundDeserializeTask>()).cast::<BackgroundDeserializeTask>();
    p.construct(__args, unique_ptr::new_move(__args_2));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_basic_block_profiler_data(
    n_blocks: usize,
) -> unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>> {
    let p = rt::operator_new(size_of::<BasicBlockProfilerData>()).cast::<BasicBlockProfilerData>();
    p.construct(n_blocks);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_buffered_character_stream(
    pos: usize,
    args: Ptr<u8>,
    args_2: usize,
    args_3: Ptr<AtomicBool>,
) -> UniquePtrBufferedCharacterStream {
    let p = rt::operator_new(size_of::<BufferedCharacterStream<SharedSourceStream<u8>>>())
        .cast::<BufferedCharacterStream<SharedSourceStream<u8>>>();
    p.construct(pos, args, args_2, args_3);
    UniquePtrBufferedCharacterStream::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_cancelable_task_manager()
-> unique_ptr<CancelableTaskManager, default_delete<CancelableTaskManager>> {
    let p = rt::operator_new(size_of::<CancelableTaskManager>()).cast::<CancelableTaskManager>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_address_map(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>> {
    let p = rt::operator_new(size_of::<CodeAddressMap>()).cast::<CodeAddressMap>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_name_buffer()
-> unique_ptr<CodeEventLoggerNameBuffer, default_delete<CodeEventLoggerNameBuffer>> {
    let p = rt::operator_new(size_of::<CodeEventLoggerNameBuffer>()).cast::<CodeEventLoggerNameBuffer>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_large_object_space(
    heap: Ptr<Heap>,
) -> unique_ptr<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<CodeLargeObjectSpace>()).cast::<CodeLargeObjectSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_space(heap: Ptr<Heap>) -> unique_ptr<CodeSpace, default_delete<CodeSpace>> {
    let p = Malloced::operator_new(size_of::<CodeSpace>()).cast::<CodeSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_task_state() -> unique_ptr<TaskState, default_delete<TaskState>> {
    let p = rt::operator_new(size_of::<TaskState>()).cast::<TaskState>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_concurrent_unified_heap_marking_visitor(
    p1: Ptr<HeapBase>,
    p2: Ptr<Heap>,
    p3: Ptr<ConcurrentMarkingState>,
    p4: CollectionType,
) -> unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>> {
    let p = rt::operator_new(size_of::<ConcurrentUnifiedHeapMarkingVisitor>())
        .cast::<ConcurrentUnifiedHeapMarkingVisitor>();
    p.construct(p1, p2, p3, p4);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_conservative_traced_handles_marking_visitor(
    p1: Ptr<Heap>,
    p2: Ptr<MarkingWorklistsLocal>,
    p3: CollectionType,
) -> unique_ptr<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>> {
    let p = rt::operator_new(size_of::<ConservativeTracedHandlesMarkingVisitor>())
        .cast::<ConservativeTracedHandlesMarkingVisitor>();
    p.construct(p1, p2, p3);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_cpp_heap(
    platform: Ptr<Platform>,
    custom_spaces: Ptr<VectorCustomSpaceBase>,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
    stack_start_marker: optional_3<StackStartMarker>,
    allocation_sampler: Ptr<AllocationSampler>,
) -> unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>> {
    let p = rt::operator_new(size_of::<cpp_heap::CppHeap>()).cast::<cpp_heap::CppHeap>();
    p.construct(platform, custom_spaces, marking_support, sweeping_support, stack_start_marker, allocation_sampler);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_metric_recorder_adapter(
    cpp_heap: Ptr<cpp_heap::CppHeap>,
) -> unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>> {
    let p = rt::operator_new(size_of::<MetricRecorderAdapter>()).cast::<MetricRecorderAdapter>();
    p.construct(cpp_heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_cpu_trace_mark_extension(
    fun_name: Ptr<i8>,
) -> unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>> {
    let p = rt::operator_new(size_of::<CpuTraceMarkExtension>()).cast::<CpuTraceMarkExtension>();
    p.construct(fun_name);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_debug_scope_iterator(
    isolate: Ptr<isolate::Isolate>,
    frame_inspector: Ptr<FrameInspector>,
) -> unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>> {
    let p = rt::operator_new(size_of::<DebugScopeIterator>()).cast::<DebugScopeIterator>();
    p.construct(isolate, frame_inspector);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_embedder_stack_state_scope(
    heap: Ptr<Heap>,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>> {
    let p = rt::operator_new(size_of::<EmbedderStackStateScope>()).cast::<EmbedderStackStateScope>();
    p.construct(heap, origin, stack_state);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_evacuator(heap: Ptr<Heap>) -> unique_ptr<Evacuator, default_delete<Evacuator>> {
    let p = Malloced::operator_new(size_of::<Evacuator>()).cast::<Evacuator>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_externalize_string_extension()
-> unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>> {
    let p = rt::operator_new(size_of::<ExternalizeStringExtension>()).cast::<ExternalizeStringExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_finalization_registry_cleanup_task(
    heap: Ptr<Heap>,
) -> unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>> {
    let p = rt::operator_new(size_of::<FinalizationRegistryCleanupTask>()).cast::<FinalizationRegistryCleanupTask>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_free_list(
    small_blocks_mode: SmallBlocksMode,
) -> unique_ptr<FreeList, default_delete<FreeList>> {
    let p = rt::operator_new(size_of::<FreeList>()).cast::<FreeList>();
    p.construct(small_blocks_mode);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_async_state(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<shared_ptr<TaskRunner>>,
    __args_3: Ptr<weak_ptr<BackingStore>>,
    __args_4: Ptr<Global<Promise>>,
    __args_5: Ptr<Global<Context>>,
) -> unique_ptr<AsyncState, default_delete<AsyncState>> {
    let p = rt::operator_new(size_of::<AsyncState>()).cast::<AsyncState>();
    let a = shared_ptr::new_move(__args_2);
    let a_2 = weak_ptr::new_move(__args_3);
    rt::object!(t = Global::<Promise>::construct_move(__args_4));
    rt::object!(t_2 = Global::<Context>::construct_move(__args_5));
    p.construct(__args, a, a_2, t, t_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_gc_extension(fun_name: Ptr<i8>) -> unique_ptr<GCExtension, default_delete<GCExtension>> {
    let p = rt::operator_new(size_of::<GCExtension>()).cast::<GCExtension>();
    p.construct(fun_name);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_global_safepoint(
    group: Ptr<IsolateGroup>,
) -> unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>> {
    let p = rt::operator_new(size_of::<GlobalSafepoint>()).cast::<GlobalSafepoint>();
    p.construct(group);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_global_safepoint_interrupt_task(
    heap: Ptr<Heap>,
) -> unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>> {
    let p = rt::operator_new(size_of::<GlobalSafepointInterruptTask>()).cast::<GlobalSafepointInterruptTask>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_allocation_tracker_for_debugging(
    heap: Ptr<Heap>,
) -> unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>> {
    let p = rt::operator_new(size_of::<AllocationTrackerForDebugging>()).cast::<AllocationTrackerForDebugging>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_heap_profiler(heap: Ptr<Heap>) -> unique_ptr<HeapProfiler, default_delete<HeapProfiler>> {
    let p = rt::operator_new(size_of::<HeapProfiler>()).cast::<HeapProfiler>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_heartbeat_task(
    isolate: Ptr<isolate::Isolate>,
    mb: Ptr<MemoryBalancer>,
) -> unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>> {
    let p = rt::operator_new(size_of::<HeartbeatTask>()).cast::<HeartbeatTask>();
    p.construct(isolate, mb);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_job(
    heap: Ptr<Heap>,
) -> unique_ptr<IncrementalMarkingJob, default_delete<IncrementalMarkingJob>> {
    let p = rt::operator_new(size_of::<IncrementalMarkingJob>()).cast::<IncrementalMarkingJob>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_job_task(
    isolate: Ptr<isolate::Isolate>,
    job: Ptr<IncrementalMarkingJob>,
    stack_state: EmbedderStackState,
) -> unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>> {
    let p = rt::operator_new(size_of::<IncrementalMarkingJobTask>()).cast::<IncrementalMarkingJobTask>();
    p.construct(isolate, job, stack_state);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_isolate_safepoint(
    heap: Ptr<Heap>,
) -> unique_ptr<IsolateSafepoint, default_delete<IsolateSafepoint>> {
    let p = rt::operator_new(size_of::<IsolateSafepoint>()).cast::<IsolateSafepoint>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: Ptr<isolate::Isolate>,
    code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
) -> unique_ptr<JitLogger, default_delete<JitLogger>> {
    let p = rt::operator_new(size_of::<JitLogger>()).cast::<JitLogger>();
    p.construct(isolate, code_event_handler);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_lazy_compile_dispatcher(
    isolate: Ptr<isolate::Isolate>,
    platform: Ptr<Platform>,
    max_stack_size: usize,
) -> unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>> {
    let p = rt::operator_new(size_of::<LazyCompileDispatcher>()).cast::<LazyCompileDispatcher>();
    p.construct(isolate, platform, max_stack_size);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_limit_based_memory_reducer(
    heap: Ptr<Heap>,
) -> unique_ptr<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>> {
    let p = rt::operator_new(size_of::<LimitBasedMemoryReducer>()).cast::<LimitBasedMemoryReducer>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_timer_task_limit_based_memory_reducer(
    memory_reducer: Ptr<LimitBasedMemoryReducer>,
) -> unique_ptr<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>> {
    let p = rt::operator_new(size_of::<LimitBasedMemoryReducerTimerTask>()).cast::<LimitBasedMemoryReducerTimerTask>();
    p.construct(memory_reducer);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_log_file(
    __args: Ptr<V8FileLogger>,
    __args_2: Ptr<string>,
) -> unique_ptr<LogFile, default_delete<LogFile>> {
    let p = rt::operator_new(size_of::<LogFile>()).cast::<LogFile>();
    rt::scoped!(string, t = string::new_move(__args_2));
    p.construct(__args, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_low_level_logger(
    isolate: Ptr<isolate::Isolate>,
    name: Ptr<i8>,
) -> unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>> {
    let p = rt::operator_new(size_of::<LowLevelLogger>()).cast::<LowLevelLogger>();
    p.construct(isolate, name);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_main_marking_visitor(
    local_marking_worklists: Ptr<MarkingWorklistsLocal>,
    local_weak_objects: Ptr<WeakObjectsLocal>,
    heap: Ptr<Heap>,
    mark_compact_epoch: u32,
    code_flush_mode: EnumSet<CodeFlushMode>,
    should_keep_ages_unchanged: bool,
    code_flushing_increase: u16,
) -> unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>> {
    let p = rt::operator_new(size_of::<MainMarkingVisitor>()).cast::<MainMarkingVisitor>();
    p.construct(
        local_marking_worklists,
        local_weak_objects,
        heap,
        mark_compact_epoch,
        code_flush_mode,
        should_keep_ages_unchanged,
        code_flushing_increase,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_marking_barrier(
    p1: Ptr<LocalHeap>,
) -> unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>> {
    let p = rt::operator_new(size_of::<MarkingBarrier>()).cast::<MarkingBarrier>();
    p.construct(p1);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_marking_worklists() -> unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>> {
    let p = rt::operator_new(size_of::<MarkingWorklists>()).cast::<MarkingWorklists>();
    *p.m() = rt::zeroed!(MarkingWorklists);
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_marking_worklists_local(
    __args: Ptr<MarkingWorklists>,
    __args_2: Ptr<unique_ptr<CppMarkingState, default_delete<CppMarkingState>>>,
) -> unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>> {
    let p = rt::operator_new(size_of::<MarkingWorklistsLocal>()).cast::<MarkingWorklistsLocal>();
    p.construct(__args, unique_ptr::new_move(__args_2));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_measure_memory_delegate(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    promise: Local<PromiseResolver>,
    mode: MeasureMemoryMode,
) -> unique_ptr<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>> {
    let p = rt::operator_new(size_of::<memory_measurement::MeasureMemoryDelegate>())
        .cast::<memory_measurement::MeasureMemoryDelegate>();
    p.construct(isolate, context, promise, mode);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_memory_pool(
    p1: Ptr<IsolateGroup>,
    p2: MemoryPoolConfig,
) -> unique_ptr<MemoryPool, default_delete<MemoryPool>> {
    let p = rt::operator_new(size_of::<MemoryPool>()).cast::<MemoryPool>();
    p.construct(p1, p2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_prepare_pages_task(
    pool: Ptr<MemoryPool>,
    count: usize,
) -> unique_ptr<PreparePagesTask, default_delete<PreparePagesTask>> {
    let p = rt::operator_new(size_of::<PreparePagesTask>()).cast::<PreparePagesTask>();
    p.construct(pool, count);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_release_pooled_chunks_task(
    config: MemoryPoolConfig,
    isolate: Ptr<isolate::Isolate>,
    pool: Ptr<MemoryPool>,
    release_epoch: usize,
) -> unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>> {
    let p = rt::operator_new(size_of::<ReleasePooledChunksTask>()).cast::<ReleasePooledChunksTask>();
    p.construct(config, isolate, pool, release_epoch);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_memory_pressure_interrupt_task(
    heap: Ptr<Heap>,
) -> unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>> {
    let p = rt::operator_new(size_of::<MemoryPressureInterruptTask>()).cast::<MemoryPressureInterruptTask>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_memory_reducer(heap: Ptr<Heap>) -> unique_ptr<MemoryReducer, default_delete<MemoryReducer>> {
    let p = rt::operator_new(size_of::<MemoryReducer>()).cast::<MemoryReducer>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_timer_task_memory_reducer(
    memory_reducer: Ptr<MemoryReducer>,
) -> unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>> {
    let p = rt::operator_new(size_of::<MemoryReducerTimerTask>()).cast::<MemoryReducerTimerTask>();
    p.construct(memory_reducer);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_heap_growing(
    stats_collector: Ptr<StatsCollector>,
) -> unique_ptr<MinorGCHeapGrowing, default_delete<MinorGCHeapGrowing>> {
    let p = rt::operator_new(size_of::<MinorGCHeapGrowing>()).cast::<MinorGCHeapGrowing>();
    p.construct(stats_collector);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_job_task(
    isolate: Ptr<isolate::Isolate>,
    job: Ptr<MinorGCJob>,
) -> unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>> {
    let p = rt::operator_new(size_of::<MinorGCJobTask>()).cast::<MinorGCJobTask>();
    p.construct(isolate, job);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_new_large_object_space(
    heap: Ptr<Heap>,
    capacity: usize,
) -> unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<NewLargeObjectSpace>()).cast::<NewLargeObjectSpace>();
    p.construct(heap, capacity);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_old_large_object_space(
    heap: Ptr<Heap>,
) -> unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<OldLargeObjectSpace>()).cast::<OldLargeObjectSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_old_space(heap: Ptr<Heap>) -> unique_ptr<OldSpace, default_delete<OldSpace>> {
    let p = Malloced::operator_new(size_of::<OldSpace>()).cast::<OldSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_on_heap_consumed_preparse_data(
    isolate: Ptr<LocalIsolate>,
    data: Handle_2<PreparseData>,
) -> unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>> {
    let p = rt::operator_new(size_of::<OnHeapConsumedPreparseData>()).cast::<OnHeapConsumedPreparseData>();
    p.construct(isolate, data);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_optimizing_compile_task_executor()
-> unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>> {
    let p = rt::operator_new(size_of::<OptimizingCompileTaskExecutor>()).cast::<OptimizingCompileTaskExecutor>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_page_evacuation_job(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<MarkCompactCollector>,
    __args_3: Ptr<VectorEvacuator>,
    __args_4: Ptr<VectorParallelWorkItem>,
) -> unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    let p = rt::operator_new(size_of::<PageEvacuationJob>()).cast::<PageEvacuationJob>();
    rt::scoped!(VectorParallelWorkItem, t = VectorParallelWorkItem::new_move(__args_4));
    p.construct(__args, __args_2, __args_3, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_paged_new_space(
    heap: Ptr<Heap>,
    initial_capacity: usize,
    min_capacity: usize,
    max_capacity: usize,
) -> unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>> {
    let p = Malloced::operator_new(size_of::<PagedNewSpace>()).cast::<PagedNewSpace>();
    p.construct(heap, initial_capacity, min_capacity, max_capacity);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_parallel_preparser_worker(
    owner: Ptr<ParallelPreparser>,
    result_zone: Ptr<Zone>,
) -> unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>> {
    let p = rt::operator_new(size_of::<ParallelPreparserWorker>()).cast::<ParallelPreparserWorker>();
    p.construct(owner, result_zone);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_perf_basic_logger(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>> {
    let p = rt::operator_new(size_of::<PerfBasicLogger>()).cast::<PerfBasicLogger>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_perf_jit_logger(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>> {
    let p = rt::operator_new(size_of::<PerfJitLogger>()).cast::<PerfJitLogger>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_persistent_handles(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
    let p = rt::operator_new(size_of::<PersistentHandles>()).cast::<PersistentHandles>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_pointers_updating_job(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<MarkCompactCollector>,
    __args_3: Ptr<VectorUpdatingItem>,
) -> unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    let p = rt::operator_new(size_of::<PointersUpdatingJob>()).cast::<PointersUpdatingJob>();
    rt::scoped!(VectorUpdatingItem, t = VectorUpdatingItem::new_move(__args_3));
    p.construct(__args, __args_2, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_profiler(isolate: Ptr<isolate::Isolate>) -> unique_ptr<Profiler, default_delete<Profiler>> {
    let p = rt::operator_new(size_of::<Profiler>()).cast::<Profiler>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_read_only_artifacts() -> unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>> {
    let p = rt::operator_new(size_of::<ReadOnlyArtifacts>()).cast::<ReadOnlyArtifacts>();
    *p.m() = rt::zeroed!(ReadOnlyArtifacts);
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_resolve_async_waiter_promises_task(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>> {
    let p = rt::operator_new(size_of::<ResolveAsyncWaiterPromisesTask>()).cast::<ResolveAsyncWaiterPromisesTask>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_safepoint_scope(
    initiator: Ptr<isolate::Isolate>,
    kind: SafepointKind,
) -> unique_ptr<SafepointScope, default_delete<SafepointScope>> {
    let p = rt::operator_new(size_of::<SafepointScope>()).cast::<SafepointScope>();
    p.construct(initiator, kind);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_allocation_node(
    parent: Ptr<AllocationNode>,
    name: Ptr<i8>,
    script_id: i32,
    start_position: i32,
    id: u32,
) -> unique_ptr<AllocationNode, default_delete<AllocationNode>> {
    let p = rt::operator_new(size_of::<AllocationNode>()).cast::<AllocationNode>();
    p.construct(parent, name, script_id, start_position, id);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_sampling_thread(
    sampler: Ptr<Sampler>,
    interval_microseconds: i32,
) -> unique_ptr<SamplingThread, default_delete<SamplingThread>> {
    let p = rt::operator_new(size_of::<SamplingThread>()).cast::<SamplingThread>();
    p.construct(sampler, interval_microseconds);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_scavenger(
    heap: Ptr<Heap>,
    is_logging: bool,
    empty_chunks: Ptr<Worklist<Ptr<MutablePage>, 64>>,
    copied_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    promoted_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    ephemeron_table_list: Ptr<Worklist<Tagged<EphemeronHashTable>, 128>>,
    js_weak_refs_list: Ptr<Worklist<Tagged<JSWeakRef>, 64>>,
    weak_cells_list: Ptr<Worklist<Tagged<WeakCell>, 64>>,
    should_handle_weak_objects_weakly: bool,
    promote_all_young_objects: bool,
) -> unique_ptr<Scavenger, default_delete<Scavenger>> {
    let p = rt::operator_new(size_of::<Scavenger>()).cast::<Scavenger>();
    p.construct(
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
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_job_task(
    heap: Ptr<Heap>,
    pinned_objects: Ptr<PinnedObjects>,
) -> unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    let p = rt::operator_new(size_of::<QuarantinedPageSweeperJobTask>()).cast::<QuarantinedPageSweeperJobTask>();
    p.construct(heap, pinned_objects);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_scavenger_job_task(
    __args: Ptr<Heap>,
    __args_2: Ptr<VectorScavenger>,
    __args_3: Ptr<VectorParallelWorkItem>,
    __args_4: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    __args_5: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    __args_6: Ptr<atomic<usize, __atomic_base<usize>>>,
) -> unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
    let p = rt::operator_new(size_of::<ScavengerJobTask>()).cast::<ScavengerJobTask>();
    rt::scoped!(VectorParallelWorkItem, t = VectorParallelWorkItem::new_move(__args_3));
    p.construct(__args, __args_2, t.p(), __args_4, __args_5, __args_6);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_semi_space_new_space(
    heap: Ptr<Heap>,
    initial_semispace_capacity: usize,
    min_semispace_capacity_: usize,
    max_semispace_capacity: usize,
) -> unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>> {
    let p = Malloced::operator_new(size_of::<SemiSpaceNewSpace>()).cast::<SemiSpaceNewSpace>();
    p.construct(heap, initial_semispace_capacity, min_semispace_capacity_, max_semispace_capacity);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_large_object_space(
    heap: Ptr<Heap>,
) -> unique_ptr<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<SharedLargeObjectSpace>()).cast::<SharedLargeObjectSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_object_conveyor_handles(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<SharedObjectConveyorHandles, default_delete<SharedObjectConveyorHandles>> {
    let p = rt::operator_new(size_of::<SharedObjectConveyorHandles>()).cast::<SharedObjectConveyorHandles>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_read_only_space(
    heap: Ptr<Heap>,
    artifacts: Ptr<ReadOnlyArtifacts>,
) -> unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>> {
    let p = Malloced::operator_new(size_of::<SharedReadOnlySpace>()).cast::<SharedReadOnlySpace>();
    p.construct_with_artifacts(heap, artifacts);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_space(heap: Ptr<Heap>) -> unique_ptr<SharedSpace, default_delete<SharedSpace>> {
    let p = Malloced::operator_new(size_of::<SharedSpace>()).cast::<SharedSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_trusted_large_object_space(
    heap: Ptr<Heap>,
) -> unique_ptr<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<SharedTrustedLargeObjectSpace>()).cast::<SharedTrustedLargeObjectSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_shared_trusted_space(
    heap: Ptr<Heap>,
) -> unique_ptr<SharedTrustedSpace, default_delete<SharedTrustedSpace>> {
    let p = Malloced::operator_new(size_of::<SharedTrustedSpace>()).cast::<SharedTrustedSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_statistics_extension() -> unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>>
{
    let p = rt::operator_new(size_of::<StatisticsExtension>()).cast::<StatisticsExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_sticky_space(p1: Ptr<Heap>) -> unique_ptr<StickySpace, default_delete<StickySpace>> {
    let p = Malloced::operator_new(size_of::<StickySpace>()).cast::<StickySpace>();
    p.construct(p1);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_stress_concurrent_allocation_task(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>> {
    let p = rt::operator_new(size_of::<StressConcurrentAllocationTask>()).cast::<StressConcurrentAllocationTask>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_string_forwarding_table(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>> {
    let p = rt::operator_new(size_of::<StringForwardingTable>()).cast::<StringForwardingTable>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_block_vector(capacity: usize) -> unique_ptr<BlockVector, default_delete<BlockVector>> {
    let p = rt::operator_new(size_of::<BlockVector>()).cast::<BlockVector>();
    p.construct(capacity);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_string_table(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<StringTable, default_delete<StringTable>> {
    let p = rt::operator_new(size_of::<StringTable>()).cast::<StringTable>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_symbolizer(
    instruction_stream_map: Ptr<InstructionStreamMap>,
) -> unique_ptr<Symbolizer, default_delete<Symbolizer>> {
    let p = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    p.construct(instruction_stream_map);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_task_on_context_dispose(
    isolate: Ptr<isolate::Isolate>,
    stack_state: EmbedderStackState,
    id: usize,
    gc_count: GCEpoch,
) -> unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>> {
    let p = rt::operator_new(size_of::<TaskOnContextDispose>()).cast::<TaskOnContextDispose>();
    p.construct(isolate, stack_state, id, gc_count);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_ticker(
    isolate: Ptr<isolate::Isolate>,
    interval_microseconds: i32,
) -> unique_ptr<Ticker, default_delete<Ticker>> {
    let p = rt::operator_new(size_of::<Ticker>()).cast::<Ticker>();
    p.construct(isolate, interval_microseconds);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_trigger_failure_extension()
-> unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>> {
    let p = rt::operator_new(size_of::<TriggerFailureExtension>()).cast::<TriggerFailureExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_trusted_large_object_space(
    heap: Ptr<Heap>,
) -> unique_ptr<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<TrustedLargeObjectSpace>()).cast::<TrustedLargeObjectSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_trusted_space(heap: Ptr<Heap>) -> unique_ptr<TrustedSpace, default_delete<TrustedSpace>> {
    let p = Malloced::operator_new(size_of::<TrustedSpace>()).cast::<TrustedSpace>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_unbuffered_character_stream(
    pos: usize,
    args: Ptr<u16>,
    args_2: usize,
    args_3: Ptr<AtomicBool>,
) -> UniquePtrUnbufferedCharacterStream {
    let p = rt::operator_new(size_of::<UnbufferedCharacterStream<SharedSourceStream<u16>>>())
        .cast::<UnbufferedCharacterStream<SharedSourceStream<u16>>>();
    p.construct(pos, args, args_2, args_3);
    UniquePtrUnbufferedCharacterStream::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_unified_heap_marker(
    __args: Ptr<Heap>,
    __args_2: Ptr<HeapBase>,
    __args_3: shared_ptr<IncrementalMarkingSchedule>,
    __args_4: Ptr<Ptr<platform::Platform>>,
    __args_5: Ptr<MarkingConfig>,
) -> unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>> {
    let p = rt::operator_new(size_of::<UnifiedHeapMarker>()).cast::<UnifiedHeapMarker>();
    p.construct(__args, __args_2, shared_ptr::new_copy(__args_3), *__args_4, *__args_5);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_unreachable_objects_filter(
    heap: Ptr<Heap>,
) -> unique_ptr<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>> {
    let p = rt::operator_new(size_of::<UnreachableObjectsFilter>()).cast::<UnreachableObjectsFilter>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_weak_objects_local(
    weak_objects: Ptr<WeakObjects>,
) -> unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>> {
    let p = rt::operator_new(size_of::<WeakObjectsLocal>()).cast::<WeakObjectsLocal>();
    p.construct(weak_objects);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_young_generation_marking_visitor(heap: Ptr<Heap>) -> UniquePtrYoungGenerationMarkingVisitor {
    let p = rt::operator_new(size_of::<
        YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    >())
    .cast::<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>();
    p.construct_from_parallel(heap);
    UniquePtrYoungGenerationMarkingVisitor::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_young_generation_remembered_sets_marking_worklist(
    heap: Ptr<Heap>,
) -> unique_ptr<
    YoungGenerationRememberedSetsMarkingWorklist,
    default_delete<YoungGenerationRememberedSetsMarkingWorklist>,
> {
    let p = rt::operator_new(size_of::<YoungGenerationRememberedSetsMarkingWorklist>())
        .cast::<YoungGenerationRememberedSetsMarkingWorklist>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_young_pending_allocations(
    heap: Ptr<Heap>,
) -> unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>> {
    let p = rt::operator_new(size_of::<YoungPendingAllocations>()).cast::<YoungPendingAllocations>();
    p.construct(heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_zone(
    allocator: Ptr<AccountingAllocator>,
    name: Ptr<i8>,
) -> unique_ptr<Zone, default_delete<Zone>> {
    let p = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
    p.construct(allocator, name);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_zone_consumed_preparse_data(
    zone: Ptr<Zone>,
    data: Ptr<ZonePreparseData>,
) -> unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>> {
    let p = rt::operator_new(size_of::<ZoneConsumedPreparseData>()).cast::<ZoneConsumedPreparseData>();
    p.construct(zone, data);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_offset_iterator(
    mapping_table: Handle_2<TrustedByteArray>,
    bytecodes: Handle_2<BytecodeArray>,
) -> unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>> {
    let p = rt::operator_new(size_of::<BytecodeOffsetIterator>()).cast::<BytecodeOffsetIterator>();
    p.construct(mapping_table, bytecodes);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_concurrent_baseline_compiler(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>> {
    let p = rt::operator_new(size_of::<ConcurrentBaselineCompiler>()).cast::<ConcurrentBaselineCompiler>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_assembler_exception_handler_label(
    assembler: Ptr<CodeAssembler>,
    type_: CodeAssemblerLabelType,
) -> unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>> {
    let p =
        rt::operator_new(size_of::<CodeAssemblerExceptionHandlerLabel>()).cast::<CodeAssemblerExceptionHandlerLabel>();
    p.construct(assembler, type_);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_code_assembler_turboshaft_compilation_job(
    __args: Ptr<isolate::Isolate>,
    __args_2: Builtin,
    __args_3: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
    __args_4: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
    __args_5: Ptr<AssemblerOptions>,
    __args_6: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
    __args_7: Ptr<CodeKind>,
    __args_8: Ptr<Ptr<i8>>,
    __args_9: Ptr<Ptr<rt::c_void>>,
    __args_10: Ptr<i32>,
) -> unique_ptr<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>> {
    let p = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        .cast::<CodeAssemblerTurboshaftCompilationJob>();
    rt::scoped!(function<*const __policy_storage, *mut CodeAssemblerState>, t = function::new_copy(__args_3));
    rt::scoped!(
        function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
        t_2 = function_5::new_copy(__args_4)
    );
    rt::scoped!(function_2<*mut Zone, *mut CallDescriptor>, t_3 = function_2::new_copy(__args_6));
    p.construct(__args, __args_2, t.p(), t_2.p(), __args_5, t_3.p(), *__args_7, *__args_8, Ptr::null(), *__args_10);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_generator(
    codegen_zone: Ptr<Zone>,
    frame: Ptr<Frame>,
    linkage: Ptr<Linkage>,
    instructions: Ptr<InstructionSequence>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<isolate::Isolate>,
    osr_helper: optional_3<OsrHelper>,
    start_source_position: i32,
    jump_opt: Ptr<JumpOptimizationInfo>,
    options: Ptr<AssemblerOptions>,
    builtin: Builtin,
    max_unoptimized_frame_height: usize,
    max_pushed_argument_count: usize,
    debug_name: Ptr<i8>,
) -> unique_ptr<CodeGenerator, default_delete<CodeGenerator>> {
    let p = rt::operator_new(size_of::<CodeGenerator>()).cast::<CodeGenerator>();
    p.construct(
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
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_pipeline_compilation_job(
    isolate: Ptr<isolate::Isolate>,
    shared_info: Handle_2<SharedFunctionInfo>,
    function: Handle_2<JSFunction>,
    osr_offset: BytecodeOffset,
    code_kind: CodeKind,
) -> unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>> {
    let p = rt::operator_new(size_of::<PipelineCompilationJob>()).cast::<PipelineCompilationJob>();
    p.construct(isolate, shared_info, function, osr_offset, code_kind);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_turbofan_pipeline_statistics(
    __args: Ptr<OptimizedCompilationInfo>,
    __args_2: Ptr<shared_ptr<CompilationStatistics>>,
    __args_3: Ptr<Ptr<ZoneStats>>,
) -> unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>> {
    let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
    p.construct(__args, shared_ptr::new_move(__args_2), *__args_3);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_turboshaft_assembler_builtin_compilation_job(
    __args: Ptr<isolate::Isolate>,
    __args_2: Builtin,
    __args_3: Ptr<function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>>,
    __args_4: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
    __args_5: Ptr<AssemblerOptions>,
    __args_6: Ptr<NewBytecodeHandlerCompilationJobTSAClosure>,
    __args_7: Ptr<CodeKind>,
    __args_8: Ptr<Ptr<i8>>,
    __args_9: Ptr<BytecodeHandlerData>,
    __args_10: Ptr<Ptr<ProfileDataFromFile>>,
    __args_11: Ptr<i32>,
) -> unique_ptr<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>> {
    let p = rt::operator_new(size_of::<TurboshaftAssemblerBuiltinCompilationJob>())
        .cast::<TurboshaftAssemblerBuiltinCompilationJob>();
    rt::scoped!(
        function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>,
        t = function_9::new_copy(__args_3)
    );
    rt::scoped!(
        function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
        t_3 = function_5::new_copy(__args_4)
    );
    rt::object!(
        function_2<*mut Zone, *mut CallDescriptor>,
        t_2 = function_2::<*mut Zone, *mut CallDescriptor>::construct_2::<NewBytecodeHandlerCompilationJobTSAClosure>(
            *__args_6
        )
    );
    p.construct(
        __args,
        __args_2,
        t.p(),
        t_3.p(),
        __args_5,
        t_2,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
        *__args_11,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_wasm_turboshaft_wrapper_compilation_job(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<CanonicalSig>,
    __args_3: WrapperCompilationInfo,
    __args_4: Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>,
    __args_5: Ptr<AssemblerOptions>,
) -> unique_ptr<WasmTurboshaftWrapperCompilationJob, default_delete<WasmTurboshaftWrapperCompilationJob>> {
    let p = rt::operator_new(size_of::<WasmTurboshaftWrapperCompilationJob>())
        .cast::<WasmTurboshaftWrapperCompilationJob>();
    p.construct(__args, __args_2, __args_3, UniquePtrArray::new_move(__args_4), __args_5);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_interpreter_compilation_job(
    parse_info: Ptr<ParseInfo>,
    literal: Ptr<FunctionLiteral>,
    script: Handle_2<script::Script>,
    allocator: Ptr<AccountingAllocator>,
    eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
    local_isolate: Ptr<LocalIsolate>,
) -> unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>> {
    let p = rt::operator_new(size_of::<InterpreterCompilationJob>()).cast::<InterpreterCompilationJob>();
    p.construct(parse_info, literal, script, allocator, eager_inner_literals, local_isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_prototype_assignments(
    __args: Ptr<variables::Variable>,
    __args_2: HoleCheckMode,
    __args_3: Ptr<ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>>,
) -> unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>> {
    let p = rt::operator_new(size_of::<PrototypeAssignments>()).cast::<PrototypeAssignments>();
    p.m().var = __args;
    p.m().hole_check_mode = __args_2;
    p.properties.construct_move(__args_3);
    p.m().duplicates = FlatHashSetAstRawString::new();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_maglev_code_generator(
    isolate: Ptr<LocalIsolate>,
    compilation_info: Ptr<MaglevCompilationInfo>,
    graph: Ptr<maglev_graph::Graph>,
) -> unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>> {
    let p = rt::operator_new(size_of::<MaglevCodeGenerator>()).cast::<MaglevCodeGenerator>();
    p.construct(isolate, compilation_info, graph);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_sequence_node(
    bytecode: optional_2<Bytecode>,
) -> unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>> {
    let p = rt::operator_new(size_of::<BytecodeSequenceNode>()).cast::<BytecodeSequenceNode>();
    p.construct(bytecode);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_background_compile_job(
    __args: weak_ptr<NativeModule>,
    __args_2: Ptr<CompilationPhase>,
    __args_3: Ptr<Ptr<IsolateGroup>>,
) -> unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<BackgroundCompileJob>()).cast::<BackgroundCompileJob>(),
        BackgroundCompileJob::new(weak_ptr::new_copy(__args), *__args_2, *__args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_call_more_functions_can_be_serialized_callback(
    __args: shared_ptr<NativeModule>,
    __args_2: Ptr<function<*const __policy_storage, *const shared_ptr<NativeModule>>>,
) -> unique_ptr<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>> {
    let p = rt::operator_new(size_of::<CallMoreFunctionsCanBeSerializedCallback>())
        .cast::<CallMoreFunctionsCanBeSerializedCallback>();
    let a = weak_ptr::from_shared_ptr(__args);
    rt::scoped!(function<*const __policy_storage, *const shared_ptr<NativeModule>>, t = function::new_move(__args_2));
    p.construct(a, t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_clear_weak_script_handle_task(
    __args: Ptr<isolate::Isolate>,
    __args_2: Ptr<unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>>,
) -> unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>> {
    let p = rt::operator_new(size_of::<ClearWeakScriptHandleTask>()).cast::<ClearWeakScriptHandleTask>();
    p.construct(__args, unique_ptr::new_move(__args_2));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_queue_impl(next_steal_task_id: i32) -> unique_ptr<QueueImpl, default_delete<QueueImpl>> {
    let p = rt::operator_new(size_of::<QueueImpl>()).cast::<QueueImpl>();
    p.construct(next_steal_task_id);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_debug_side_table_builder()
-> unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>> {
    let p = rt::operator_new(size_of::<DebugSideTableBuilder>()).cast::<DebugSideTableBuilder>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_validate_functions_task(
    wire_bytes: Vector<u8>,
    module: Ptr<WasmModule>,
    enabled_features: WasmEnabledFeatures,
    error_out: Ptr<WasmError>,
    detected_features: Ptr<AtomicWasmDetectedFeatures>,
) -> unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    let p = rt::operator_new(size_of::<ValidateFunctionsTask>()).cast::<ValidateFunctionsTask>();
    p.construct(wire_bytes, module, enabled_features, error_out, detected_features);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_wasm_gc_foreground_task(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>> {
    let p = rt::operator_new(size_of::<WasmGCForegroundTask>()).cast::<WasmGCForegroundTask>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_compile_task(
    job: Ptr<AsyncCompileJob>,
    on_foreground: bool,
) -> unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>> {
    let p = rt::operator_new(size_of::<AsyncCompileJobCompileTask>()).cast::<AsyncCompileJobCompileTask>();
    p.construct(job, on_foreground);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_async_streaming_processor(
    job: Ptr<AsyncCompileJob>,
) -> unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>> {
    let p = rt::operator_new(size_of::<AsyncStreamingProcessor>()).cast::<AsyncStreamingProcessor>();
    p.construct(job);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_debug_info(p1: Ptr<NativeModule>) -> unique_ptr<DebugInfo, default_delete<DebugInfo>> {
    let p = rt::operator_new(size_of::<DebugInfo>()).cast::<DebugInfo>();
    p.construct(p1);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_debug_info_impl(
    native_module: Ptr<NativeModule>,
) -> unique_ptr<DebugInfoImpl, default_delete<DebugInfoImpl>> {
    let p = rt::operator_new(size_of::<DebugInfoImpl>()).cast::<DebugInfoImpl>();
    p.construct(native_module);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_deserialize_code_task(
    deserializer: Ptr<NativeModuleDeserializer>,
    reloc_queue: Ptr<DeserializationQueue>,
) -> unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    let p = rt::operator_new(size_of::<DeserializeCodeTask>()).cast::<DeserializeCodeTask>();
    p.construct(deserializer, reloc_queue);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_module_decoder_impl(
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    detected_features: Ptr<WasmDetectedFeatures>,
    tracer: Ptr<ITracer>,
) -> unique_ptr<ModuleDecoderImpl, default_delete<ModuleDecoderImpl>> {
    let p = rt::operator_new(size_of::<ModuleDecoderImpl>()).cast::<ModuleDecoderImpl>();
    p.construct(enabled_features, wire_bytes, detected_features, tracer);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_names_provider(
    module: Ptr<WasmModule>,
    wire_bytes: Vector<u8>,
) -> unique_ptr<NamesProvider, default_delete<NamesProvider>> {
    let p = rt::operator_new(size_of::<NamesProvider>()).cast::<NamesProvider>();
    p.construct(module, wire_bytes);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_offsets_provider() -> unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>> {
    let p = rt::operator_new(size_of::<OffsetsProvider>()).cast::<OffsetsProvider>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_profile_information(
    __args: Ptr<vector<u32, allocator<u32>>>,
    __args_2: Ptr<vector<u32, allocator<u32>>>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<ProfileInformation>()).cast::<ProfileInformation>(),
        ProfileInformation::new(
            Ptr::to(&mut rt::scoped(vector::new_move(__args)).0),
            Ptr::to(&mut rt::scoped(vector::new_move(__args_2)).0),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_streaming_decoder(
    __args: Ptr<unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>>,
) -> unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>> {
    let p = rt::operator_new(size_of::<StreamingDecoder>()).cast::<StreamingDecoder>();
    p.construct(unique_ptr::new_move(__args));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_decode_function_length(
    section_buffer: Ptr<SectionBuffer>,
    buffer_offset: usize,
    num_remaining_functions: usize,
) -> unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>> {
    let p = rt::operator_new(size_of::<DecodeFunctionLength>()).cast::<DecodeFunctionLength>();
    p.construct(section_buffer, buffer_offset, num_remaining_functions);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_isolate_info(
    isolate: Ptr<isolate::Isolate>,
    log_code: bool,
) -> unique_ptr<IsolateInfo, default_delete<IsolateInfo>> {
    let p = rt::operator_new(size_of::<IsolateInfo>()).cast::<IsolateInfo>();
    p.construct(isolate, log_code);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_log_codes_task(
    isolate: Ptr<isolate::Isolate>,
) -> unique_ptr<LogCodesTask, default_delete<LogCodesTask>> {
    let p = rt::operator_new(size_of::<LogCodesTask>()).cast::<LogCodesTask>();
    p.construct(isolate);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_native_module_info(
    __args: shared_ptr<NativeModule>,
) -> unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<NativeModuleInfo>()).cast::<NativeModuleInfo>(),
        NativeModuleInfo::new(weak_ptr::from_shared_ptr(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_wasm_function_coverage_data(
    code_ranges: Vector<WasmCodeRange>,
) -> unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>> {
    let p = rt::operator_new(size_of::<WasmFunctionCoverageData>()).cast::<WasmFunctionCoverageData>();
    p.construct(code_ranges);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_wasm_module_source_map(
    v8_isolate: Ptr<Isolate>,
    src_map_str: Local<v8_primitive::String>,
) -> unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>> {
    let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
    p.construct(v8_isolate, src_map_str);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_default_job_handle(
    __args: Ptr<shared_ptr<DefaultJobState>>,
) -> unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>> {
    let p = rt::operator_new(size_of::<DefaultJobHandle>()).cast::<DefaultJobHandle>();
    p.construct(shared_ptr::new_move(__args));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_default_job_worker(
    __args: shared_ptr<DefaultJobState>,
    __args_2: Ptr<Ptr<JobTask>>,
) -> unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<DefaultJobWorker>()).cast::<DefaultJobWorker>(),
        DefaultJobWorker::new(weak_ptr::from_shared_ptr(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_default_platform_ref(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: Ptr<unique_ptr<TracingController, default_delete<TracingController>>>,
    __args_4: Ptr<PriorityMode>,
) -> unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    let p = rt::operator_new(size_of::<DefaultPlatform>()).cast::<DefaultPlatform>();
    p.construct(__args, __args_2, unique_ptr::new_move(__args_3), *__args_4);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_default_platform(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: Ptr<unique_ptr<TracingController, default_delete<TracingController>>>,
) -> unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    let p = rt::operator_new(size_of::<DefaultPlatform>()).cast::<DefaultPlatform>();
    p.construct(__args, __args_2, unique_ptr::new_move(__args_3), PriorityMode::DontApply);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_worker_thread(
    runner: Ptr<DefaultWorkerThreadsTaskRunner>,
    priority: ThreadPriority,
) -> unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>
{
    let p = rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerWorkerThread>())
        .cast::<DefaultWorkerThreadsTaskRunnerWorkerThread>();
    p.construct(runner, priority);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_tracing_controller()
-> unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>> {
    let p = rt::operator_new(size_of::<v8_tracing::TracingController>()).cast::<v8_tracing::TracingController>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_weak_ptr(dispatcher: Ptr<DomainDispatcher>) -> unique_ptr<WeakPtr, default_delete<WeakPtr>> {
    let p = rt::operator_new(size_of::<WeakPtr>()).cast::<WeakPtr>();
    p.construct(dispatcher);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_incoming_deferred_message(
    __args: Ptr<Ptr<rt::c_void>>,
    __args_2: Ptr<span<u8>>,
) -> unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<IncomingDeferredMessage>()).cast::<IncomingDeferredMessage>(),
        IncomingDeferredMessage::new(shared_ptr::from_ptrrtcvoid(Ptr::null()), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_with_args_primitive_value_mirror(
    __args: Ptr<Isolate>,
    __args_2: Local<Primitive>,
    __args_3: Ptr<i8>,
) -> unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>> {
    let a = rt::operator_new(size_of::<PrimitiveValueMirror>()).cast::<PrimitiveValueMirror>();
    rt::object!(t = String16::construct_from_str(__args_3));
    unique_ptr::with_ptr(rt::new_at(a, PrimitiveValueMirror::new(__args, __args_2, t)))
}

#[inline]
pub unsafe fn make_unique_with_args_string_buffer16(
    __args: Ptr<String16>,
) -> unique_ptr<StringBuffer16, default_delete<StringBuffer16>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<StringBuffer16>()).cast::<StringBuffer16>(),
        StringBuffer16::new(Ptr::to(&mut rt::scoped(String16::new_move(__args)).0)),
    ))
}

#[inline]
pub unsafe fn make_unique_context_collected_callbacks(
    data: Ptr<WeakCallbackData>,
) -> unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>> {
    let p = rt::operator_new(size_of::<ContextCollectedCallbacks>()).cast::<ContextCollectedCallbacks>();
    p.construct(data);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_v8_debugger_script(
    isolate: Ptr<Isolate>,
    script: Local<debug_interface::Script>,
    had_compile_error: bool,
    execution_context_id: i32,
    agent: Ptr<V8DebuggerAgentImpl>,
    client: Ptr<V8InspectorClient>,
) -> unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>> {
    let p = rt::operator_new(size_of::<V8DebuggerScript>()).cast::<V8DebuggerScript>();
    p.construct(isolate, script, had_compile_error, execution_context_id, agent, client);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_heap_snapshot_task(
    __args: Ptr<V8HeapProfilerAgentImpl>,
    __args_2: shared_ptr<AsyncCallbacks>,
    __args_3: Ptr<HeapSnapshotProtocolOptions>,
    __args_4: Ptr<unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>>,
) -> unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<HeapSnapshotTask>()).cast::<HeapSnapshotTask>(),
        HeapSnapshotTask::new(__args, shared_ptr::new_copy(__args_2), *__args_3, unique_ptr::new_move(__args_4)),
    ))
}

#[inline]
pub unsafe fn make_unique_v8_regex(
    p1: Ptr<V8InspectorImpl>,
    p2: Ptr<String16>,
    case_sensitive: bool,
    multiline: bool,
) -> unique_ptr<V8Regex, default_delete<V8Regex>> {
    let p = rt::operator_new(size_of::<V8Regex>()).cast::<V8Regex>();
    p.construct(p1, p2, case_sensitive, multiline);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_wrap_options(p1: Ptr<WrapOptions>) -> unique_ptr<WrapOptions, default_delete<WrapOptions>> {
    let p = rt::operator_new(size_of::<WrapOptions>()).cast::<WrapOptions>();
    p.construct_move(p1);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<Backend>,
) -> unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>> {
    let p = rt::operator_new(size_of::<DomainDispatcherImpl>()).cast::<DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl_2(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<Debugger::Backend>,
) -> unique_ptr<Debugger::DomainDispatcherImpl, default_delete<Debugger::DomainDispatcherImpl>> {
    let p = rt::operator_new(size_of::<Debugger::DomainDispatcherImpl>()).cast::<Debugger::DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_collect_garbage_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>> {
    let p = rt::operator_new(size_of::<CollectGarbageCallbackImpl>()).cast::<CollectGarbageCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl_3(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<crate::gen_::src::inspector::protocol::HeapProfiler::Backend>,
) -> unique_ptr<
    crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
    default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>,
> {
    let p = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>())
        .cast::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_take_heap_snapshot_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>> {
    let p = rt::operator_new(size_of::<TakeHeapSnapshotCallbackImpl>()).cast::<TakeHeapSnapshotCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_object(
    __args: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
) -> unique_ptr<Protocol::Object, default_delete<Protocol::Object>> {
    let p = rt::operator_new(size_of::<Protocol::Object>()).cast::<Protocol::Object>();
    p.construct(unique_ptr::new_move(__args));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl_4(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<crate::gen_::src::inspector::protocol::Profiler::Backend>,
) -> unique_ptr<
    crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
    default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>,
> {
    let p = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>())
        .cast::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_await_promise_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>> {
    let p = rt::operator_new(size_of::<AwaitPromiseCallbackImpl>()).cast::<AwaitPromiseCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_call_function_on_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>> {
    let p = rt::operator_new(size_of::<CallFunctionOnCallbackImpl>()).cast::<CallFunctionOnCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl_5(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<Runtime::Backend>,
) -> unique_ptr<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>> {
    let p = rt::operator_new(size_of::<Runtime::DomainDispatcherImpl>()).cast::<Runtime::DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_evaluate_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>> {
    let p = rt::operator_new(size_of::<EvaluateCallbackImpl>()).cast::<EvaluateCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_run_script_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>> {
    let p = rt::operator_new(size_of::<RunScriptCallbackImpl>()).cast::<RunScriptCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_terminate_execution_callback_impl(
    __args: Ptr<unique_ptr<WeakPtr, default_delete<WeakPtr>>>,
    __args_2: Ptr<Dispatchable>,
) -> unique_ptr<TerminateExecutionCallbackImpl, default_delete<TerminateExecutionCallbackImpl>> {
    let p = rt::operator_new(size_of::<TerminateExecutionCallbackImpl>()).cast::<TerminateExecutionCallbackImpl>();
    p.construct(unique_ptr::new_move(__args), __args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_domain_dispatcher_impl_6(
    frontend_channel: Ptr<FrontendChannel>,
    backend: Ptr<Schema::Backend>,
) -> unique_ptr<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>> {
    let p = rt::operator_new(size_of::<Schema::DomainDispatcherImpl>()).cast::<Schema::DomainDispatcherImpl>();
    p.construct(frontend_channel, backend);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_n_wasm_function_coverage_data(__n: usize) -> UniquePtrArrayWasmFunctionCoverageData {
    let p = rt::start_array::<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>, _>(
        rt::operator_new_array(rt::array_size::<
            unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>,
        >(
            __n,
            rt::array_cookie::<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>(),
        )),
        __n,
    );
    rt::construct_array(p, __n, |e_2| {
        *e_2.m() = unique_ptr::<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>::new()
    });
    UniquePtrArrayWasmFunctionCoverageData::with___private_constructor_tag(
        rt::zeroed!(__private_constructor_tag),
        p,
        __n,
    )
}

#[inline]
pub unsafe fn make_unique_with_n_optimizing_compile_task_state(
    __n: usize,
) -> UniquePtrArray<DefaultDeleteArray<[OptimizingCompileTaskState; 0]>, OptimizingCompileTaskState> {
    let p = rt::operator_new_array_aligned(rt::array_size::<OptimizingCompileTaskState>(__n, 0), 64usize)
        .cast::<OptimizingCompileTaskState>();
    p.write_bytes(0, __n);
    UniquePtrArray::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

pub unsafe fn make_unique_for_overwrite(
    __n: usize,
) -> UniquePtrArray<DefaultDeleteArray<[CallSiteFeedback; 0]>, CallSiteFeedback> {
    let p = rt::start_array::<CallSiteFeedback, _>(
        rt::operator_new_array(rt::array_size::<CallSiteFeedback>(__n, rt::array_cookie::<CallSiteFeedback>())),
        __n,
    );
    rt::construct_array(p, __n, |e_2| *e_2.m() = CallSiteFeedback::new());
    UniquePtrArray::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

/// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
///
/// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
/// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range(
    __first: Ptr<__wrap_iter<Ptr<Ptr<FreeListEntry>>>>,
    __last: Ptr<__wrap_iter<Ptr<Ptr<FreeListEntry>>>>,
) {
    std::convert::identity(__to_address(*__first).raw() as *const *mut FreeListEntry);
    std::convert::identity(__to_address(*__last).raw() as *const *mut FreeListEntry);
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

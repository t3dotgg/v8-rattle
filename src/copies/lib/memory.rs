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

use crate::gen_::include::inspector::Debugger::SearchMatch;
use crate::gen_::include::inspector::Schema::Domain;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Console::{ConsoleMessage, DomainDispatcherImpl};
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
    CallFunctionOnCallbackImpl, CustomPreview, DeepSerializedValue, EntryPreview, EvaluateCallbackImpl,
    ExceptionDetails, ExecutionContextDescription, InternalPropertyDescriptor, ObjectPreview,
    PrivatePropertyDescriptor, PropertyPreview, RemoteObject, RunScriptCallback, RunScriptCallbackImpl,
    SerializationOptions, StackTrace, StackTraceId, TerminateExecutionCallback, TerminateExecutionCallbackImpl,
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
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{
    HeapMarkingType, HeapOptions, HeapResourceConstraints, HeapSweepingType, StackStartMarker, StackSupport,
};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::Visitor;
use crate::include::libplatform::v8_tracing;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{JitCodeEvent, wasm_source_info_t};
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::{CppHeap, CustomSpaceStatisticsReceiver};
use crate::include::v8_extension::Extension;
use crate::include::v8_inspector::{
    DeepSerializationResult, StringBuffer, V8Inspector, V8InspectorClient, V8InspectorSession,
    V8InspectorSessionInspectable, V8StackTrace,
};
use crate::include::v8_internal::BackingStoreBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::PropertyDescriptor;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{
    ConvertableToTraceFormat, IdleTask, JobDelegate, JobHandle, JobTask, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, TracingController, VirtualAddressSpace,
};
use crate::include::v8_primitive::Primitive;
use crate::include::v8_profiler::{AllocationProfile, DiscardedSamplesDelegate, EmbedderGraphNode};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_script::{
    CachedData, CompilationDetails, ExternalSourceStream, ExternalSourceStreamBase, FlexibleExternalSourceStream,
    FlexibleExternalSourceStreamChunk, ScriptCompilerCompileOptions, ScriptStreamingTask, ScriptType,
};
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryMode};
use crate::include::v8_unwinder_state::CalleeSavedRegisters;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::memory;
use crate::lib::algorithm::{
    __in_out_result, __rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range, __unwrap_range_2, copy_ptr,
};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBool, AtomicWasmDetectedFeatures, AtomicWellKnownImport, atomic};
use crate::lib::forward_list::__forward_list_node;
use crate::lib::functional::{__policy_storage, function, function_3, function_5, function_9};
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
    HashNodeSimd128ReplaceLaneOp, HashNodeStackFrame, HashNodeStrHeapObject, HashNodeStrUsize, HashNodeString16,
    HashNodeStringUnorderedMap, HashNodeU16, HashNodeU32Builtin, HashNodeU32JSDispatchHandle, HashNodeU32U32,
    HashNodeU32Usize, HashNodeU8, HashNodeUnorderedStringSet, HashNodeUsizeHeapObject, HashNodeUsizeI32,
    HashNodeUsizePair, HashNodeUsizePtr, HashNodeUsizeVoid, HashNodeUsizeVoid_2, HashNodeV8DebuggerBarrier,
    HashNodeV8DebuggerId, HashNodeV8DebuggerScript, HashNodeValue, HashNodeValueNode, HashNodeValueType,
    HashNodeVariable, HashNodeVariableTrackerState, HashNodeVirtualObjectU32, HashNodeVirtualObjectValueNode,
    HashNodeVoidPtr, HashNodeVoidUsize, HashNodeWasmGCForegroundTask, HashNodeWasmWrapperHandleSharedPtr,
    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    __hash_node, __hash_node_destructor,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::MapV8InspectorSessionImpl;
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
    AllocationGuardWasmWrapperHandle, AllocatorDestroyRangeReverse, AllocatorDestroyRangeReverseContextPair,
    AllocatorDestroyRangeReverseI8UniqueArray, AllocatorDestroyRangeReverseU8Vector, AllocatorTraitsContext,
    AllocatorTraitsFlexibleExternalSourceStreamChunk, AllocatorTraitsU8Vector, AllocatorTraitsUpdatingItem,
    AllocatorTraitsUtf8ExternalStreamingStreamChunk, DefaultDeleteArray, SandboxChars, SharedPtrEmplaceVtable,
    SharedPtrPointerAsyncCompilationResolver, SharedPtrPointerAsyncStackTrace, SharedPtrPointerAwaitPromiseCallback,
    SharedPtrPointerBackingStore_2, SharedPtrPointerBreakIterator, SharedPtrPointerCallFunctionOnCallback,
    SharedPtrPointerCancelToken, SharedPtrPointerCollator, SharedPtrPointerCompilationStatistics,
    SharedPtrPointerCoverage, SharedPtrPointerDateIntervalFormat, SharedPtrPointerDisplayNamesInternal,
    SharedPtrPointerDuration, SharedPtrPointerEvaluateCallback, SharedPtrPointerI8EmptyState, SharedPtrPointerI8Ptr,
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
    SharedPtrPointerZonedDateTime, SharedPtrSharedPtrDefaultDeleteU8, SharedPtrU8, UninitializedMoveClosure,
    UninitializedMoveClosurePtr, UninitializedValueConstructNClosure, UniquePtrAccessorPair, UniquePtrAddressRegion,
    UniquePtrAllocationObserver, UniquePtrAllocationProfileNode, UniquePtrArray, UniquePtrArrayU32,
    UniquePtrArrayWasmFunctionCoverageData, UniquePtrArray_2, UniquePtrAstModuleRequest, UniquePtrAsyncCompileJob,
    UniquePtrAwaitPromiseCallback, UniquePtrBasePageHashValueType, UniquePtrBasicBlockHashNode,
    UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge, UniquePtrBasicBlockHashValueTypeNodeBase,
    UniquePtrBasicBlockRecyclingZoneAllocator, UniquePtrBasicBlockTreeNode, UniquePtrBlockState, UniquePtrBlockState_2,
    UniquePtrBlockTreeNode, UniquePtrBoolSnapshotTableEntryNoKeyData, UniquePtrBytecode, UniquePtrCachedScript,
    UniquePtrCallFunctionOnCallback, UniquePtrCanonicalGroup, UniquePtrCanonicalSingletonGroup,
    UniquePtrCodeAssemblerVariableImplTreeNode, UniquePtrCodeAssemblerVariableImplValueType, UniquePtrCodeEntry,
    UniquePtrCompilationDependency, UniquePtrCompressedEntry, UniquePtrDFSStackEntry, UniquePtrDefaultDelete,
    UniquePtrDefaultForegroundTaskRunnerNestability, UniquePtrDelayedEventBase, UniquePtrDeoptFrame,
    UniquePtrDeoptimizationExit, UniquePtrDeoptimizationLiteral, UniquePtrDeserializationUnit, UniquePtrElementsKind,
    UniquePtrEphemeronHashTable, UniquePtrEvaluateCallbackEvaluateCallbackWrapper, UniquePtrEvaluateCallbackSharedPtr,
    UniquePtrExceptionHandler, UniquePtrF64ValueType, UniquePtrFnPair, UniquePtrFormatterState,
    UniquePtrHandlerTableEntry, UniquePtrHeapEntryAllocator, UniquePtrHeapGraphEdge, UniquePtrHeapObjectHandle,
    UniquePtrHeapObjectHeader, UniquePtrHeapObjectTagged, UniquePtrI32Allocator, UniquePtrI32HashNode,
    UniquePtrI32HashValueTypeI32UnorderedMap, UniquePtrI32HashValueTypeI32Vector, UniquePtrI32HashValueTypeSampler,
    UniquePtrI32HashValueTypeV8ConsoleMessageStorage, UniquePtrI32PairAllocator,
    UniquePtrI32PairTemporaryBufferDeleter, UniquePtrI32Ptr, UniquePtrI32RecyclingZoneAllocator,
    UniquePtrI32TreeNodeAllocator, UniquePtrI32TreeNodeZoneAllocator, UniquePtrI32VectorDefaultDelete,
    UniquePtrI8State, UniquePtrIdleTask, UniquePtrInlinedAllocationHashNode, UniquePtrInlinedAllocationTreeNode,
    UniquePtrInstructionOperandZoneAllocator, UniquePtrIsizeValueType, UniquePtrIsolateHashNode,
    UniquePtrIsolateHashValueType, UniquePtrIteratorsStates, UniquePtrJSInliningHeuristicCandidate, UniquePtrLabel,
    UniquePtrLiveRange, UniquePtrLoopEffects, UniquePtrLoopStackEntry, UniquePtrMapMaskAndOr,
    UniquePtrMemoryChunkHashNode, UniquePtrMemoryChunkTreeNode, UniquePtrModuleZoneAllocator, UniquePtrMutablePage,
    UniquePtrNativeModuleCacheKey, UniquePtrNativeModuleHashNode, UniquePtrNativeModuleHashValueTypeNativeModuleInfo,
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
    UniquePtrSnapshotData_13, UniquePtrSnapshotData_14, UniquePtrSnapshotData_2, UniquePtrSnapshotData_3,
    UniquePtrSnapshotData_6, UniquePtrSnapshotData_7, UniquePtrSnapshotData_8, UniquePtrSnapshotData_9,
    UniquePtrSourceTextModuleHandle, UniquePtrSourceTextModuleInState, UniquePtrSourceTextModuleTagged, UniquePtrState,
    UniquePtrStoreObservability, UniquePtrStoreOp, UniquePtrString16HashNode, UniquePtrString16HashValueTypeI32,
    UniquePtrString16HashValueTypeValue, UniquePtrString16TreeNode, UniquePtrString16ValueTypeDisassemblyCollectorImpl,
    UniquePtrString16ValueTypeLocation, UniquePtrString16Vector, UniquePtrStringHandle,
    UniquePtrStringHashValueTypeFlag, UniquePtrStringTagged, UniquePtrStringValueTypeCalendar,
    UniquePtrStringValueTypeDateTimePatternGenerator, UniquePtrStringValueTypeSimpleDateFormat,
    UniquePtrStringValueTypeString, UniquePtrStringView, UniquePtrTaskAllocator, UniquePtrTraceStateObserver,
    UniquePtrTrustedObject, UniquePtrTurbofanCompilationJobPtr, UniquePtrTurbofanCompilationJobUniquePtr,
    UniquePtrTypeSnapshotTableEntry, UniquePtrU16Allocator, UniquePtrU32HashNode, UniquePtrU32HashValueTypeU32,
    UniquePtrU32TreeNodeAllocator, UniquePtrU32TreeNodeZoneAllocator, UniquePtrU8Vector, UniquePtrUsizeHashValueTypeI8,
    UniquePtrUsizeHashValueTypeUsize, UniquePtrUsizePairAllocator, UniquePtrUsizeRecyclingZoneAllocator,
    UniquePtrUsizeTreeNodeAllocator, UniquePtrUsizeValueTypeAllocationNode, UniquePtrUsizeValueTypeWasmCode,
    UniquePtrUsizeVector, UniquePtrV8ConsoleMessage, UniquePtrValueNodeSnapshotTableEntryNoKeyData,
    UniquePtrValueNodeSnapshotTableEntryNoKeyData_2, UniquePtrValueNodeSnapshotTableEntryObjectField,
    UniquePtrValueNodeTreeNode, UniquePtrValueNodeTuple, UniquePtrValueTypeSnapshotTableEntry, UniquePtrVariable,
    UniquePtrVirtualObject, UniquePtrVoidHashNode, UniquePtrVoidTreeNode, UniquePtrWasmCodeHashNode,
    UniquePtrWasmCodeHashValueType, UniquePtrWasmModuleCompiled, UniquePtrWasmModuleInstantiated,
    UniquePtrWasmWrapperHandle, UniquePtrWeakCallbackItem, UniquePtrWeakPtr, UniquePtrWorklistLocal,
    UniquePtrYoungGenerationMarkingVisitor, UniquePtrZone, __allocator_destroy, __always_false, __construct_at_5,
    __destruct_n, __shared_ptr_emplace, __shared_ptr_pointer, __shared_weak_count, __temp_value,
    __temporary_buffer_deleter, allocator, allocator_traits, construct_at_5,
    construct_at_pair_piecewise_construct_t_tuple, default_delete, enable_shared_from_this, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{nullopt_t, optional};
use crate::lib::ostream::{OstreamVtable, ostream};
use crate::lib::regex::{__empty_state, __loop, __node};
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
    TreeNodeMapRefZoneCompactSet, TreeNodeMapRefZoneVector, TreeNodeMeasureUnit, TreeNodeMigrateMovesDummy,
    TreeNodeMovableLabel, TreeNodeNameMap, TreeNodeNodeBasicBlock, TreeNodeNodeCodeAssemblerVariableImpl,
    TreeNodeNodeObservation, TreeNodeNodePersistentMapI32, TreeNodeNodePersistentMapNodeFieldInfo,
    TreeNodeNodePersistentMapU32, TreeNodeNodeUse, TreeNodeNodeVariable, TreeNodeNodeVector, TreeNodeNodeWithType,
    TreeNodeOpIndex, TreeNodeOrderedStats, TreeNodeOsrScopeState, TreeNodePageMemoryRegion, TreeNodePerContextData,
    TreeNodePhaseStats, TreeNodePhiMapValue, TreeNodeRange, TreeNodeRangeStack, TreeNodeRootConstant, TreeNodeScript,
    TreeNodeSmiConstant, TreeNodeSourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2,
    TreeNodeStackSegment, TreeNodeStringBasicStringU32, TreeNodeStringConst, TreeNodeTaggedIndexConstant, TreeNodeTree,
    TreeNodeTrustedConstant, TreeNodeU32F64, TreeNodeU32PairCallTargetVector, TreeNodeU32PairU8, TreeNodeU32Smi,
    TreeNodeU32U32, TreeNodeU32UsizePair, TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeU8Ptr, TreeNodeUint32Constant,
    TreeNodeUsePosition, TreeNodeUsizeMoveKey, TreeNodeUsizeOpIndex, TreeNodeUsizePairString, TreeNodeUsizePairUsize,
    TreeNodeUsizeString, TreeNodeUsizeUsize, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl, TreeNodeWasmCode,
    TreeNodeWasmCodePointer, TreeNodeWasmCompileControls, TreeNodeWireBytesRef, __tree_const_iterator, __tree_node,
    __tree_node_2, __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleScript, tuple, tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{
    CallProbabilities, UnorderedMapBuiltin, UnorderedMapI32String, UnorderedMapInspectedContext, UnorderedMapMap,
};
use crate::lib::unordered_set::UnorderedSetHeapObject;
use crate::lib::utility::{
    ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3, PairNativeModuleCacheKeyConst,
    PairNativeModuleConstWeakScriptHandle, PairSlotKindConst, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat, PairU32ConstU32,
    PairU8SpanDomainDispatcher, PairU8SpanU8, PairWasmCodeConst, __exception_guard_noexceptions,
    __make_exception_guard, __private_constructor_tag, pair, piecewise_construct_t,
};
use crate::lib::vector::{
    PinnedObjects, VectorBreakLocation, VectorCallArgument, VectorCallFrame, VectorCallFrame_2,
    VectorChunkedStreamChunk, VectorChunkedStreamChunk_2, VectorCoverageRange, VectorCustomSpaceBase,
    VectorDebugSymbols, VectorDomain_2, VectorEntryPreview, VectorEvacuator, VectorFn_3, VectorFunctionCoverage,
    VectorI8UniqueArray, VectorInternalPropertyDescriptor, VectorLocation, VectorLocationRange, VectorParallelWorkItem,
    VectorPositionTickInfo, VectorPrivatePropertyDescriptor, VectorProfileNode, VectorPropertyDescriptor,
    VectorPropertyPreview, VectorRemoteObject, VectorResolvedBreakpoint, VectorSamplingHeapProfileNode,
    VectorSamplingHeapProfileSample, VectorScavenger, VectorScope, VectorScriptCoverage, VectorScriptPosition,
    VectorSearchMatch_2, VectorUpdatingItem, vector,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{
    HashValueTypeWeakScriptHandle, IsNewGenerationTag, ValueTypeCalendar, ValueTypeDateTimePatternGenerator,
    ValueTypeI32, ValueTypeSimpleDateFormat,
};
use crate::src::ast::variables;
use crate::src::ast::ast::{
    Block, Expression, FunctionLiteral, HoleCheckMode, JumpStatement, Suspend, SwitchStatement, Throw,
};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::base::page_allocator;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{MemoryMappedFile, StackSlot, ThreadPriority};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::region_allocator::RegionAllocator;
use crate::src::base::small_vector::{CallTargetVector, ParallelItemList};
use crate::src::base::strong_alias::{GCEpoch, StrongAlias};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListTraits};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocator;
use crate::src::baseline::baseline_batch_compiler::{BaselineBatchCompilerJob, ConcurrentBaselineCompiler, JobDispatcher};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::bigint::bigint::PlatformDeleter;
use crate::src::bigint::tostring::RecursionLevel;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_trace::JsonTraceValue;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{
    AssemblerBuffer, AssemblerOptions, DefaultAssemblerBuffer, ExternalAssemblerBufferImpl, JumpInfo,
    JumpOptimizationInfo,
};
use crate::src::codegen::compiler::{
    BackgroundCompileTask, BackgroundDeserializeTask, DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData,
    ScriptStreamingData, SourceStream, TurbofanCompilationJob, UnoptimizedCompilationJob,
};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::label::Label;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::code_memory_access::StlAllocator;
use crate::src::common::globals::{
    AllocationSpace, AllocationType, CodeFlushMode, CompactionSpaceKind, Executability, WasmCodePointer,
};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{ComputeStateFromManyPredecessorsVote, TopLevelLiveRange};
use crate::src::compiler::code_assembler::{CodeAssemblerExceptionHandlerLabel, CodeAssemblerState};
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::{
    CodeAssemblerTurboshaftCompilationJob, NewBytecodeHandlerCompilationJobTSAClosure, PipelineCompilationJob,
    TFDataAndPipeline, TurboshaftAssemblerBuiltinCompilationJob, WasmTurboshaftWrapperCompilationJob,
};
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
use crate::src::compiler::turboshaft::phase::{GraphComponent, PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{LazyCompileDispatcher, LazyCompileDispatcherJobTask};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutor, OptimizingCompileTaskExecutorCompileTask, OptimizingCompileTaskState,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::debug::debug_interface;
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{PropertyIterator, ScopeIterator, StackTraceIterator};
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::debug_scope_iterator::DebugScopeIterator;
use crate::src::debug::debug_wasm_objects::DebugWasmScopeIterator;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::diagnostics::perf_jit::PerfJitLogger;
use crate::src::execution::isolate;
use crate::src::execution::futex_emulation::{
    AsyncState, AsyncWaiterTimeoutTask, FutexManagedObjectWaitList, FutexWaitListNode, ResolveAsyncWaiterPromisesTask,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::extensions::cputracemark_extension::CpuTraceMarkExtension;
use crate::src::extensions::externalize_string_extension::ExternalizeStringExtension;
use crate::src::extensions::gc_extension::{AsyncGC, GCExtension, GCOptions};
use crate::src::extensions::statistics_extension::StatisticsExtension;
use crate::src::extensions::trigger_failure_extension::TriggerFailureExtension;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::memory_measurement;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferList, ArrayBufferSweeperSweepingState, ArrayBufferSweeperSweepingType, SweepingJob,
    TreatAllYoungAsPromoted,
};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::Worklist;
use crate::src::heap::collection_barrier::BackgroundCollectionInterruptTask;
use crate::src::heap::concurrent_marking::{JobTaskMajor, JobTaskMinor, MinorMarkingState, TaskState};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::concurrent_marker::ConcurrentMarkingTask;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::{GCInvokerImpl, GCInvokerImplGCTask};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowingImpl;
use crate::src::heap::cppgc_internal::heap_page::SlotSetDeleter;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::marker::{IncrementalMarkingTask, Marker, MarkerBase, WeakCallbackJobTask};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase};
use crate::src::heap::cppgc_internal::marking_verifier::VerificationVisitor;
use crate::src::heap::cppgc_internal::marking_visitor::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_internal::metric_recorder::MetricRecorder;
use crate::src::heap::cppgc_internal::page_memory::{PageBackend, PageMemoryRegion};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::{ConcurrentSweepTask, FreeHandlerBase, IncrementalSweepTask};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CppgcPlatformAdapter, MetricRecorderAdapter, MinorGCHeapGrowing,
    MoveListenerImpl, SweepingOnMutatorThreadForGlobalHandlesObserver, UnifiedHeapMarker,
    WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::UnifiedHeapVerificationVisitor;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::ConcurrentUnifiedHeapMarkingVisitor;
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask;
use crate::src::heap::free_list::{FreeList, SmallBlocksMode};
use crate::src::heap::heap::{
    ActivateMemoryReducerTask, AllocationTrackerForDebugging, EmbedderStackStateOrigin, EmbedderStackStateScope, Heap,
    MemoryPressureInterruptTask, StressConcurrentAllocationTask, TaskOnContextDispose, UnreachableObjectsFilter,
};
use crate::src::heap::incremental_marking_job::{IncrementalMarkingJob, IncrementalMarkingJobTask};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{InGCTag, MainAllocator};
use crate::src::heap::mark_compact::{
    Evacuator, MainMarkingVisitor, MarkCompactCollector, PageEvacuationJob, ParallelClearingJob, ParallelItem,
    PointersUpdatingJob, RememberedSetUpdatingItem, UpdatingItem,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_balancer::{HeartbeatTask, MemoryBalancer};
use crate::src::heap::memory_pool::{MemoryPool, MemoryPoolConfig, ReleasePooledChunksTask};
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, LimitBasedMemoryReducerTimerTask, MemoryReducer, MemoryReducerBase, MemoryReducerTimerTask,
};
use crate::src::heap::minor_gc_job::{MinorGCJob, MinorGCJobTask};
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::paged_spaces::{
    CodeSpace, CompactionSpace, DestinationHeap, OldSpace, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, SharedReadOnlySpace};
use crate::src::heap::safepoint::{
    GlobalSafepoint, GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointInterruptTask, GlobalSafepointScope,
    IsolateSafepointScope, SafepointKind, SafepointScope,
};
use crate::src::heap::scavenger::{QuarantinedPageSweeperJobTask, ScavengedObjectListEntry, Scavenger, ScavengerJobTask};
use crate::src::heap::slot_set::{SlotType, TypedSlots};
use crate::src::heap::spaces::{ObjectIterator, Space, SpaceWithLinearArea};
use crate::src::heap::sweeper::{MajorSweeperJob, MinorSweeperJob};
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
use crate::src::heap::weak_object_worklists::{WeakObjects, WeakObjectsLocal};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
use crate::src::inspector::inspected_context::{ContextCollectedCallbacks, InspectedContext, WeakCallbackData};
use crate::src::inspector::remote_object_id::{RemoteCallFrameId, RemoteObjectId};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{EmptyStringBuffer, StringBuffer16, StringBuffer8};
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::WrapOptions;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyCollectorImpl, V8DebuggerAgentImpl};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    AsyncCallbacks, HeapSnapshotProgress, HeapSnapshotProtocolOptions, HeapSnapshotTask, InspectableHeapObject,
    V8HeapProfilerAgentImpl, V8HeapProfilerAgentImplGCTask,
};
use crate::src::inspector::v8_inspector_impl::{CancelToken, EvaluateScopeTerminateTask, V8InspectorImpl};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_runtime_agent_impl::EvaluateCallbackWrapper;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::inspector::value_mirror::{
    BigIntMirror, FunctionMirror, LocationMirror, NumberMirror, ObjectMirror, PrimitiveValueMirror, SymbolMirror,
    ValueMirror,
};
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGeneratorContextScope, PrototypeAssignments};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::interpreter::{BytecodeHandlerData, InterpreterCompilationJob};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState, DefaultJobWorker};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunnerWorkerThread,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::logging::log::{JitLogger, LowLevelLogger, PerfBasicLogger, Profiler, SamplingThread, Ticker};
use crate::src::logging::log_file::{LogFile, LogFileMessageBuilder};
use crate::src::logging::metrics::{DelayedEventBase, Recorder, RecorderTask};
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::maglev::{maglev_graph, maglev_ir};
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_concurrent_dispatcher::{MaglevCompilationJob, MaglevConcurrentDispatcherJobTask};
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{NodeBase, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspectsDeleter, LoopInvariantPropertyFilter,
};
use crate::src::maglev::maglev_range_analysis::LessEqualConstraint;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::string::String;
use crate::src::objects::string_forwarding_table::{BlockVector, StringForwardingTable, StringForwardingTableBlock};
use crate::src::objects::string_table::{StringTable, StringTableData};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::preparse_data_impl::{OnHeapConsumedPreparseData, ZoneConsumedPreparseData, ZonePreparseData};
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::parsing::scanner_character_streams::{StreamPosition, Utf8ExternalStreamingStreamChunk};
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
use crate::src::profiler::heap_snapshot_generator::{
    EntryInfo, HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapSnapshot, NativeContextTagInfo,
};
use crate::src::profiler::profile_generator::{CpuProfileMaxSamplesCallbackTask, InstructionStreamMap, SourcePositionTable};
use crate::src::profiler::sampling_heap_profiler::{AllocationNode, SamplingHeapProfilerSample};
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tracing_cpu_profiler::RunInterruptsTask;
use crate::src::regexp::regexp_ast::{Capture, Lookaround, Tree};
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::regexp::regexp_macro_assembler::RegExpMacroAssembler;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::snapshot::serializer::CodeAddressMap;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SerializableContext;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask, CancelableTaskManager};
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::tasks::task_utils::{CancelableFuncTask, CancelableIdleFuncTask};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::wasm::baseline::liftoff_compiler::{DebugSideTableBuilder, LiftoffCompiler, TraceFunctionExit};
use crate::src::wasm::compilation_environment::{CompilationEventCallback, CompilationState};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderLiftoffCompiler;
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationUnit};
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, AsyncCompileJobCompileTask, AsyncStreamingProcessor, BackgroundCompileJob, CompilationPhase,
    CompilationStateCallback, CompilationUnitBuilder, NonblockingPriorityUnit, QueueImpl,
    TriggerCodeCachingAfterTimeoutTask, ValidateFunctionsStreamingJob, ValidateFunctionsStreamingJobDataUnit,
};
use crate::src::wasm::module_decoder::ValidateFunctionsTask;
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
use crate::src::wasm::value_type::{CanonicalSig, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::{
    FastApiData, NativeModule, NativeModuleWireBytesStorage, UnpublishedWasmCode, WasmCode,
};
use crate::src::wasm::wasm_debug::{
    CachedDebuggingCode, DebugInfo, DebugInfoImpl, DebugSideTable, DebugSideTableEntry, EntryValue,
};
use crate::src::wasm::wasm_deopt_data::{LiftoffFrameDescriptionForDeopt, WasmDeoptEntry};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider;
use crate::src::wasm::wasm_engine::{
    ClearWeakScriptHandleTask, CompilationResultResolver, InstantiationResultResolver, IsolateInfo, LogCodesTask,
    NativeModuleCacheKey, NativeModuleInfo, WasmGCForegroundTask,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, ImplResolver, InstantiateBytesResultResolver,
    WasmModuleCompilationImpl, WasmStreamingImpl,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, WasmExport, WasmModule};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_serialization::{DeserializationQueue, DeserializeCodeTask, NativeModuleDeserializer};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneSet, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetAstRawString, FlatHashSetI32Allocator};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DomainDispatcher, Notification, ProtocolError, Response, WeakPtr,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeferredMessage, IncomingDeferredMessage, OutgoingDeferredMessage,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{PreSerialized, Serializable};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{OptionalMoveBaseNativeModule, optional_2};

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

impl rt::Destroy for AllocationGuardBoolSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBoolSharedPtrEmplace) {
        AllocationGuardBoolSharedPtrEmplace::destroy(this)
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

impl rt::Destroy for AllocationGuardStringSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardStringSharedPtrEmplace) {
        AllocationGuardStringSharedPtrEmplace::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8Vector) { AllocationGuardU8Vector::destroy(this) }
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

impl rt::Destroy for AllocationGuardU8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8UniqueArray) { AllocationGuardU8UniqueArray::destroy(this) }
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
    pub unsafe fn construct_i8_ptr(p1: allocator<i8>, __p: *mut i8) { __construct_at_i8_ptr(__p); }
}

impl allocator_traits<allocator<Locale>> {
    #[inline]
    pub unsafe fn construct_locale(p1: allocator<Locale>, __p: *mut Locale, __args: *const Locale) {
        __construct_at_locale(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_locale_move(p1: allocator<Locale>, __p: *mut Locale, __args: *mut Locale) {
        __construct_at_locale_move(__p, __args);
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
    pub unsafe fn construct_unicode_string(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *const UnicodeString,
    ) {
        __construct_at_unicode_string(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_unicode_string_move(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *mut UnicodeString,
    ) {
        __construct_at_unicode_string_move(__p, __args);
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

impl allocator_traits<allocator<HashNodeInstanceType>> {
    #[inline]
    pub unsafe fn construct_string_allocator_hash_value_type(
        p1: allocator<HashNodeInstanceType>,
        __p: *mut pair<string, InstanceType>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut string>,
        __args_3: tuple_0,
    ) {
        __construct_at_string_move_2(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<HashNodeIsize>> {
    #[inline]
    pub unsafe fn construct_mutable_page(
        p1: allocator<HashNodeIsize>,
        __p: *mut pair<*mut MutablePage, isize>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut *mut MutablePage>,
        __args_3: tuple_0,
    ) {
        __construct_at_mutable_page(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeStringConst>> {
    #[inline]
    pub unsafe fn construct_string_value_type_string_const(
        p1: allocator<TreeNodeStringConst>,
        __p: *mut pair<string, string>,
        __args: *mut pair<*const i8, *const i8>,
    ) {
        __construct_at_string_pair_2(__p, __args);
    }
}

impl allocator_traits<allocator<TreeNodeMeasureUnit>> {
    #[inline]
    pub unsafe fn construct_string_allocator_value_type(
        p1: allocator<TreeNodeMeasureUnit>,
        __p: *mut pair<string, MeasureUnit>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        __construct_at_string_move(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn destroy_string_value_type(p1: allocator<TreeNodeMeasureUnit>, __p: *mut pair<string, MeasureUnit>) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits<allocator<TreeNodeJumpInfo>> {
    #[inline]
    pub unsafe fn construct_i32_value_type(
        p1: allocator<TreeNodeJumpInfo>,
        __p: *mut pair<i32, JumpInfo>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const i32>,
        __args_3: tuple_0,
    ) {
        __construct_at_i32_tuple(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeUsizeString>> {
    #[inline]
    pub unsafe fn construct_string_allocator_value_type(
        p1: allocator<TreeNodeUsizeString>,
        __p: *mut pair<string, usize>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        __construct_at_string_tuple(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeI8UniqueArray>> {
    #[inline]
    pub unsafe fn construct_u32_value_type(
        p1: allocator<TreeNodeI8UniqueArray>,
        __p: *mut pair<u32, VectorI8UniqueArray>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const u32>,
        __args_3: tuple_1_2<*mut usize>,
    ) {
        __construct_at_u32_tuple(__p, __args, __args_2, __args_3);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl AllocatorTraitsContext {
    #[inline]
    pub unsafe fn construct_context(
        p1: allocator<pair<Global<Context>, *const i8>>,
        __p: *mut pair<Global<Context>, *const i8>,
        __args: *mut pair<Global<Context>, *const i8>,
    ) {
        __construct_at_context_global(__p, __args);
    }
}

impl AllocatorTraitsUpdatingItem {
    #[inline]
    pub unsafe fn construct_updating_item(
        p1: allocator<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
        __p: *mut unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
        __args: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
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

impl AllocatorTraitsU8Vector {
    #[inline]
    pub unsafe fn construct_u8(
        p1: allocator<vector<u8, allocator<u8>>>,
        __p: *mut vector<u8, allocator<u8>>,
        __args: *const vector<u8, allocator<u8>>,
    ) {
        __construct_at_u8_vector(__p, __args);
    }
}

impl allocator_traits<allocator<u8>> {
    #[inline]
    pub unsafe fn construct_u8_ptr(p1: allocator<u8>, __p: *mut u8) { __construct_at_u8_ptr_u8(__p); }

    #[inline]
    pub unsafe fn construct_u8_allocator(p1: allocator<u8>, __p: *mut u8, __args: u16) {
        __construct_at_u8_ptr_u16(__p, __args);
    }
}

impl allocator_traits<allocator<u32>> {
    #[inline]
    pub unsafe fn construct_u32_ptr(p1: allocator<u32>, __p: *mut u32) { __construct_at_u32_ptr(__p); }
}

impl allocator_traits<allocator<usize>> {
    #[inline]
    pub unsafe fn construct_usize_allocator(p1: allocator<usize>, __p: *mut usize, __args: i32) {
        __construct_at_usize_ptr_i32(__p, __args);
    }
}

impl allocator_traits<allocator<FinalizeUnoptimizedCompilationData>> {
    #[inline]
    pub unsafe fn construct_time_delta(
        p1: allocator<FinalizeUnoptimizedCompilationData>,
        __p: *mut FinalizeUnoptimizedCompilationData,
        __args: *mut LocalIsolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) {
        __construct_at_5::<
            FinalizeUnoptimizedCompilationData,
            *mut LocalIsolate,
            Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
            (),
        >(__p, __args, __args_2, __args_3, __args_4, __args_5);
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

impl allocator_traits<allocator<NativeModuleWireBytesStorage>> {
    #[inline]
    pub unsafe fn construct_native_module_wire_bytes_storage(
        p1: allocator<NativeModuleWireBytesStorage>,
        __p: *mut NativeModuleWireBytesStorage,
        __args: *mut shared_ptr<UniqueArray<u8, *const u8>>,
    ) {
        __construct_at_native_module_wire_bytes_storage(__p, __args);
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

impl allocator_traits<ZoneAllocator<HashNodeObjectString>> {
    #[inline]
    pub unsafe fn construct(
        p1: *mut ZoneAllocator<HashNodeObjectString>,
        __p: *mut pair<Handle<String>, Handle<Object>>,
        __args: pair<Handle<String>, Handle<Cell>>,
    ) {
        __construct_at_string_pair(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>> {
    #[inline]
    pub unsafe fn construct(
        p1: *mut ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>,
        __p: *mut PairSlotKindConst,
        __args: *mut PairSlotKindConst,
    ) {
        __construct_at_slot_kind_ptr(__p, __args);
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
    pub unsafe fn destroy_i32_hash_value_type(
        p1: allocator<HashNodeI32Map>,
        __p: *mut pair<i32, MapV8InspectorSessionImpl>,
    ) {
        __destroy_at_i32(__p);
    }
}

impl allocator_traits<allocator<HashNodeI32UnorderedMap>> {
    #[inline]
    pub unsafe fn destroy_builtin(
        p1: allocator<HashNodeI32UnorderedMap>,
        __p: *mut pair<Builtin, UnorderedMapBuiltin>,
    ) {
        __destroy_at_builtin(__p);
    }
}

impl allocator_traits<allocator<HashNodeCallProbabilities>> {
    #[inline]
    pub unsafe fn destroy_builtin(
        p1: allocator<HashNodeCallProbabilities>,
        __p: *mut pair<Builtin, CallProbabilities>,
    ) {
        __destroy_at_builtin_2(__p);
    }
}

impl allocator_traits<allocator<HashNodeStringUnorderedMap>> {
    #[inline]
    pub unsafe fn destroy_instance_type(
        p1: allocator<HashNodeStringUnorderedMap>,
        __p: *mut pair<InstanceType, UnorderedMapI32String>,
    ) {
        __destroy_at_instance_type(__p);
    }
}

impl allocator_traits<allocator<HashNodeI32FlatHashSet>> {
    #[inline]
    pub unsafe fn destroy_ephemeron_hash_table(
        p1: allocator<HashNodeI32FlatHashSet>,
        __p: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ) {
        __destroy_at_ephemeron_hash_table(__p);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>> {
    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>,
        __p: *mut PairStringBasicStringCalendar,
    ) {
        __destroy_at_string_2(__p);
    }
}

impl
    allocator_traits<
        allocator<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
    >
{
    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
        __p: *mut PairStringBasicStringDateTimePatternGenerator,
    ) {
        __destroy_at_string_3(__p);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>> {
    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
        __p: *mut PairStringBasicStringSimpleDateFormat,
    ) {
        __destroy_at_string_4(__p);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn destroy_thread(p1: allocator<thread>, __p: *mut thread) { __destroy_at_thread(__p); }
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
    __args_2: *mut NumberFormat,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: *mut UErrorCode,
) -> *mut RelativeDateTimeFormatter {
    construct_with_locale_and_nf_to_adopt(__location, __args, __args_2, __args_3, __args_4, __args_5);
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
pub unsafe fn construct_at_with_stack_start_i32_hash_value_type(
    __location: *mut HashNodeI32SmallVector,
    __hash: usize,
    __na: allocator<HashNodeI32SmallVector>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const i32>,
    __args_3: tuple_0,
) -> *mut HashNodeI32SmallVector {
    HashNodeI32SmallVector::construct_i32_small_vector(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_hash_value_type(
    __location: *mut HashNodeInstanceType,
    __hash: usize,
    __na: allocator<HashNodeInstanceType>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut string>,
    __args_3: tuple_0,
) -> *mut HashNodeInstanceType {
    HashNodeInstanceType::construct_instance_type(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u32_hash_value_type(
    __location: *mut HashNodeU32U32,
    __hash: usize,
    __na: allocator<HashNodeU32U32>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut u32>,
    __args_3: tuple_0,
) -> *mut HashNodeU32U32 {
    HashNodeU32U32::construct_u32(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string(
    __location: *mut HashNodeObjectString,
    __hash: usize,
    __na: *mut ZoneAllocator<HashNodeObjectString>,
    __args: pair<Handle<String>, Handle<Cell>>,
) -> *mut HashNodeObjectString {
    HashNodeObjectString::construct_object(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_mutable_page(
    __location: *mut HashNodeIsize,
    __hash: usize,
    __na: allocator<HashNodeIsize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut *mut MutablePage>,
    __args_3: tuple_0,
) -> *mut HashNodeIsize {
    HashNodeIsize::construct_isize(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_node(
    __location: *mut HashNodeBoolNode,
    __hash: usize,
    __na: *mut ZoneAllocator<HashNodeBoolNode>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *mut Node>,
    __args_3: tuple_0,
) -> *mut HashNodeBoolNode {
    HashNodeBoolNode::construct_bool(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u32_hash_node(
    __location: *mut __hash_node<u32, u32>,
    __hash: usize,
    __na: allocator<__hash_node<u32, u32>>,
    __args: i32,
) -> *mut __hash_node<u32, u32> {
    __hash_node::<u32, u32>::construct_void(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_value_type(
    __location: *mut TreeNodeStringConst,
    __na: allocator<TreeNodeStringConst>,
    __args: *mut pair<*const i8, *const i8>,
) -> *mut TreeNodeStringConst {
    TreeNodeStringConst::construct_string_value_type_string_const(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_value_type_string_move(
    __location: *mut TreeNodeMeasureUnit,
    __na: allocator<TreeNodeMeasureUnit>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut TreeNodeMeasureUnit {
    TreeNodeMeasureUnit::construct_string_move(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_i32_value_type_move(
    __location: *mut TreeNodeI32I32ValueType,
    __na: allocator<TreeNodeI32I32ValueType>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut i32>,
    __args_3: tuple_0,
) -> *mut TreeNodeI32I32ValueType {
    TreeNodeI32I32ValueType::construct_i32_move(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_i32_value_type_tuple(
    __location: *mut TreeNodePerContextData,
    __na: allocator<TreeNodePerContextData>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const i32>,
    __args_3: tuple_0,
) -> *mut TreeNodePerContextData {
    TreeNodePerContextData::construct_i32_tuple(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_usize(
    __location: *mut TreeNodeU32UsizePair,
    __na: allocator<TreeNodeU32UsizePair>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut pair<usize, usize>>,
    __args_3: tuple_0,
) -> *mut TreeNodeU32UsizePair {
    TreeNodeU32UsizePair::construct_usize_pair(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_value_type_string_tuple(
    __location: *mut TreeNodeUsizeString,
    __na: allocator<TreeNodeUsizeString>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut TreeNodeUsizeString {
    TreeNodeUsizeString::construct_string_tuple_usize_2(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_slot_kind(
    __location: *mut __tree_node<ValueTypeI32, PairSlotKindConst>,
    __na: *mut ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>,
    __args: *mut PairSlotKindConst,
) -> *mut __tree_node<ValueTypeI32, PairSlotKindConst> {
    __tree_node::<ValueTypeI32, PairSlotKindConst>::construct_slot_kind(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u8(
    __location: *mut TreeNodeU8,
    __na: allocator<TreeNodeU8>,
    __args: u8,
    __args_2: i32,
) -> *mut TreeNodeU8 {
    TreeNodeU8::construct_i32(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u32_value_type(
    __location: *mut TreeNodeI8UniqueArray,
    __na: allocator<TreeNodeI8UniqueArray>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const u32>,
    __args_3: tuple_1_2<*mut usize>,
) -> *mut TreeNodeI8UniqueArray {
    TreeNodeI8UniqueArray::construct_u32(__location, __na, __args, __args_2, __args_3);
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
pub unsafe fn construct_at_with_stack_start_op_index(
    __location: *mut TreeNodeUsizeOpIndex,
    __na: *mut ZoneAllocator<TreeNodeUsizeOpIndex>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const OpIndex>,
    __args_3: tuple_0,
) -> *mut TreeNodeUsizeOpIndex {
    TreeNodeUsizeOpIndex::construct_op_index(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_capture(
    __location: *mut TreeNodeI32ZoneList,
    __na: *mut ZoneAllocator<TreeNodeI32ZoneList>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *mut Capture>,
    __args_3: tuple_1_2<*mut *mut ZoneList<i32>>,
) -> *mut TreeNodeI32ZoneList {
    TreeNodeI32ZoneList::construct_capture(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair(
    __location: *mut pair<string, MeasureUnit>,
    __pc: piecewise_construct_t,
    __first_args: tuple_1<*const string>,
    __second_args: tuple_0,
) -> *mut pair<string, MeasureUnit> {
    pair::<string, MeasureUnit>::construct_with_pc_measure_unit(__location, __pc, __first_args, __second_args);
    __location
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn construct_at_with_stack_start_native_module_cache_key(
    __location: *mut PairNativeModuleCacheKeyConst,
    __u1: *const NativeModuleCacheKey,
    __u2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
) -> *mut PairNativeModuleCacheKeyConst {
    PairNativeModuleCacheKeyConst::construct_with_u1_2(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_wasm_code(
    __location: *mut pair<*const WasmCode, UniqueArray<u8>>,
    __u1: *const WasmCode,
    __u2: *mut UniqueArray<u8>,
) -> *mut pair<*const WasmCode, UniqueArray<u8>> {
    pair::<*const WasmCode, UniqueArray<u8>>::construct_with_u1_wasm_code(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u32_pair(
    __location: *mut pair<u32, CallTargetVector>,
    __u1: u32,
    __u2: *mut CallTargetVector,
) -> *mut pair<u32, CallTargetVector> {
    pair::<u32, CallTargetVector>::construct_with_u1_ref::<{ INLINE_SIZE_4 }>(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_context_move(
    __location: *mut pair<Global<Context>, *const i8>,
    __u1: *mut Global<Context>,
    __u2: *mut *const i8,
) -> *mut pair<Global<Context>, *const i8> {
    pair::<Global<Context>, *const i8>::construct_with_u1_move(__location, __u1, __u2);
    __location
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn construct_at_with_stack_start_context_pair(
    __location: *mut pair<Global<Context>, *const i8>,
    p1: *mut pair<Global<Context>, *const i8>,
) -> *mut pair<Global<Context>, *const i8> {
    pair::<Global<Context>, *const i8>::construct_move_context(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_string(__location: *mut string_view, __args: *mut string) -> *mut string_view {
    rt::new_at(__location, string::to_string_view(__args))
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
pub unsafe fn construct_at_with_stack_start_microtasks_scope(
    __location: *mut MicrotasksScope,
    isolate: *mut Isolate,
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
    isolate: *mut Isolate,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
) -> *mut AsyncCompilationResolver {
    AsyncCompilationResolver::construct(__location, isolate, context, promise_resolver);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_async_instantiate_compile_result_resolver(
    __location: *mut AsyncInstantiateCompileResultResolver,
    isolate: *mut Isolate,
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
    __args: *mut isolate::Isolate,
    __args_2: Handle<SharedFunctionInfo>,
    __args_3: *mut unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
) -> *mut DeferredFinalizationJobData {
    rt::new_at(
        __location,
        DeferredFinalizationJobData::new(
            __args,
            DirectHandle::<SharedFunctionInfo>::from_handle(__args_2),
            unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new_move(__args_3),
        ),
    )
}

#[inline]
pub unsafe fn construct_at_deferred_finalization_job_data_local_isolate(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut LocalIsolate,
    __args_2: Handle<SharedFunctionInfo>,
    __args_3: *mut unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>,
) -> *mut DeferredFinalizationJobData {
    DeferredFinalizationJobData::construct(
        __location,
        __args,
        __args_2,
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::new_move(__args_3),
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
    isolate: *mut isolate::Isolate,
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
    initiator: *mut isolate::Isolate,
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
    __args: *mut isolate::Isolate,
    __args_2: *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>,
    __args_3: *mut DirectHandle<String>,
) -> *mut IcuBreakIteratorWithText {
    IcuBreakIteratorWithText::construct_with_isolate(
        __location,
        __args,
        unique_ptr::<BreakIterator, default_delete<BreakIterator>>::new_move(__args_2),
        *__args_3,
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
        unique_ptr::<CppMarkingState, default_delete<CppMarkingState>>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        ),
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
    initiator: *mut isolate::Isolate,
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
    isolate: *mut isolate::Isolate,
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
    __args: *mut shared_ptr<UniqueArray<u8, *const u8>>,
) -> *mut NativeModuleWireBytesStorage {
    rt::new_at(
        __location,
        NativeModuleWireBytesStorage::new(<shared_ptr<UniqueArray<u8, *const u8>>>::new_move(__args)),
    )
}

#[inline]
pub unsafe fn construct_at_unpublished_wasm_code(
    __location: *mut UnpublishedWasmCode,
    __args: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
    __args_2: *mut unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
) -> *mut UnpublishedWasmCode {
    rt::new_at(__location, {
        let mut v = rt::room!(UnpublishedWasmCode);
        v.code = unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(__args);
        v.assumptions = unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new_move(__args_2);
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
    __args_2: *mut unique_ptr<JobTask, default_delete<JobTask>>,
    __args_3: *mut TaskPriority,
    __args_4: *mut usize,
) -> *mut DefaultJobState {
    DefaultJobState::construct(
        __location,
        __args,
        unique_ptr::<JobTask, default_delete<JobTask>>::new_move(__args_2),
        *__args_3,
        *__args_4,
    );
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
    String16::construct_str(__location, characters, size);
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
pub unsafe fn __construct_at_bool_ptr(__location: *mut bool) -> *mut bool {
    memory::construct_at::<bool>(__location, false)
}

#[inline]
pub unsafe fn __construct_at_bool_flag_value(__location: *mut bool, __args: FlagValue<bool>) -> *mut bool {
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
pub unsafe fn __construct_at_locale(__location: *mut Locale, __args: *const Locale) -> *mut Locale {
    construct_at_locale(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_locale_move(__location: *mut Locale, __args: *mut Locale) -> *mut Locale {
    construct_at_locale_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_measure_unit(__location: *mut MeasureUnit) -> *mut MeasureUnit { construct_at(__location) }

#[inline]
pub unsafe fn __construct_at_unicode_string(
    __location: *mut UnicodeString,
    __args: *const UnicodeString,
) -> *mut UnicodeString {
    construct_at_unicode_string(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unicode_string_move(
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
pub unsafe fn __construct_at_ast_raw_string(
    __location: *mut __forward_list_node<*const AstRawString>,
    __args: *mut __forward_list_node<*const AstRawString>,
) -> *mut __forward_list_node<*const AstRawString> {
    memory::construct_at::<__forward_list_node<*const AstRawString>>(
        __location,
        __forward_list_node::<*const AstRawString>::from_ast_raw_string(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_hash_value_type_i32(
    __location: *mut HashNodeI32SmallVector,
    __args: i32,
    __args_2: allocator<HashNodeI32SmallVector>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const i32>,
    __args_5: tuple_0,
) -> *mut HashNodeI32SmallVector {
    construct_at_with_stack_start_i32_hash_value_type(
        __location,
        __args as usize,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_i32_hash_value_type_usize(
    __location: *mut HashNodeI32SmallVector,
    __args: usize,
    __args_2: allocator<HashNodeI32SmallVector>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const i32>,
    __args_5: tuple_0,
) -> *mut HashNodeI32SmallVector {
    construct_at_with_stack_start_i32_hash_value_type(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_string_hash_value_type_i32(
    __location: *mut HashNodeObjectString,
    __args: i32,
    __args_2: *mut ZoneAllocator<HashNodeObjectString>,
    __args_3: pair<Handle<String>, Handle<Cell>>,
) -> *mut HashNodeObjectString {
    construct_at_with_stack_start_string(__location, __args as usize, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_hash_value_type_usize(
    __location: *mut HashNodeObjectString,
    __args: usize,
    __args_2: *mut ZoneAllocator<HashNodeObjectString>,
    __args_3: pair<Handle<String>, Handle<Cell>>,
) -> *mut HashNodeObjectString {
    construct_at_with_stack_start_string(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_u32_hash_node(
    __location: *mut __hash_node<u32, u32>,
    __args: i32,
    __args_2: allocator<__hash_node<u32, u32>>,
    __args_3: i32,
) -> *mut __hash_node<u32, u32> {
    construct_at_with_stack_start_u32_hash_node(__location, __args as usize, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_u32_list_node_base(
    __location: *mut __list_node<u32>,
    __args: *mut __list_node_base<u32>,
    __args_2: *mut __list_node_base<u32>,
) -> *mut __list_node<u32> {
    memory::construct_at::<__list_node<u32>>(__location, __list_node::<u32>::new_u32(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_lookaround(
    __location: *mut __list_node<*mut Lookaround>,
    __args: *mut __list_node_base<*mut Lookaround>,
    __args_2: *mut __list_node_base<*mut Lookaround>,
) -> *mut __list_node<*mut Lookaround> {
    memory::construct_at::<__list_node<*mut Lookaround>>(
        __location,
        __list_node::<*mut Lookaround>::new_lookaround(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_str_pair(
    __location: *mut TreeNodeStringConst,
    __args: allocator<TreeNodeStringConst>,
    __args_2: *mut pair<*const i8, *const i8>,
) -> *mut TreeNodeStringConst {
    construct_at_with_stack_start_string_value_type(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_string_move(
    __location: *mut TreeNodeMeasureUnit,
    __args: allocator<TreeNodeMeasureUnit>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string>,
    __args_4: tuple_0,
) -> *mut TreeNodeMeasureUnit {
    construct_at_with_stack_start_string_value_type_string_move(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_i32_move(
    __location: *mut TreeNodeI32I32ValueType,
    __args: allocator<TreeNodeI32I32ValueType>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1_2<*mut i32>,
    __args_4: tuple_0,
) -> *mut TreeNodeI32I32ValueType {
    construct_at_with_stack_start_i32_value_type_move(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_i32_tuple(
    __location: *mut TreeNodePerContextData,
    __args: allocator<TreeNodePerContextData>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const i32>,
    __args_4: tuple_0,
) -> *mut TreeNodePerContextData {
    construct_at_with_stack_start_i32_value_type_tuple(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_usize(
    __location: *mut TreeNodeU32UsizePair,
    __args: allocator<TreeNodeU32UsizePair>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1_2<*mut pair<usize, usize>>,
    __args_4: tuple_0,
) -> *mut TreeNodeU32UsizePair {
    construct_at_with_stack_start_usize(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_string_tuple(
    __location: *mut TreeNodeUsizeString,
    __args: allocator<TreeNodeUsizeString>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string>,
    __args_4: tuple_0,
) -> *mut TreeNodeUsizeString {
    construct_at_with_stack_start_string_value_type_string_tuple(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_slot_kind_ref(
    __location: *mut __tree_node<ValueTypeI32, PairSlotKindConst>,
    __args: *mut ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>,
    __args_2: *mut PairSlotKindConst,
) -> *mut __tree_node<ValueTypeI32, PairSlotKindConst> {
    construct_at_with_stack_start_slot_kind(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_u8_ref(
    __location: *mut TreeNodeU8,
    __args: allocator<TreeNodeU8>,
    __args_2: u8,
    __args_3: i32,
) -> *mut TreeNodeU8 {
    construct_at_with_stack_start_u8(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_u32(
    __location: *mut TreeNodeI8UniqueArray,
    __args: allocator<TreeNodeI8UniqueArray>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const u32>,
    __args_4: tuple_1_2<*mut usize>,
) -> *mut TreeNodeI8UniqueArray {
    construct_at_with_stack_start_u32_value_type(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_top_level_live_range(
    __location: *mut TreeNodeComputeStateFromManyPredecessorsVote,
    __args: *mut ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
    __args_2: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
) -> *mut TreeNodeComputeStateFromManyPredecessorsVote {
    construct_at_with_stack_start_top_level_live_range(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_op_index(
    __location: *mut TreeNodeUsizeOpIndex,
    __args: *mut ZoneAllocator<TreeNodeUsizeOpIndex>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const OpIndex>,
    __args_4: tuple_0,
) -> *mut TreeNodeUsizeOpIndex {
    construct_at_with_stack_start_op_index(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_capture(
    __location: *mut TreeNodeI32ZoneList,
    __args: *mut ZoneAllocator<TreeNodeI32ZoneList>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const *mut Capture>,
    __args_4: tuple_1_2<*mut *mut ZoneList<i32>>,
) -> *mut TreeNodeI32ZoneList {
    construct_at_with_stack_start_capture(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_osr_scope_state(
    __location: *mut pair<i32, OsrScopeState>,
    __args: i32,
    __args_2: *const OsrScopeState,
) -> *mut pair<i32, OsrScopeState> {
    memory::construct_at::<pair<i32, OsrScopeState>>(
        __location,
        pair::<i32, OsrScopeState>::with_u1_i32_ref(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_i32(
    __location: *mut pair<i32, i32>,
    __args: u32,
    __args_2: i32,
) -> *mut pair<i32, i32> {
    memory::construct_at::<pair<i32, i32>>(__location, pair::<i32, i32>::with_u1_u32_ref(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_i32_move(
    __location: *mut pair<i32, AllocationTrackerScriptData>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut i32>,
    __args_3: *mut TupleScript,
) -> *mut pair<i32, AllocationTrackerScriptData> {
    construct_at_pair_piecewise_construct_t_tuple::<i32, AllocationTrackerScriptData, tuple_1_2<*mut i32>, TupleScript, 0>(
        __location, __args, __args_2, *__args_3,
    )
}

#[inline]
pub unsafe fn __construct_at_i32_tuple(
    __location: *mut pair<i32, JumpInfo>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const i32>,
    __args_3: tuple_0,
) -> *mut pair<i32, JumpInfo> {
    memory::construct_at::<pair<i32, JumpInfo>>(
        __location,
        pair::<i32, JumpInfo>::with_pc_jump_info(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_string_pair_2(
    __location: *mut pair<string, string>,
    __args: *mut pair<*const i8, *const i8>,
) -> *mut pair<string, string> {
    memory::construct_at::<pair<string, string>>(__location, pair::<string, string>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_string_move(
    __location: *mut pair<string, MeasureUnit>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, MeasureUnit> {
    construct_at_with_stack_start_string_pair(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut pair<string, string>,
    __args: *const string,
    __args_2: *const string,
) -> *mut pair<string, string> {
    memory::construct_at::<pair<string, string>>(
        __location,
        pair::<string, string>::with_t1_string_basic_string(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_string_tuple(
    __location: *mut pair<string, usize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, usize> {
    memory::construct_at::<pair<string, usize>>(
        __location,
        pair::<string, usize>::with_pc_string(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_builtin(
    __location: *mut pair<string, i32>,
    __args: *mut string,
    __args_2: *mut Builtin,
) -> *mut pair<string, i32> {
    memory::construct_at::<pair<string, i32>>(__location, pair::<string, i32>::with_u1_ref_2(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string_move_2(
    __location: *mut pair<string, InstanceType>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut string>,
    __args_3: tuple_0,
) -> *mut pair<string, InstanceType> {
    memory::construct_at::<pair<string, InstanceType>>(
        __location,
        pair::<string, InstanceType>::with_pc_instance_type(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_slot_kind_ptr(
    __location: *mut PairSlotKindConst,
    __args: *mut PairSlotKindConst,
) -> *mut PairSlotKindConst {
    memory::construct_at::<PairSlotKindConst>(__location, PairSlotKindConst::from_pair_copy_3(__args))
}

#[inline]
pub unsafe fn __construct_at_i32_u8(__location: *mut pair<u8, u8>, __args: u8, __args_2: i32) -> *mut pair<u8, u8> {
    memory::construct_at::<pair<u8, u8>>(__location, pair::<u8, u8>::with_u1_u8(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_u32_vector(
    __location: *mut PairU32ConstU32,
    __args: i32,
    __args_2: *mut vector<u32, allocator<u32>>,
) -> *mut PairU32ConstU32 {
    memory::construct_at::<PairU32ConstU32>(__location, PairU32ConstU32::with_u1_i32_u32_const(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_u32_tuple(
    __location: *mut pair<u32, VectorI8UniqueArray>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const u32>,
    __args_3: tuple_1_2<*mut usize>,
) -> *mut pair<u32, VectorI8UniqueArray> {
    memory::construct_at::<pair<u32, VectorI8UniqueArray>>(
        __location,
        pair::<u32, VectorI8UniqueArray>::with_pc_piecewise_construct_t_move::<usize>(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_ref(
    __location: *mut pair<u32, *mut usize>,
    __args: i32,
    __args_2: *mut usize,
) -> *mut pair<u32, *mut usize> {
    memory::construct_at::<pair<u32, *mut usize>>(
        __location,
        pair::<u32, *mut usize>::with_u1_i32_i32(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_ref_builtin(
    __location: *mut pair<i32, u32>,
    __args: Builtin,
    __args_2: i32,
) -> *mut pair<i32, u32> {
    memory::construct_at::<pair<i32, u32>>(__location, pair::<i32, u32>::with_u1_3(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: *mut pair<Handle<String>, Handle<Object>>,
    __args: pair<Handle<String>, Handle<Cell>>,
) -> *mut pair<Handle<String>, Handle<Object>> {
    memory::construct_at::<pair<Handle<String>, Handle<Object>>>(
        __location,
        pair::<Handle<String>, Handle<Object>>::from_pair(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_native_context_tag_info(
    __location: *mut pair<TaggedHeapObject, NativeContextTagInfo>,
    __args: TaggedUnion<JSPrototype>,
    __args_2: NativeContextTagInfo,
) -> *mut pair<TaggedHeapObject, NativeContextTagInfo> {
    memory::construct_at::<pair<TaggedHeapObject, NativeContextTagInfo>>(
        __location,
        pair::<TaggedHeapObject, NativeContextTagInfo>::with_u1_js_prototype(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_any(
    __location: *mut pair<*const NodeBase, OpIndex>,
    __args: *const NodeBase,
    __args_2: V<Any>,
) -> *mut pair<*const NodeBase, OpIndex> {
    memory::construct_at::<pair<*const NodeBase, OpIndex>>(
        __location,
        pair::<*const NodeBase, OpIndex>::with_u1_any(__args, __args_2),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __construct_at_native_module(
    __location: *mut PairNativeModuleCacheKeyConst,
    __args: *const NativeModuleCacheKey,
    __args_2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
) -> *mut PairNativeModuleCacheKeyConst {
    construct_at_with_stack_start_native_module_cache_key(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_nullopt_t(
    __location: *mut PairNativeModuleCacheKeyConst,
    __args: *mut NativeModuleCacheKey,
    __args_2: *const nullopt_t,
) -> *mut PairNativeModuleCacheKeyConst {
    memory::construct_at::<PairNativeModuleCacheKeyConst>(
        __location,
        PairNativeModuleCacheKeyConst::with_u1_native_module_cache_key(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_debug_side_table(
    __location: *mut PairWasmCodeConst,
    __args: *mut WasmCode,
    __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
) -> *mut PairWasmCodeConst {
    memory::construct_at::<PairWasmCodeConst>(
        __location,
        PairWasmCodeConst::with_u1_7::<*mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>(
            __args, __args_2,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_u8_unique_array(
    __location: *mut pair<*const WasmCode, UniqueArray<u8>>,
    __args: *const WasmCode,
    __args_2: *mut UniqueArray<u8>,
) -> *mut pair<*const WasmCode, UniqueArray<u8>> {
    construct_at_with_stack_start_wasm_code(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_call_target_vector(
    __location: *mut pair<u32, CallTargetVector>,
    __args: u32,
    __args_2: *mut CallTargetVector,
) -> *mut pair<u32, CallTargetVector> {
    construct_at_with_stack_start_u32_pair(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_u32_usize(
    __location: *mut pair<usize, usize>,
    __args: usize,
    __args_2: u32,
) -> *mut pair<usize, usize> {
    memory::construct_at::<pair<usize, usize>>(__location, pair::<usize, usize>::with_u1_usize(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_usize_ref_usize(
    __location: *mut pair<usize, usize>,
    __args: i32,
    __args_2: usize,
) -> *mut pair<usize, usize> {
    memory::construct_at::<pair<usize, usize>>(__location, pair::<usize, usize>::with_u1_i32_i32(__args, __args_2))
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __construct_at_context_global(
    __location: *mut pair<Global<Context>, *const i8>,
    __args: *mut pair<Global<Context>, *const i8>,
) -> *mut pair<Global<Context>, *const i8> {
    construct_at_with_stack_start_context_pair(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_str_ref(
    __location: *mut pair<Global<Context>, *const i8>,
    __args: *mut Global<Context>,
    __args_2: *mut *const i8,
) -> *mut pair<Global<Context>, *const i8> {
    construct_at_with_stack_start_context_move(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_mutable_page(
    __location: *mut pair<*mut MutablePage, isize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut *mut MutablePage>,
    __args_3: tuple_0,
) -> *mut pair<*mut MutablePage, isize> {
    memory::construct_at::<pair<*mut MutablePage, isize>>(
        __location,
        pair::<*mut MutablePage, isize>::with_pc_isize(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_block_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Block,
    __args_2: *mut BlockSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_block(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_jump_statement_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut JumpStatement,
    __args_2: *mut JumpStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_jump_statement(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_suspend_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Suspend,
    __args_2: *mut SuspendSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_suspend(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_switch_statement_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut SwitchStatement,
    __args_2: *mut SwitchStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_switch_statement(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_throw_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Throw,
    __args_2: *mut ThrowSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_throw(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ref_string(
    __location: *mut string,
    __args: *mut i8,
    __args_2: usize,
) -> *mut string {
    memory::construct_at::<string>(__location, string::with_s_and_n(__args, __args_2, rt::zeroed!(allocator<i8>)))
}

#[inline]
pub unsafe fn __construct_at_usize_string(__location: *mut string, __args: *const i8, __args_2: usize) -> *mut string {
    memory::construct_at::<string>(__location, string::with_s_and_n(__args, __args_2, rt::zeroed!(allocator<i8>)))
}

#[inline]
pub unsafe fn __construct_at_string_view(__location: *mut string_view, __args: *mut string) -> *mut string_view {
    construct_at_string(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_slot_type(
    __location: *mut tuple<TaggedHeapObject, SlotType, usize>,
    __args: TaggedHeapObject,
    __args_2: SlotType,
    __args_3: usize,
) -> *mut tuple<TaggedHeapObject, SlotType, usize> {
    memory::construct_at::<tuple<TaggedHeapObject, SlotType, usize>>(
        __location,
        tuple::<TaggedHeapObject, SlotType, usize>::with_3_u(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_updating_item(
    __location: *mut unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
    __args: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
) -> *mut unique_ptr<UpdatingItem, default_delete<UpdatingItem>> {
    memory::construct_at::<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>(
        __location,
        unique_ptr::<UpdatingItem, default_delete<UpdatingItem>>::from_unique_ptr::<
            unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
            RememberedSetUpdatingItem,
        >(__args),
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
pub unsafe fn __construct_at_fn_pair(__location: *mut VectorFn_3, __args: *mut VectorFn_3) -> *mut VectorFn_3 {
    memory::construct_at::<VectorFn_3>(__location, VectorFn_3::new_copy_vector_4(__args))
}

#[inline]
pub unsafe fn __construct_at_u8_vector(
    __location: *mut vector<u8, allocator<u8>>,
    __args: *const vector<u8, allocator<u8>>,
) -> *mut vector<u8, allocator<u8>> {
    memory::construct_at::<vector<u8, allocator<u8>>>(__location, vector::<u8, allocator<u8>>::new_copy_vector(__args))
}

#[inline]
pub unsafe fn __construct_at_str_wrap_iter(
    __location: *mut vector<u8, allocator<u8>>,
    __args: __wrap_iter<*const u8>,
    __args_2: __wrap_iter<*const u8>,
) -> *mut vector<u8, allocator<u8>> {
    memory::construct_at::<vector<u8, allocator<u8>>>(
        __location,
        vector::<u8, allocator<u8>>::with_first_first_2::<__wrap_iter<*const u8>>(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_unit_value(__location: *mut UnitValue, __args: Unit) -> *mut UnitValue {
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
pub unsafe fn __construct_at_mutex_guard(__location: *mut MutexGuard, __args: *mut Mutex) -> *mut MutexGuard {
    memory::construct_at::<MutexGuard>(__location, MutexGuard::from_mutex(__args))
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
    __args_2: i32,
    __args_3: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_with_stack_start_break_location(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_u32_ref(
    __location: *mut BreakLocation,
    __args: i32,
    __args_2: u32,
    __args_3: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_with_stack_start_break_location(__location, __args, __args_2 as i32, __args_3)
}

#[inline]
pub unsafe fn __construct_at_context_local(
    __location: *mut AsyncCompilationResolver,
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<PromiseResolver>,
) -> *mut AsyncCompilationResolver {
    construct_at_with_stack_start_async_compilation_resolver(__location, __args, __args_2, __args_3)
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
    __args_2: *mut Zone,
) -> *mut BitVector {
    construct_at_with_stack_start_bit_vector(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_i32_coverage_block(
    __location: *mut CoverageBlock,
    __args: i32,
    __args_2: i32,
    __args_3: i32,
) -> *mut CoverageBlock {
    memory::construct_at::<CoverageBlock>(__location, CoverageBlock::with_s(__args, __args_2, __args_3 as u32))
}

#[inline]
pub unsafe fn __construct_at_u32_coverage_block(
    __location: *mut CoverageBlock,
    __args: u32,
    __args_2: u32,
    __args_3: u32,
) -> *mut CoverageBlock {
    memory::construct_at::<CoverageBlock>(__location, CoverageBlock::with_s(__args as i32, __args_2 as i32, __args_3))
}

#[inline]
pub unsafe fn __construct_at_embedder_stack_state_origin(
    __location: *mut EmbedderStackStateScope,
    __args: *mut Heap,
    __args_2: EmbedderStackStateOrigin,
    __args_3: EmbedderStackState,
) -> *mut EmbedderStackStateScope {
    construct_at_with_stack_start_embedder_stack_state_scope(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_feedback_vector(
    __location: *mut FeedbackNexus,
    __args: *mut isolate::Isolate,
    __args_2: Handle<FeedbackVector>,
    __args_3: FeedbackSlot,
) -> *mut FeedbackNexus {
    construct_at_with_stack_start_feedback_nexus(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_global_safepoint_scope(
    __location: *mut GlobalSafepointScope,
    __args: *mut isolate::Isolate,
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
    __args_2: usize,
    __args_3: i32,
    __args_4: bool,
) -> *mut EntryInfo {
    memory::construct_at::<EntryInfo>(__location, EntryInfo::new(__args as u32, __args_2, __args_3 as u32, __args_4))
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
    __args_2: *mut OldSpace,
    __args_3: StrongAlias<IsNewGenerationTag, bool>,
    __args_4: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    construct_at_with_stack_start_main_allocator_local_heap(
        __location,
        __args,
        __args_2 as *mut SpaceWithLinearArea,
        __args_3,
        __args_4,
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
    __args_2: *mut Mutex,
) -> *mut ParkedMutexGuard {
    construct_at_with_stack_start_parked_mutex_guard(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_global_safepoint_for_shared_space_isolate_tag(
    __location: *mut SafepointScope,
    __args: *mut isolate::Isolate,
    __args_2: GlobalSafepointForSharedSpaceIsolateTag,
) -> *mut SafepointScope {
    construct_at_with_stack_start_safepoint_scope(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_allocation_type(
    __location: *mut SharedObjectConditionalSafePublishGuard,
    __args: *mut HeapObject,
    __args_2: AllocationType,
) -> *mut SharedObjectConditionalSafePublishGuard {
    memory::construct_at::<SharedObjectConditionalSafePublishGuard>(
        __location,
        SharedObjectConditionalSafePublishGuard::with_allocation(TaggedHeapObject::from_heap_object(__args), __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_serialize_embedder_fields_callback(
    __location: *mut SerializableContext,
    __args: *mut usize,
    __args_2: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializableContext {
    memory::construct_at::<SerializableContext>(
        __location,
        SerializableContext::with_handle_location(__args, *__args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_isolate(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
    __args_2: *mut isolate::Isolate,
) -> *mut TimedHistogramScope {
    memory::construct_at::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, __args_2, std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_timed_histogram_scope(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
) -> *mut TimedHistogramScope {
    memory::construct_at::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, std::ptr::null_mut::<isolate::Isolate>(), std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ref_utf8_external_streaming_stream_chunk(
    __location: *mut Utf8ExternalStreamingStreamChunk,
    __args: *const u8,
    __args_2: usize,
    __args_3: *mut StreamPosition,
) -> *mut Utf8ExternalStreamingStreamChunk {
    memory::construct_at::<Utf8ExternalStreamingStreamChunk>(
        __location,
        Utf8ExternalStreamingStreamChunk::new(__args, __args_2, *__args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_i8_array(
    __location: *mut Zone,
    __args: *mut AccountingAllocator,
    __args_2: *const [i8; 22],
) -> *mut Zone {
    construct_at_with_stack_start_zone(__location, __args, __args_2 as *const i8)
}

#[inline]
pub unsafe fn __construct_at_zone_bool(
    __location: *mut ZoneList<bool>,
    __args: i32,
    __args_2: *mut Zone,
) -> *mut ZoneList<bool> {
    memory::construct_at::<ZoneList<bool>>(__location, ZoneList::<bool>::new_bool(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_i32_zone_map(
    __location: *mut ZoneMapLess<i32, i32>,
    __args: *mut Zone,
) -> *mut ZoneMapLess<i32, i32> {
    construct_at_with_stack_start_i32_zone_map(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_variable(
    __location: *mut ZoneVector<pair<Variable, OpIndex>>,
    __args: *mut ZoneVector<pair<Variable, OpIndex>>,
) -> *mut ZoneVector<pair<Variable, OpIndex>> {
    construct_at_5::<ZoneVector<pair<Variable, OpIndex>>, *const ZoneVector<pair<Variable, OpIndex>>>(
        __location, __args,
    )
}

#[inline]
pub unsafe fn __construct_at_str(
    __location: *mut ZoneVector<u8>,
    __args: *const u8,
    __args_2: *const u8,
    __args_3: *mut Zone,
) -> *mut ZoneVector<u8> {
    memory::construct_at::<ZoneVector<u8>>(__location, ZoneVector::<u8>::with_first_str(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_bytecode_array(
    __location: *mut BytecodeOffsetIterator,
    __args: Handle<TrustedByteArray>,
    __args_2: Handle<BytecodeArray>,
) -> *mut BytecodeOffsetIterator {
    construct_at_with_stack_start_bytecode_offset_iterator(__location, __args, __args_2)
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
pub unsafe fn __construct_at_op_index(__location: *mut OpIndex, __args: V<Word32>) -> *mut OpIndex {
    memory::construct_at::<OpIndex>(__location, __args.base)
}

#[inline]
pub unsafe fn __construct_at_turboshaft_pipeline_kind(
    __location: *mut PipelineData,
    __args: *mut ZoneStats,
    __args_2: TurboshaftPipelineKind,
    __args_3: *mut isolate::Isolate,
    __args_4: *mut OptimizedCompilationInfo,
    __args_5: *mut AssemblerOptions,
    __args_6: i32,
) -> *mut PipelineData {
    construct_at_with_stack_start_pipeline_data(__location, __args, __args_2, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_zone_use_map(
    __location: *mut UseMap,
    __args: *mut Graph,
    __args_2: *mut Zone,
) -> *mut UseMap {
    construct_at_with_stack_start_use_map(__location, __args, __args_2)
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
    __args_2: *mut Scope,
    __args_3: Register,
) -> *mut BytecodeGeneratorContextScope {
    construct_at_with_stack_start_context_scope(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_value_node(
    __location: *mut LoopInvariantPropertyFilter,
    __args: *const LoopEffects,
    __args_2: *mut ZoneSet<*mut ValueNode>,
    __args_3: *mut KnownNodeAspects,
) -> *mut LoopInvariantPropertyFilter {
    memory::construct_at::<LoopInvariantPropertyFilter>(
        __location,
        LoopInvariantPropertyFilter::new(__args, __args_2, __args_3),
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
pub unsafe fn __construct_at_wasm_compilation_unit(
    __location: *mut NonblockingPriorityUnit,
    __args: usize,
    __args_2: WasmCompilationUnit,
) -> *mut NonblockingPriorityUnit {
    memory::construct_at::<NonblockingPriorityUnit>(__location, NonblockingPriorityUnit::new(__args as i32, __args_2))
}

#[inline]
pub unsafe fn __construct_at_no_validation_tag(
    __location: *mut TraceFunctionExit,
    __args: *mut LiftoffCompiler,
    __args_2: *mut WasmFullDecoderLiftoffCompiler,
) -> *mut TraceFunctionExit {
    construct_at_with_stack_start_trace_function_exit(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_native_module_wire_bytes_storage(
    __location: *mut NativeModuleWireBytesStorage,
    __args: *mut shared_ptr<UniqueArray<u8, *const u8>>,
) -> *mut NativeModuleWireBytesStorage {
    construct_at_u8(__location, __args)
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
    __args_2: Option<unsafe fn() -> f64>,
) -> *mut DefaultForegroundTaskRunner {
    construct_at_with_stack_start_default_foreground_task_runner(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_fn_default_worker_threads_task_runner(
    __location: *mut DefaultWorkerThreadsTaskRunner,
    __args: i32,
    __args_2: Option<unsafe fn() -> f64>,
    __args_3: ThreadPriority,
) -> *mut DefaultWorkerThreadsTaskRunner {
    construct_at_with_stack_start_default_worker_threads_task_runner(__location, __args as u32, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i32_ref_injected_script(
    __location: *mut InjectedScript,
    __args: *mut InspectedContext,
    __args_2: i32,
) -> *mut InjectedScript {
    construct_at_with_stack_start_injected_script(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_usize_ref_string16(
    __location: *mut String16,
    __args: *const i8,
    __args_2: usize,
) -> *mut String16 {
    construct_at_with_stack_start_string16_usize(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_i32_ref_v8_debugger_barrier(
    __location: *mut V8DebuggerBarrier,
    __args: *mut V8InspectorClient,
    __args_2: i32,
) -> *mut V8DebuggerBarrier {
    construct_at_with_stack_start_v8_debugger_barrier(__location, __args, __args_2)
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
pub unsafe fn __destroy_at_localized_number_formatter(__loc: *mut LocalizedNumberFormatter) { dispose_27(__loc); }

#[inline]
pub unsafe fn __destroy_at_i32(__loc: *mut pair<i32, MapV8InspectorSessionImpl>) {
    pair::<i32, MapV8InspectorSessionImpl>::destroy_i32_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string(__loc: *mut pair<string, MeasureUnit>) {
    pair::<string, MeasureUnit>::destroy_measure_unit(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_2(__loc: *mut PairStringBasicStringCalendar) {
    PairStringBasicStringCalendar::destroy_calendar(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_3(__loc: *mut PairStringBasicStringDateTimePatternGenerator) {
    PairStringBasicStringDateTimePatternGenerator::destroy_date_time_pattern_generator(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_4(__loc: *mut PairStringBasicStringSimpleDateFormat) {
    PairStringBasicStringSimpleDateFormat::destroy_simple_date_format(__loc);
}

#[inline]
pub unsafe fn __destroy_at_builtin(__loc: *mut pair<Builtin, UnorderedMapBuiltin>) {
    pair::<Builtin, UnorderedMapBuiltin>::destroy_i32_unordered_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_builtin_2(__loc: *mut pair<Builtin, CallProbabilities>) {
    pair::<Builtin, CallProbabilities>::destroy_call_probabilities(__loc);
}

#[inline]
pub unsafe fn __destroy_at_instance_type(__loc: *mut pair<InstanceType, UnorderedMapI32String>) {
    pair::<InstanceType, UnorderedMapI32String>::destroy_string_unordered_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ephemeron_hash_table(__loc: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) {
    pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::destroy_i32_flat_hash_set(__loc);
}

#[inline]
pub unsafe fn __destroy_at_thread(__loc: *mut thread) { dispose_46(__loc); }

#[inline]
pub unsafe fn __destroy_at_heap_object(__loc: *mut UnorderedMapMap) { UnorderedMapMap::destroy(__loc); }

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
    __alloc: *mut allocator<pair<Global<Context>, *const i8>>,
    mut __first: *mut pair<Global<Context>, *const i8>,
    __last: *mut pair<Global<Context>, *const i8>,
) {
    while __first != __last {
        AllocatorTraitsContext::destroy_pair_2::<Global<Context>, *const i8>(*__alloc, __first);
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

impl __destruct_n {
    #[inline]
    pub unsafe fn __process(this: *mut Self, mut __p: *mut PairU8SpanDomainDispatcher, p2: false_type) {
        let mut i: usize = 0;
        while i < (*this).__size {
            PairU8SpanDomainDispatcher::destroy::<(), 0>(__p);
            i += 1;
            __p = __p.add(1);
        }
    }

    #[inline]
    pub unsafe fn __incr(this: *mut Self) { Self::__incr_with_false_type(this, rt::zeroed!(false_type)); }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut PairU8SpanDomainDispatcher) {
        Self::__process(this, __p, rt::zeroed!(false_type));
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
    pub unsafe fn new_i8_array(__p: *mut i8, __d: DefaultDeleteArray<[i8; 0]>, __a: allocator<[i8; 0]>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_I8_PTR_VTABLE);
        this
    }
}

impl SharedPtrPointerIncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule(
        __p: *mut IncrementalMarkingSchedule,
        __d: default_delete<IncrementalMarkingSchedule>,
        __a: allocator<IncrementalMarkingSchedule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_INCREMENTAL_MARKING_SCHEDULE_VTABLE);
        this
    }
}

impl SharedPtrPointerBreakIterator {
    #[inline]
    pub unsafe fn new_break_iterator(
        __p: *mut BreakIterator,
        __d: default_delete<BreakIterator>,
        __a: allocator<BreakIterator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_BREAK_ITERATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_break_iterator(this: *mut Self) {
        default_delete::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }.call_break_iterator((*this).__ptr);
    }
}

impl SharedPtrPointerCollator {
    #[inline]
    pub unsafe fn new_collator(__p: *mut Collator, __d: default_delete<Collator>, __a: allocator<Collator>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_COLLATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_collator(this: *mut Self) {
        default_delete::<Collator> { _empty: 0, _of: std::marker::PhantomData }.call_collator((*this).__ptr);
    }
}

impl SharedPtrPointerDateIntervalFormat {
    #[inline]
    pub unsafe fn new_date_interval_format(
        __p: *mut DateIntervalFormat,
        __d: default_delete<DateIntervalFormat>,
        __a: allocator<DateIntervalFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_DATE_INTERVAL_FORMAT_VTABLE);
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
    pub unsafe fn new_list_formatter(
        __p: *mut ListFormatter,
        __d: shared_ptr_shared_ptr_default_delete<ListFormatter, ListFormatter>,
        __a: allocator<ListFormatter>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_LIST_FORMATTER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_list_formatter(this: *mut Self) {
        default_delete::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }.call_list_formatter((*this).__ptr);
    }
}

impl SharedPtrPointerLocale {
    #[inline]
    pub unsafe fn new_locale(
        __p: *mut Locale,
        __d: shared_ptr_shared_ptr_default_delete<Locale, Locale>,
        __a: allocator<Locale>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_LOCALE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_locale(this: *mut Self) {
        default_delete::<Locale> { _empty: 0, _of: std::marker::PhantomData }.call_locale((*this).__ptr);
    }
}

impl SharedPtrPointerSimpleDateFormat {
    #[inline]
    pub unsafe fn new_simple_date_format(
        __p: *mut SimpleDateFormat,
        __d: default_delete<SimpleDateFormat>,
        __a: allocator<SimpleDateFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_SIMPLE_DATE_FORMAT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_simple_date_format(this: *mut Self) {
        default_delete::<SimpleDateFormat> { _empty: 0, _of: std::marker::PhantomData }
            .call_simple_date_format((*this).__ptr);
    }
}

impl SharedPtrPointerI8EmptyState {
    #[inline]
    pub unsafe fn new_i8(
        __p: *mut __empty_state,
        __d: shared_ptr_shared_ptr_default_delete<__empty_state, __empty_state>,
        __a: allocator<__empty_state>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_I8_EMPTY_STATE_VTABLE);
        this
    }
}

impl SharedPtrPointerU8 {
    #[inline]
    pub unsafe fn new_u8(
        __p: *mut vector<u8, allocator<u8>>,
        __d: SharedPtrSharedPtrDefaultDeleteU8,
        __a: allocator<vector<u8, allocator<u8>>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_U8_VTABLE);
        this
    }
}

impl SharedPtrPointerDuration {
    #[inline]
    pub unsafe fn new_duration(__p: *mut Duration, __d: default_delete<Duration>, __a: allocator<Duration>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_DURATION_VTABLE);
        this
    }
}

impl SharedPtrPointerInstant {
    #[inline]
    pub unsafe fn new_instant(__p: *mut Instant, __d: default_delete<Instant>, __a: allocator<Instant>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_INSTANT_VTABLE);
        this
    }
}

impl SharedPtrPointerPlainDate {
    #[inline]
    pub unsafe fn new_plain_date(
        __p: *mut PlainDate,
        __d: default_delete<PlainDate>,
        __a: allocator<PlainDate>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLAIN_DATE_VTABLE);
        this
    }
}

impl SharedPtrPointerPlainDateTime {
    #[inline]
    pub unsafe fn new_plain_date_time(
        __p: *mut PlainDateTime,
        __d: default_delete<PlainDateTime>,
        __a: allocator<PlainDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLAIN_DATE_TIME_VTABLE);
        this
    }
}

impl SharedPtrPointerPlainMonthDay {
    #[inline]
    pub unsafe fn new_plain_month_day(
        __p: *mut PlainMonthDay,
        __d: default_delete<PlainMonthDay>,
        __a: allocator<PlainMonthDay>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLAIN_MONTH_DAY_VTABLE);
        this
    }
}

impl SharedPtrPointerPlainTime {
    #[inline]
    pub unsafe fn new_plain_time(
        __p: *mut PlainTime,
        __d: default_delete<PlainTime>,
        __a: allocator<PlainTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLAIN_TIME_VTABLE);
        this
    }
}

impl SharedPtrPointerPlainYearMonth {
    #[inline]
    pub unsafe fn new_plain_year_month(
        __p: *mut PlainYearMonth,
        __d: default_delete<PlainYearMonth>,
        __a: allocator<PlainYearMonth>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLAIN_YEAR_MONTH_VTABLE);
        this
    }
}

impl SharedPtrPointerZonedDateTime {
    #[inline]
    pub unsafe fn new_zoned_date_time(
        __p: *mut ZonedDateTime,
        __d: default_delete<ZonedDateTime>,
        __a: allocator<ZonedDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_ZONED_DATE_TIME_VTABLE);
        this
    }
}

impl SharedPtrPointerVirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn new_virtual_address_space_page_allocator(
        __p: *mut VirtualAddressSpacePageAllocator,
        __d: default_delete<VirtualAddressSpacePageAllocator>,
        __a: allocator<VirtualAddressSpacePageAllocator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE);
        this
    }
}

impl SharedPtrPointerAsyncCompilationResolver {
    #[inline]
    pub unsafe fn new_compilation_result_resolver(
        __p: *mut AsyncCompilationResolver,
        __d: shared_ptr_shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
        __a: allocator<AsyncCompilationResolver>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_ASYNC_COMPILATION_RESOLVER_VTABLE);
        this
    }
}

impl SharedPtrPointerBackingStore_2 {
    #[inline]
    pub unsafe fn new_backing_store(
        __p: *mut BackingStore,
        __d: default_delete<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_BACKING_STORE_VTABLE);
        this
    }
}

impl SharedPtrPointerCompilationStatistics {
    #[inline]
    pub unsafe fn new_compilation_statistics(
        __p: *mut CompilationStatistics,
        __d: shared_ptr_shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
        __a: allocator<CompilationStatistics>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_COMPILATION_STATISTICS_VTABLE);
        this
    }
}

impl SharedPtrPointerCoverage {
    #[inline]
    pub unsafe fn new_coverage(__p: *mut Coverage, __d: default_delete<Coverage>, __a: allocator<Coverage>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_COVERAGE_VTABLE);
        this
    }
}

impl SharedPtrPointerDisplayNamesInternal {
    #[inline]
    pub unsafe fn new_display_names_internal(
        __p: *mut DisplayNamesInternal,
        __d: shared_ptr_shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
        __a: allocator<DisplayNamesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_DISPLAY_NAMES_INTERNAL_VTABLE);
        this
    }
}

impl SharedPtrPointerPluralRulesInternal {
    #[inline]
    pub unsafe fn new_plural_rules_internal(
        __p: *mut PluralRulesInternal,
        __d: default_delete<PluralRulesInternal>,
        __a: allocator<PluralRulesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_PLURAL_RULES_INTERNAL_VTABLE);
        this
    }
}

impl SharedPtrPointerJSHeapBroker {
    #[inline]
    pub unsafe fn new_js_heap_broker(
        __p: *mut JSHeapBroker,
        __d: shared_ptr_shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
        __a: allocator<JSHeapBroker>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_JS_HEAP_BROKER_VTABLE);
        this
    }
}

impl __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>> {
    #[inline]
    pub unsafe fn new_fast_api_data(
        __p: *mut FastApiData,
        __d: SharedPtrSharedPtrDefaultDeleteArray,
        __a: allocator<FastApiData>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_FAST_API_DATA_VTABLE);
        this
    }
}

impl SharedPtrPointerNativeModule {
    #[inline]
    pub unsafe fn new_native_module(
        __p: *mut NativeModule,
        __d: shared_ptr_shared_ptr_default_delete<NativeModule, NativeModule>,
        __a: allocator<NativeModule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_NATIVE_MODULE_VTABLE);
        this
    }
}

impl SharedPtrPointerStreamingDecoder {
    #[inline]
    pub unsafe fn new_streaming_decoder(
        __p: *mut StreamingDecoder,
        __d: default_delete<StreamingDecoder>,
        __a: allocator<StreamingDecoder>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_STREAMING_DECODER_VTABLE);
        this
    }
}

impl SharedPtrPointerAwaitPromiseCallback {
    #[inline]
    pub unsafe fn new_await_promise_callback(
        __p: *mut EvaluateCallbackWrapper<AwaitPromiseCallback>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<AwaitPromiseCallback>>,
        __a: allocator<EvaluateCallbackWrapper<AwaitPromiseCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_AWAIT_PROMISE_CALLBACK_VTABLE);
        this
    }
}

impl SharedPtrPointerCallFunctionOnCallback {
    #[inline]
    pub unsafe fn new_call_function_on_callback(
        __p: *mut EvaluateCallbackWrapper<CallFunctionOnCallback>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<CallFunctionOnCallback>>,
        __a: allocator<EvaluateCallbackWrapper<CallFunctionOnCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_CALL_FUNCTION_ON_CALLBACK_VTABLE);
        this
    }
}

impl SharedPtrPointerEvaluateCallback {
    #[inline]
    pub unsafe fn new_evaluate_callback(
        __p: *mut EvaluateCallbackWrapper<BackendEvaluateCallback>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<BackendEvaluateCallback>>,
        __a: allocator<EvaluateCallbackWrapper<BackendEvaluateCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_EVALUATE_CALLBACK_VTABLE);
        this
    }
}

impl SharedPtrPointerRunScriptCallback {
    #[inline]
    pub unsafe fn new_run_script_callback(
        __p: *mut EvaluateCallbackWrapper<RunScriptCallback>,
        __d: shared_ptr_shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<RunScriptCallback>>,
        __a: allocator<EvaluateCallbackWrapper<RunScriptCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_RUN_SCRIPT_CALLBACK_VTABLE);
        this
    }
}

impl SharedPtrPointerAsyncStackTrace {
    #[inline]
    pub unsafe fn new_async_stack_trace(
        __p: *mut AsyncStackTrace,
        __d: shared_ptr_shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
        __a: allocator<AsyncStackTrace>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_ASYNC_STACK_TRACE_VTABLE);
        this
    }
}

impl SharedPtrPointerInspectedContext {
    #[inline]
    pub unsafe fn new_inspected_context(
        __p: *mut InspectedContext,
        __d: shared_ptr_shared_ptr_default_delete<InspectedContext, InspectedContext>,
        __a: allocator<InspectedContext>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_INSPECTED_CONTEXT_VTABLE);
        this
    }
}

impl SharedPtrPointerV8DebuggerScript {
    #[inline]
    pub unsafe fn new_v8_debugger_script(
        __p: *mut V8DebuggerScript,
        __d: default_delete<V8DebuggerScript>,
        __a: allocator<V8DebuggerScript>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_V8_DEBUGGER_SCRIPT_VTABLE);
        this
    }
}

impl SharedPtrPointerCancelToken {
    #[inline]
    pub unsafe fn new_cancel_token(
        __p: *mut CancelToken,
        __d: shared_ptr_shared_ptr_default_delete<CancelToken, CancelToken>,
        __a: allocator<CancelToken>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_CANCEL_TOKEN_VTABLE);
        this
    }
}

impl SharedPtrPointerV8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new_v8_inspector_session_impl(
        __p: *mut V8InspectorSessionImpl,
        __d: shared_ptr_shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
        __a: allocator<V8InspectorSessionImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE);
        this
    }
}

impl SharedPtrPointerV8StackTraceImpl {
    #[inline]
    pub unsafe fn new_v8_stack_trace_impl(
        __p: *mut V8StackTraceImpl,
        __d: default_delete<V8StackTraceImpl>,
        __a: allocator<V8StackTraceImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE);
        this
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
    SharedPtrPointerI8Ptr::__on_zero_shared_5(p0)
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
    SharedPtrPointerIncrementalMarkingSchedule::__on_zero_shared_4(p0)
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

unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable_destroy(p0: *mut SharedPtrPointerI8EmptyState) {
    SharedPtrPointerI8EmptyState::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable_delete(p0: *mut SharedPtrPointerI8EmptyState) {
    SharedPtrPointerI8EmptyState::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared(p0: *mut SharedPtrPointerI8EmptyState) {
    SharedPtrPointerI8EmptyState::__on_zero_shared(p0)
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
    SharedPtrPointerI8EmptyState::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_I8_EMPTY_STATE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableI8EmptyState>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableI8EmptyState {
            destroy: shared_ptr_pointer_i8_empty_state_vtable_destroy,
            delete: shared_ptr_pointer_i8_empty_state_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_i8_empty_state_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_i8_empty_state_vtable___on_zero_shared_weak,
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
    SharedPtrPointerU8::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerDuration::__on_zero_shared_3(p0)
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
    SharedPtrPointerInstant::__on_zero_shared_3(p0)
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
    SharedPtrPointerPlainDate::__on_zero_shared_3(p0)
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
    SharedPtrPointerPlainDateTime::__on_zero_shared_3(p0)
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
    SharedPtrPointerPlainMonthDay::__on_zero_shared_3(p0)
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
    SharedPtrPointerPlainTime::__on_zero_shared_3(p0)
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
    SharedPtrPointerPlainYearMonth::__on_zero_shared_3(p0)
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
    SharedPtrPointerZonedDateTime::__on_zero_shared_3(p0)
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
#[cfg(not(feature = "libv8.so"))]
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::__on_zero_shared(p0)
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
#[cfg(not(feature = "libv8.so"))]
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
    SharedPtrPointerAsyncCompilationResolver::__on_zero_shared(p0)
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
    SharedPtrPointerBackingStore_2::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerCompilationStatistics::__on_zero_shared_6::<Malloced>(p0)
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
    SharedPtrPointerCoverage::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerDisplayNamesInternal::__on_zero_shared(p0)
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
    SharedPtrPointerPluralRulesInternal::__on_zero_shared(p0)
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
    SharedPtrPointerJSHeapBroker::__on_zero_shared_2::<()>(p0)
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

unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_destroy(
    p0: *mut __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    __shared_ptr_pointer::<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_delete(
    p0: *mut __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    __shared_ptr_pointer::<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    __shared_ptr_pointer::<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>::__on_zero_shared_5(p0)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___get_deleter(
    p0: *const __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_pointer<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>,
) {
    __shared_ptr_pointer::<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_FAST_API_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtable<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtable::<*mut FastApiData, SharedPtrSharedPtrDefaultDeleteArray, allocator<FastApiData>> {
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
    SharedPtrPointerNativeModule::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerStreamingDecoder::__on_zero_shared(p0)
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
    SharedPtrPointerAwaitPromiseCallback::__on_zero_shared(p0)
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
    SharedPtrPointerCallFunctionOnCallback::__on_zero_shared(p0)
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
    SharedPtrPointerEvaluateCallback::__on_zero_shared(p0)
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
    SharedPtrPointerRunScriptCallback::__on_zero_shared(p0)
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
    SharedPtrPointerAsyncStackTrace::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerInspectedContext::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerV8DebuggerScript::__on_zero_shared_2::<()>(p0)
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
    SharedPtrPointerCancelToken::__on_zero_shared_2::<()>(p0)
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
#[cfg(not(feature = "libv8.so"))]
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::__on_zero_shared(p0)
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
#[cfg(not(feature = "libv8.so"))]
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
#[cfg(not(feature = "libv8.so"))]
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8StackTraceImpl,
) {
    SharedPtrPointerV8StackTraceImpl::__on_zero_shared(p0)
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
#[cfg(not(feature = "libv8.so"))]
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

impl __shared_ptr_emplace<bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<bool>, __args: bool) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_BOOL_VTABLE);
        allocator_traits::<allocator<bool>>::construct_ref_3::<allocator<bool>, bool>(
            allocator::<bool> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<RelativeDateTimeFormatter> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<RelativeDateTimeFormatter>,
        __args: *mut Locale,
        __args_2: *mut NumberFormat,
        __args_3: UDateRelativeDateTimeFormatterStyle,
        __args_4: UDisplayContext,
        __args_5: *mut UErrorCode,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE);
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
            __args_2,
            __args_3,
            __args_4,
            __args_5,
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

impl __shared_ptr_emplace<LocalizedNumberFormatter> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<LocalizedNumberFormatter>,
        __args: *mut LocalizedNumberFormatter,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE);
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

impl __shared_ptr_emplace<string> {
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __a: allocator<string>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_STRING_VTABLE);
        allocator_traits::<allocator<string>>::construct_allocator(
            allocator::<string> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<vector<u8, allocator<u8>>>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE);
        AllocatorTraitsU8Vector::construct_allocator(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn construct_str(
        this: *mut Self,
        __a: allocator<vector<u8, allocator<u8>>>,
        __args: __wrap_iter<*const u8>,
        __args_2: __wrap_iter<*const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE);
        AllocatorTraitsU8Vector::construct_ptr_ref::<
            allocator<vector<u8, allocator<u8>>>,
            vector<u8, allocator<u8>>,
            __wrap_iter<*const u8>,
            __wrap_iter<*const u8>,
            __wrap_iter<*const u8>,
            __wrap_iter<*const u8>,
        >(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_u8(
        this: *mut Self,
        __a: allocator<vector<u8, allocator<u8>>>,
        __args: *mut vector<u8, allocator<u8>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE);
        AllocatorTraitsU8Vector::construct::<
            vector<u8, allocator<u8>>,
            *mut vector<u8, allocator<u8>>,
            (),
            false,
            (),
            (),
            false,
        >(
            allocator::<vector<u8, allocator<u8>>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE);
        AllocatorTraitsFlexibleExternalSourceStreamChunk::construct_allocator(
            allocator::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<VectorChunkedStreamChunk> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<VectorChunkedStreamChunk>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE);
        allocator_traits::<allocator<VectorChunkedStreamChunk>>::construct_allocator(
            allocator::<VectorChunkedStreamChunk> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<VectorChunkedStreamChunk_2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<VectorChunkedStreamChunk_2>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE);
        allocator_traits::<allocator<VectorChunkedStreamChunk_2>>::construct_allocator(
            allocator::<VectorChunkedStreamChunk_2> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE);
        AllocatorTraitsUtf8ExternalStreamingStreamChunk::construct_allocator(
            allocator::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<Global<Value>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<Global<Value>>,
        __args: *mut Isolate,
        __args_2: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VALUE_VTABLE);
        allocator_traits::<allocator<Global<Value>>>::construct_ptr_ref::<
            allocator<Global<Value>>,
            Global<Value>,
            *mut Isolate,
            Local<Value>,
            *mut *mut Isolate,
            *mut Local<Value>,
        >(
            allocator::<Global<Value>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<ImplResolver> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<ImplResolver>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE);
        allocator_traits::<allocator<ImplResolver>>::construct_allocator(
            allocator::<ImplResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmStreaming> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<WasmStreaming>,
        __args: *mut unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE);
        allocator_traits::<allocator<WasmStreaming>>::construct_unique_ptr_2::<WasmStreamingImpl>(
            allocator::<WasmStreaming> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<UniqueArray<u8, *const u8>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<UniqueArray<u8, *const u8>>,
        __args: *mut UniqueArray<u8, *const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_U8_UNIQUE_ARRAY_VTABLE);
        allocator_traits::<allocator<UniqueArray<u8, *const u8>>>::construct_unique_array(
            allocator::<UniqueArray<u8, *const u8>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<AsyncCompilationResolver>,
        __args: *mut Isolate,
        __args_2: Local<Context>,
        __args_3: Local<PromiseResolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE);
        allocator_traits::<allocator<AsyncCompilationResolver>>::construct_ref_7::<
            allocator<AsyncCompilationResolver>,
            AsyncCompilationResolver,
            *mut Isolate,
            Local<Context>,
            Local<PromiseResolver>,
            *mut *mut Isolate,
            *mut Local<Context>,
            *mut Local<PromiseResolver>,
            (),
            0,
        >(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<AsyncInstantiateCompileResultResolver> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<AsyncInstantiateCompileResultResolver>,
        __args: *mut Isolate,
        __args_2: Local<Context>,
        __args_3: Local<PromiseResolver>,
        __args_4: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE);
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::construct_0_allocator::<
            *mut Isolate,
            Local<Context>,
            Local<PromiseResolver>,
            Local<Value>,
            *mut *mut Isolate,
            *mut Local<Context>,
            *mut Local<PromiseResolver>,
            Local<Value>,
        >(
            allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<CodeCacheForTesting> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<CodeCacheForTesting>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE);
        allocator_traits::<allocator<CodeCacheForTesting>>::construct_allocator(
            allocator::<CodeCacheForTesting> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<CppgcPlatformAdapter> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<CppgcPlatformAdapter>, __args: *mut Platform) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE);
        allocator_traits::<allocator<CppgcPlatformAdapter>>::construct::<
            CppgcPlatformAdapter,
            *mut Platform,
            (),
            false,
            (),
            (),
            false,
        >(
            allocator::<CppgcPlatformAdapter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DefaultInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<DefaultInSandboxAllocator>, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE);
        allocator_traits::<allocator<DefaultInSandboxAllocator>>::construct_sandbox(
            allocator::<DefaultInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<Counters> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<Counters>, __args: *mut isolate::Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_COUNTERS_VTABLE);
        allocator_traits::<allocator<Counters>>::construct_allocator_15::<isolate::Isolate>(
            allocator::<Counters> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<FutexManagedObjectWaitList> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<FutexManagedObjectWaitList>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE);
        allocator_traits::<allocator<FutexManagedObjectWaitList>>::construct_allocator(
            allocator::<FutexManagedObjectWaitList> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<IcuBreakIteratorWithText> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE);
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_unique_ptr_2::<BreakIterator>(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut isolate::Isolate,
        __args_2: *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>,
        __args_3: *mut DirectHandle<String>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE);
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_allocator_16::<
            IcuBreakIteratorWithText,
            *mut isolate::Isolate,
            *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>,
            *mut DirectHandle<String>,
            *mut *mut isolate::Isolate,
            unique_ptr<BreakIterator, default_delete<BreakIterator>>,
            *mut DirectHandle<String>,
        >(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<OperationsBarrier> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<OperationsBarrier>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE);
        allocator_traits::<allocator<OperationsBarrier>>::construct_allocator_2::<0>(
            allocator::<OperationsBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmDispatchTableData> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<WasmDispatchTableData>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE);
        allocator_traits::<allocator<WasmDispatchTableData>>::construct_allocator(
            allocator::<WasmDispatchTableData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<OsrHelper> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<OsrHelper>, __args: *mut OptimizedCompilationInfo) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE);
        allocator_traits::<allocator<OsrHelper>>::construct_osr_helper(
            allocator::<OsrHelper> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<Recorder> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<Recorder>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_RECORDER_VTABLE);
        allocator_traits::<allocator<Recorder>>::construct_allocator_2::<0>(
            allocator::<Recorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<NativeModuleWireBytesStorage> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<NativeModuleWireBytesStorage>,
        __args: *mut shared_ptr<UniqueArray<u8, *const u8>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE);
        allocator_traits::<allocator<NativeModuleWireBytesStorage>>::construct_native_module_wire_bytes_storage(
            allocator::<NativeModuleWireBytesStorage> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<SectionBuffer> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<SectionBuffer>,
        __args: u32,
        __args_2: u8,
        __args_3: usize,
        __args_4: ConstVector<u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE);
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
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<WasmModule> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<WasmModule>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE);
        allocator_traits::<allocator<WasmModule>>::construct_allocator_3(
            allocator::<WasmModule> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmModuleCoverageData> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<WasmModuleCoverageData>, __args: u32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE);
        allocator_traits::<allocator<WasmModuleCoverageData>>::construct_wasm_module_coverage_data(
            allocator::<WasmModuleCoverageData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DefaultForegroundTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<DefaultForegroundTaskRunner>,
        __args: IdleTaskSupport,
        __args_2: Option<unsafe fn() -> f64>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE);
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::construct_ptr_ref::<
            allocator<DefaultForegroundTaskRunner>,
            DefaultForegroundTaskRunner,
            IdleTaskSupport,
            Option<unsafe fn() -> f64>,
            *mut IdleTaskSupport,
            Option<unsafe fn() -> f64>,
        >(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<DefaultWorkerThreadsTaskRunner>,
        __args: i32,
        __args_2: Option<unsafe fn() -> f64>,
        __args_3: ThreadPriority,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE);
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::construct_ref_7::<
            allocator<DefaultWorkerThreadsTaskRunner>,
            DefaultWorkerThreadsTaskRunner,
            i32,
            Option<unsafe fn() -> f64>,
            ThreadPriority,
            *const i32,
            Option<unsafe fn() -> f64>,
            ThreadPriority,
            (),
            0,
        >(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<InjectedScript> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<InjectedScript>,
        __args: *mut InspectedContext,
        __args_2: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE);
        allocator_traits::<allocator<InjectedScript>>::construct_ptr_ref::<
            allocator<InjectedScript>,
            InjectedScript,
            *mut InspectedContext,
            i32,
            *mut InspectedContext,
            *mut i32,
        >(
            allocator::<InjectedScript> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<StackFrame> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<StackFrame>,
        __args: *mut String16,
        __args_2: i32,
        __args_3: *mut String16,
        __args_4: i32,
        __args_5: i32,
        __args_6: bool,
        __args_7: bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE);
        allocator_traits::<allocator<StackFrame>>::construct_ref_0::<String16, *mut String16, i32, i32, bool, bool>(
            allocator::<StackFrame> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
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
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<V8DebuggerBarrier>,
        __args: *mut V8InspectorClient,
        __args_2: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE);
        allocator_traits::<allocator<V8DebuggerBarrier>>::construct_ptr_ref::<
            allocator<V8DebuggerBarrier>,
            V8DebuggerBarrier,
            *mut V8InspectorClient,
            i32,
            *mut *mut V8InspectorClient,
            *mut i32,
        >(
            allocator::<V8DebuggerBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<AsyncCallbacks> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<AsyncCallbacks>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE);
        allocator_traits::<allocator<AsyncCallbacks>>::construct_allocator_2::<0>(
            allocator::<AsyncCallbacks> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_bool_vtable_destroy(p0: *mut __shared_ptr_emplace<bool>) {
    __shared_ptr_emplace::<bool>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable_delete(p0: *mut __shared_ptr_emplace<bool>) {
    __shared_ptr_emplace::<bool>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<bool>) {
    __shared_ptr_emplace::<bool>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<bool>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<bool>) {
    __shared_ptr_emplace::<bool>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_BOOL_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<RelativeDateTimeFormatter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable_delete(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter>,
) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter>::__on_zero_shared_relative_date_time_formatter(p0)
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
    __shared_ptr_emplace::<RelativeDateTimeFormatter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<RelativeDateTimeFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<LocalizedNumberFormatter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable_delete(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    __shared_ptr_emplace::<LocalizedNumberFormatter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter>,
) {
    __shared_ptr_emplace::<LocalizedNumberFormatter>::__on_zero_shared_localized_number_formatter(p0)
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
    __shared_ptr_emplace::<LocalizedNumberFormatter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<LocalizedNumberFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<LocalizedNumberFormatter> {
        destroy: shared_ptr_emplace_localized_number_formatter_vtable_destroy,
        delete: shared_ptr_emplace_localized_number_formatter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_localized_number_formatter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_string_vtable_destroy(p0: *mut __shared_ptr_emplace<string>) {
    __shared_ptr_emplace::<string>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable_delete(p0: *mut __shared_ptr_emplace<string>) {
    __shared_ptr_emplace::<string>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<string>) {
    __shared_ptr_emplace::<string>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<string>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<string>) {
    __shared_ptr_emplace::<string>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_STRING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<vector<u8, allocator<u8>>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable_delete(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    __shared_ptr_emplace::<vector<u8, allocator<u8>>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_u8_vector_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<vector<u8, allocator<u8>>>,
) {
    __shared_ptr_emplace::<vector<u8, allocator<u8>>>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<vector<u8, allocator<u8>>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_U8_VECTOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    __shared_ptr_emplace::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<
        vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    >,
) {
    __shared_ptr_emplace::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<
        SharedPtrEmplaceVtable<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<VectorChunkedStreamChunk>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    __shared_ptr_emplace::<VectorChunkedStreamChunk>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk>,
) {
    __shared_ptr_emplace::<VectorChunkedStreamChunk>::__on_zero_shared_3(p0)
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
    __shared_ptr_emplace::<VectorChunkedStreamChunk>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<VectorChunkedStreamChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<VectorChunkedStreamChunk_2>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable_delete(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    __shared_ptr_emplace::<VectorChunkedStreamChunk_2>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<VectorChunkedStreamChunk_2>,
) {
    __shared_ptr_emplace::<VectorChunkedStreamChunk_2>::__on_zero_shared_3(p0)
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
    __shared_ptr_emplace::<VectorChunkedStreamChunk_2>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_delete(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    __shared_ptr_emplace::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<
        vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
    >,
) {
    __shared_ptr_emplace::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>::__on_zero_shared_3(p0)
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
    __shared_ptr_emplace::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<
        SharedPtrEmplaceVtable<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<Global<Value>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable_delete(p0: *mut __shared_ptr_emplace<Global<Value>>) {
    __shared_ptr_emplace::<Global<Value>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Global<Value>>) {
    __shared_ptr_emplace::<Global<Value>>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<Global<Value>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VALUE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Global<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<Global<Value>> {
            destroy: shared_ptr_emplace_value_vtable_destroy,
            delete: shared_ptr_emplace_value_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_value_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_value_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_value_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_destroy(p0: *mut __shared_ptr_emplace<ImplResolver>) {
    __shared_ptr_emplace::<ImplResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_delete(p0: *mut __shared_ptr_emplace<ImplResolver>) {
    __shared_ptr_emplace::<ImplResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<ImplResolver>,
) {
    __shared_ptr_emplace::<ImplResolver>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<ImplResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<ImplResolver>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<ImplResolver> {
            destroy: shared_ptr_emplace_impl_resolver_vtable_destroy,
            delete: shared_ptr_emplace_impl_resolver_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_impl_resolver_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_destroy(p0: *mut __shared_ptr_emplace<WasmStreaming>) {
    __shared_ptr_emplace::<WasmStreaming>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_delete(p0: *mut __shared_ptr_emplace<WasmStreaming>) {
    __shared_ptr_emplace::<WasmStreaming>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmStreaming>,
) {
    __shared_ptr_emplace::<WasmStreaming>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<WasmStreaming>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<WasmStreaming>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<WasmStreaming> {
            destroy: shared_ptr_emplace_wasm_streaming_vtable_destroy,
            delete: shared_ptr_emplace_wasm_streaming_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_wasm_streaming_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable_destroy(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8, *const u8>>,
) {
    __shared_ptr_emplace::<UniqueArray<u8, *const u8>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable_delete(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8, *const u8>>,
) {
    __shared_ptr_emplace::<UniqueArray<u8, *const u8>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8, *const u8>>,
) {
    __shared_ptr_emplace::<UniqueArray<u8, *const u8>>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<UniqueArray<u8, *const u8>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_u8_unique_array_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<UniqueArray<u8, *const u8>>,
) {
    __shared_ptr_emplace::<UniqueArray<u8, *const u8>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_U8_UNIQUE_ARRAY_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<UniqueArray<u8, *const u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<UniqueArray<u8, *const u8>> {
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
    __shared_ptr_emplace::<AsyncCompilationResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    __shared_ptr_emplace::<AsyncCompilationResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncCompilationResolver>,
) {
    __shared_ptr_emplace::<AsyncCompilationResolver>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<AsyncCompilationResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<AsyncCompilationResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<CodeCacheForTesting>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable_delete(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    __shared_ptr_emplace::<CodeCacheForTesting>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CodeCacheForTesting>,
) {
    __shared_ptr_emplace::<CodeCacheForTesting>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<CodeCacheForTesting>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CodeCacheForTesting>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<CppgcPlatformAdapter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable_delete(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    __shared_ptr_emplace::<CppgcPlatformAdapter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter>,
) {
    __shared_ptr_emplace::<CppgcPlatformAdapter>::__on_zero_shared_2(p0)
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
    __shared_ptr_emplace::<CppgcPlatformAdapter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CppgcPlatformAdapter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<DefaultInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator>,
) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<DefaultInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultInSandboxAllocator> {
        destroy: shared_ptr_emplace_default_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_counters_vtable_destroy(p0: *mut __shared_ptr_emplace<Counters>) {
    __shared_ptr_emplace::<Counters>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable_delete(p0: *mut __shared_ptr_emplace<Counters>) {
    __shared_ptr_emplace::<Counters>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Counters>) {
    __shared_ptr_emplace::<Counters>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Counters>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Counters>) {
    __shared_ptr_emplace::<Counters>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_COUNTERS_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Counters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<FutexManagedObjectWaitList>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable_delete(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList>,
) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList>::__on_zero_shared_2(p0)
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
    __shared_ptr_emplace::<FutexManagedObjectWaitList>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<FutexManagedObjectWaitList>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<IcuBreakIteratorWithText>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable_delete(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText>,
) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<IcuBreakIteratorWithText>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<IcuBreakIteratorWithText>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<OperationsBarrier>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable_delete(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    __shared_ptr_emplace::<OperationsBarrier>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<OperationsBarrier>,
) {
    __shared_ptr_emplace::<OperationsBarrier>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<OperationsBarrier>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<OperationsBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<WasmDispatchTableData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    __shared_ptr_emplace::<WasmDispatchTableData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmDispatchTableData>,
) {
    __shared_ptr_emplace::<WasmDispatchTableData>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<WasmDispatchTableData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmDispatchTableData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<WasmDispatchTableData> {
        destroy: shared_ptr_emplace_wasm_dispatch_table_data_vtable_destroy,
        delete: shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_dispatch_table_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_destroy(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    __shared_ptr_emplace::<OsrHelper>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_delete(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    __shared_ptr_emplace::<OsrHelper>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<OsrHelper>) {
    __shared_ptr_emplace::<OsrHelper>::__on_zero_shared_2(p0)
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
    __shared_ptr_emplace::<OsrHelper>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<OsrHelper>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<OsrHelper> {
            destroy: shared_ptr_emplace_osr_helper_vtable_destroy,
            delete: shared_ptr_emplace_osr_helper_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_osr_helper_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_osr_helper_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_osr_helper_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_destroy(p0: *mut __shared_ptr_emplace<Recorder>) {
    __shared_ptr_emplace::<Recorder>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_delete(p0: *mut __shared_ptr_emplace<Recorder>) {
    __shared_ptr_emplace::<Recorder>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Recorder>) {
    __shared_ptr_emplace::<Recorder>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Recorder>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Recorder>) {
    __shared_ptr_emplace::<Recorder>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_RECORDER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Recorder>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<NativeModuleWireBytesStorage>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<NativeModuleWireBytesStorage>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage> {
        destroy: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_destroy,
        delete: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_destroy(p0: *mut __shared_ptr_emplace<SectionBuffer>) {
    __shared_ptr_emplace::<SectionBuffer>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_delete(p0: *mut __shared_ptr_emplace<SectionBuffer>) {
    __shared_ptr_emplace::<SectionBuffer>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<SectionBuffer>,
) {
    __shared_ptr_emplace::<SectionBuffer>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<SectionBuffer>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<SectionBuffer>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<SectionBuffer> {
            destroy: shared_ptr_emplace_section_buffer_vtable_destroy,
            delete: shared_ptr_emplace_section_buffer_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_section_buffer_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_section_buffer_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_section_buffer_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_destroy(p0: *mut __shared_ptr_emplace<WasmModule>) {
    __shared_ptr_emplace::<WasmModule>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_delete(p0: *mut __shared_ptr_emplace<WasmModule>) {
    __shared_ptr_emplace::<WasmModule>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<WasmModule>) {
    __shared_ptr_emplace::<WasmModule>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<WasmModule>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<WasmModule>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<WasmModuleCoverageData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    __shared_ptr_emplace::<WasmModuleCoverageData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmModuleCoverageData>,
) {
    __shared_ptr_emplace::<WasmModuleCoverageData>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<WasmModuleCoverageData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmModuleCoverageData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<WasmWrapperHandle>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable_delete(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    __shared_ptr_emplace::<WasmWrapperHandle>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<WasmWrapperHandle>,
) {
    __shared_ptr_emplace::<WasmWrapperHandle>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<WasmWrapperHandle>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_WRAPPER_HANDLE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<WasmWrapperHandle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<DefaultForegroundTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
#[cfg(not(feature = "libv8.so"))]
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<DefaultForegroundTaskRunner>::__on_zero_shared_weak(p0)
}
#[cfg(not(feature = "libv8.so"))]
pub static SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<DefaultJobState>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    __shared_ptr_emplace::<DefaultJobState>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultJobState>,
) {
    __shared_ptr_emplace::<DefaultJobState>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<DefaultJobState>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_JOB_STATE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultJobState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
#[cfg(not(feature = "libv8.so"))]
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner>::__on_zero_shared_weak(p0)
}
#[cfg(not(feature = "libv8.so"))]
pub static SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner> {
        destroy: shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_destroy(p0: *mut __shared_ptr_emplace<InjectedScript>) {
    __shared_ptr_emplace::<InjectedScript>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_delete(p0: *mut __shared_ptr_emplace<InjectedScript>) {
    __shared_ptr_emplace::<InjectedScript>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<InjectedScript>,
) {
    __shared_ptr_emplace::<InjectedScript>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<InjectedScript>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<InjectedScript>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<InjectedScript> {
            destroy: shared_ptr_emplace_injected_script_vtable_destroy,
            delete: shared_ptr_emplace_injected_script_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_injected_script_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_injected_script_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_injected_script_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_destroy(p0: *mut __shared_ptr_emplace<StackFrame>) {
    __shared_ptr_emplace::<StackFrame>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_delete(p0: *mut __shared_ptr_emplace<StackFrame>) {
    __shared_ptr_emplace::<StackFrame>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<StackFrame>) {
    __shared_ptr_emplace::<StackFrame>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<StackFrame>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<StackFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    __shared_ptr_emplace::<V8DebuggerBarrier>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable_delete(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    __shared_ptr_emplace::<V8DebuggerBarrier>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<V8DebuggerBarrier>,
) {
    __shared_ptr_emplace::<V8DebuggerBarrier>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<V8DebuggerBarrier>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<V8DebuggerBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<V8DebuggerBarrier> {
        destroy: shared_ptr_emplace_v8_debugger_barrier_vtable_destroy,
        delete: shared_ptr_emplace_v8_debugger_barrier_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_v8_debugger_barrier_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_destroy(p0: *mut __shared_ptr_emplace<AsyncCallbacks>) {
    __shared_ptr_emplace::<AsyncCallbacks>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_delete(p0: *mut __shared_ptr_emplace<AsyncCallbacks>) {
    __shared_ptr_emplace::<AsyncCallbacks>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncCallbacks>,
) {
    __shared_ptr_emplace::<AsyncCallbacks>::__on_zero_shared(p0)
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
    __shared_ptr_emplace::<AsyncCallbacks>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<AsyncCallbacks>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub unsafe fn from_shared_ptr_localized_number_formatter(__r: *mut shared_ptr<LocalizedNumberFormatter>) -> Self {
        let this = Self {
            __ptr: if (*__r).__ptr.is_null() {
                std::ptr::null_mut::<UMemory>()
            } else {
                rt::base_after::<NumberFormatterSettings<LocalizedNumberFormatter>, _, _>((*__r).__ptr)
            },
            __cntrl: (*__r).__cntrl,
            _of: std::marker::PhantomData,
        };
        (*__r).__ptr = std::ptr::null_mut::<LocalizedNumberFormatter>();
        (*__r).__cntrl = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr<[i8; 0], *const i8> {
    #[inline]
    pub unsafe fn from_unique_ptr_i8(__r: *mut UniquePtrArray_2<[i8; 0], *mut i8>) -> Self {
        let mut this = Self {
            __ptr: (*__r).get(),
            __cntrl: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl = if !this.__ptr.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<SharedPtrPointerI8Ptr>()) as *mut SharedPtrPointerI8Ptr,
                SharedPtrPointerI8Ptr::new_i8_array(
                    (*__r).get(),
                    *UniquePtrArray_2::<[i8; 0], *mut i8>::get_deleter(__r),
                    rt::zeroed!(allocator<[i8; 0]>),
                ),
            )
        } else {
            std::ptr::null_mut::<SharedPtrPointerI8Ptr>()
        } as *mut __shared_weak_count;
        UniquePtrArray_2::<[i8; 0], *mut i8>::release(__r);
        this
    }
}

impl shared_ptr<PageAllocator> {
    #[inline]
    pub unsafe fn assign_unique_ptr_virtual_address_space_page_allocator(
        this: *mut Self,
        __r: *mut unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::from_unique_ptr_2::<VirtualAddressSpacePageAllocator>(__r)).0, this);
        this
    }
}

impl shared_ptr<[FastApiData; 0], *mut FastApiData> {
    #[inline]
    pub unsafe fn index(self, __i: isize) -> *mut FastApiData { self.__ptr.offset(__i) }
}

impl shared_ptr<DefaultJobState> {
    #[inline]
    pub unsafe fn __create_with_control_block_default_job_state(
        __p: *mut DefaultJobState,
        __cntrl: *mut __shared_ptr_emplace<DefaultJobState>,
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
                (r.__ptr as *mut u8).add(8) as *mut enable_shared_from_this<DefaultJobState>
            },
            r.__ptr,
        );
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl_relative_date_time_formatter(
    __alloc: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_2: *mut NumberFormat,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter> {
    rt::object!(guard = AllocationGuardRelativeDateTimeFormatter::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<RelativeDateTimeFormatter>::construct(
        AllocationGuardRelativeDateTimeFormatter::__get(guard),
        __alloc,
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = AllocationGuardRelativeDateTimeFormatter::__release_ptr(guard);
    <shared_ptr<RelativeDateTimeFormatter>>::__create_with_control_block(
        __shared_ptr_emplace::<RelativeDateTimeFormatter>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_counters(
    __alloc: allocator<Counters>,
    __args: *mut isolate::Isolate,
) -> shared_ptr<Counters> {
    rt::object!(guard = AllocationGuardCounters::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<Counters>::construct(AllocationGuardCounters::__get(guard), __alloc, __args);
    let control_block = AllocationGuardCounters::__release_ptr(guard);
    <shared_ptr<Counters>>::__create_with_control_block_2(
        __shared_ptr_emplace::<Counters>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_recorder(__alloc: allocator<Recorder>) -> shared_ptr<Recorder> {
    rt::object!(guard = AllocationGuardRecorder::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<Recorder>::construct(AllocationGuardRecorder::__get(guard), __alloc);
    let control_block = AllocationGuardRecorder::__release_ptr(guard);
    <shared_ptr<Recorder>>::__create_with_control_block_2(
        __shared_ptr_emplace::<Recorder>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_stack_frame(
    __alloc: allocator<StackFrame>,
    __args: *mut String16,
    __args_2: i32,
    __args_3: *mut String16,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame> {
    rt::object!(guard = AllocationGuardStackFrame::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<StackFrame>::construct(
        AllocationGuardStackFrame::__get(guard),
        __alloc,
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
        __args_7,
    );
    let control_block = AllocationGuardStackFrame::__release_ptr(guard);
    <shared_ptr<StackFrame>>::__create_with_control_block(
        __shared_ptr_emplace::<StackFrame>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_relative_date_time_formatter(
    __a: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_2: *mut NumberFormat,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter> {
    __allocate_shared_impl_relative_date_time_formatter(__a, __args, __args_2, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_counters(
    __a: allocator<Counters>,
    __args: *mut isolate::Isolate,
) -> shared_ptr<Counters> {
    __allocate_shared_impl_counters(__a, __args)
}

pub unsafe fn allocate_shared_recorder(__a: allocator<Recorder>) -> shared_ptr<Recorder> {
    __allocate_shared_impl_recorder(__a)
}

pub unsafe fn allocate_shared_stack_frame(
    __a: allocator<StackFrame>,
    __args: *mut String16,
    __args_2: i32,
    __args_3: *mut String16,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame> {
    __allocate_shared_impl_stack_frame(__a, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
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

pub unsafe fn make_shared_counters(__args: *mut isolate::Isolate) -> shared_ptr<Counters> {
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

pub unsafe fn atomic_load(
    __p: *const shared_ptr<UniqueArray<u8, *const u8>>,
) -> shared_ptr<UniqueArray<u8, *const u8>> {
    let m = __get_sp_mut(__p as *const rt::c_void);
    lock_3(m);
    let mut q = <shared_ptr<UniqueArray<u8, *const u8>>>::new_copy(*__p);
    let _q = rt::guard(&raw mut q);
    unlock_2(m);
    core::mem::forget(_q);
    q
}

pub unsafe fn atomic_store(
    __p: *mut shared_ptr<UniqueArray<u8, *const u8>>,
    mut __r: shared_ptr<UniqueArray<u8, *const u8>>,
) {
    let _r = rt::guard(&raw mut __r);
    let m = __get_sp_mut(__p as *const rt::c_void);
    lock_3(m);
    <shared_ptr<UniqueArray<u8, *const u8>>>::swap(__p, &raw mut __r);
    unlock_2(m);
}

impl __temp_value<u8> {
    #[inline]
    pub unsafe fn construct_u8(this: *mut Self, __alloc: *mut allocator<u8>, __args: u16) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<u8>>::construct_u8_allocator(*(*this).__a, Self::__addr(this), __args);
    }
}

impl rt::Destroy for __temp_value<PairU8SpanDomainDispatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<PairU8SpanDomainDispatcher>) {
        __temp_value::<PairU8SpanDomainDispatcher>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for __temp_value<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __temp_value<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __temp_value::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::destroy(this)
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
    mut __first: *mut ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>,
    mut __n: usize,
) -> *mut ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>> {
    let mut idx = __first;
    let mut guard = rt::room!(ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3);
    __make_exception_guard::<
        ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3,
        UninitializedValueConstructNClosure<
            ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>,
        >,
    >(
        &raw mut guard,
        UninitializedValueConstructNClosure::<
            ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>,
        > {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        ThreadedListBase::<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>::construct(idx);
        idx = idx.add(1);
        __n -= 1;
    }
    ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn uninitialized_value_construct_n(
    __first: *mut ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>,
    __n: usize,
) -> *mut ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>> {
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
    let mut guard =
        rt::room!(__exception_guard_noexceptions<UninitializedMoveClosure<TranslatedFrame, *mut TranslatedFrame>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<UninitializedMoveClosure<TranslatedFrame, *mut TranslatedFrame>>,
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
    __exception_guard_noexceptions::<UninitializedMoveClosure<TranslatedFrame, *mut TranslatedFrame>>::__complete(
        &raw mut guard,
    );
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>,
        AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<u16>, *mut u16>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_u16_2(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>::__complete(
        &raw mut guard,
    );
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>,
        AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<u16>, *mut u16>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_u16_2(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>>::__complete(
        &raw mut guard,
    );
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
    let mut guard = rt::room!(
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>
    );
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>,
        AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<UnicodeString>, *mut UnicodeString>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_i32(
    __alloc: *mut allocator<i32>,
    mut __first1: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
    __last1: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<i32>, *mut i32>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<i32>, *mut i32>>,
        AllocatorDestroyRangeReverse<allocator<i32>, *mut i32>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<i32>, *mut i32>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(__first1, __last1) {
        allocator_traits::<allocator<i32>>::construct_ref_3::<allocator<i32>, i32>(
            *__alloc,
            __first2,
            *__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const __first1),
        );
        __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<i32>, *mut i32>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_view(
    __alloc: *mut allocator<string>,
    mut __first1: *const string_view,
    __last1: *const string_view,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
        AllocatorDestroyRangeReverse<allocator<string>, *mut string>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<string>, *mut string>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<string>>::construct_string_allocator_ref(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_u8(
    __alloc: *mut allocator<vector<u8, allocator<u8>>>,
    mut __first1: *const vector<u8, allocator<u8>>,
    __last1: *const vector<u8, allocator<u8>>,
    mut __first2: *mut vector<u8, allocator<u8>>,
) -> *mut vector<u8, allocator<u8>> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU8Vector>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU8Vector>,
        AllocatorDestroyRangeReverseU8Vector,
    >(
        &raw mut guard, AllocatorDestroyRangeReverseU8Vector::new(__alloc, &raw mut destruct_first, &raw mut __first2)
    );
    while __first1 != __last1 {
        AllocatorTraitsU8Vector::construct_u8(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU8Vector>::__complete(&raw mut guard);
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>,
        AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<u8>, *mut u8>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>::__complete(&raw mut guard);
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>,
        AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<u8>, *mut u8>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>::__complete(&raw mut guard);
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>,
        AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<u8>, *mut u8>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8_allocator(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_wasm_compilation_unit(
    p1: allocator<WasmCompilationUnit>,
    __first1: *mut WasmCompilationUnit,
    __last1: *mut WasmCompilationUnit,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    copy_ptr::<WasmCompilationUnit, 7>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_u16(
    __alloc: *mut allocator<u16>,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __unwrap_range::<*const i8>(__first1, __last1);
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
    let unwrapped_range = __unwrap_range::<*const UnicodeString>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_unicode_string(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut UnicodeString>(__first2),
    );
    __rewrap_iter::<*mut UnicodeString, *mut UnicodeString, __unwrap_iter_impl<*mut UnicodeString>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_u8_vector(
    __alloc: *mut allocator<vector<u8, allocator<u8>>>,
    __first1: *const vector<u8, allocator<u8>>,
    __last1: *const vector<u8, allocator<u8>>,
    __first2: *mut vector<u8, allocator<u8>>,
) -> *mut vector<u8, allocator<u8>> {
    let unwrapped_range = __unwrap_range::<*const vector<u8, allocator<u8>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_u8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut vector<u8, allocator<u8>>>(__first2),
    );
    __rewrap_iter::<
        *mut vector<u8, allocator<u8>>,
        *mut vector<u8, allocator<u8>>,
        __unwrap_iter_impl<*mut vector<u8, allocator<u8>>>,
    >(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_u8_allocator(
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
        let mut guard =
            rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<Locale>, *mut Locale>>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<Locale>, *mut Locale>>,
            AllocatorDestroyRangeReverse<allocator<Locale>, *mut Locale>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<Locale>, *mut Locale>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Locale>>::construct_locale_move(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<Locale>, *mut Locale>>::__complete(
            &raw mut guard,
        );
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
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>,
            AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<UnicodeString>, *mut UnicodeString>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_move(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>>::__complete(&raw mut guard);
        __allocator_destroy_unicode_string(__alloc, __first, __last);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_context(
    __alloc: *mut allocator<pair<Global<Context>, *const i8>>,
    __first: *mut pair<Global<Context>, *const i8>,
    __last: *mut pair<Global<Context>, *const i8>,
    mut __result: *mut pair<Global<Context>, *const i8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseContextPair>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseContextPair>,
            AllocatorDestroyRangeReverseContextPair,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseContextPair::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            AllocatorTraitsContext::construct_context(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseContextPair>::__complete(&raw mut guard);
        __allocator_destroy_context(__alloc, __first, __last);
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
        let mut guard = rt::room!(
            __exception_guard_noexceptions<
                AllocatorDestroyRangeReverse<allocator<UnorderedMapMap>, *mut UnorderedMapMap>,
            >
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<
                AllocatorDestroyRangeReverse<allocator<UnorderedMapMap>, *mut UnorderedMapMap>,
            >,
            AllocatorDestroyRangeReverse<allocator<UnorderedMapMap>, *mut UnorderedMapMap>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<UnorderedMapMap>, *mut UnorderedMapMap>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<UnorderedMapMap>, *mut UnorderedMapMap>>::__complete(&raw mut guard);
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
            allocator_traits::<allocator<UniqueArray<i8>>>::construct_unique_array(*__alloc, __result, iter);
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
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>>
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>>,
            AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<PatternData>, *mut PatternData>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternData>>::construct_allocator_11(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>>::__complete(&raw mut guard);
        __allocator_destroy::<PatternData, ()>(__alloc, __first, __last);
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
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>>
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>>,
            AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<PatternItem>, *mut PatternItem>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternItem>>::construct_allocator_8(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>>::__complete(&raw mut guard);
        __allocator_destroy::<PatternItem, ()>(__alloc, __first, __last);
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

impl default_delete<__thread_struct> {
    #[inline]
    pub unsafe fn call_thread_struct(self, __ptr: *mut __thread_struct) {
        if !__ptr.is_null() {
            dispose_45(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<ostream> {
    #[inline]
    pub unsafe fn call_ostream(self, __ptr: *mut ostream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OstreamVtable)).delete)(__ptr);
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
            rt::operator_delete_array_aligned(__ptr as *mut rt::c_void, 64usize);
        }
    }
}

impl unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline]
    pub unsafe fn from_unique_ptr_concurrent_marking_visitor(
        __u: *mut unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>::release(
                    __u,
                ))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Visitor>::new::<ConcurrentMarkingVisitor>(*unique_ptr::<
            ConcurrentMarkingVisitor,
            default_delete<ConcurrentMarkingVisitor>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_unified_heap_verification_visitor(
        __u: *mut unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                UnifiedHeapVerificationVisitor,
                default_delete<UnifiedHeapVerificationVisitor>,
            >::release(__u))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Visitor>::new::<UnifiedHeapVerificationVisitor>(*unique_ptr::<
            UnifiedHeapVerificationVisitor,
            default_delete<UnifiedHeapVerificationVisitor>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_idle_task(
        __u: *mut unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>>,
    ) -> Self {
        let p_ = unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<IdleTask>() } else { &raw mut (*p_).base_idle_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<IdleTask>::new::<CancelableIdleTask>(*unique_ptr::<
            CancelableIdleTask,
            default_delete<CancelableIdleTask>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr<Task, default_delete<Task>> {
    #[inline]
    pub unsafe fn from_unique_ptr_async_gc(__u: *mut unique_ptr<AsyncGC, default_delete<AsyncGC>>) -> Self {
        let p_ = unique_ptr::<AsyncGC, default_delete<AsyncGC>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncGC>(*unique_ptr::<AsyncGC, default_delete<AsyncGC>>::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_background_collection_interrupt_task(
        __u: *mut unique_ptr<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>>,
    ) -> Self {
        let p_ =
            unique_ptr::<BackgroundCollectionInterruptTask, default_delete<BackgroundCollectionInterruptTask>>::release(
                __u,
            );
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<BackgroundCollectionInterruptTask>(*unique_ptr::<
            BackgroundCollectionInterruptTask,
            default_delete<BackgroundCollectionInterruptTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_activate_memory_reducer_task(
        __u: *mut unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>,
    ) -> Self {
        let p_ = unique_ptr::<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ActivateMemoryReducerTask>(*unique_ptr::<
            ActivateMemoryReducerTask,
            default_delete<ActivateMemoryReducerTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_async_waiter_timeout_task(
        __u: *mut unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>,
    ) -> Self {
        let p_ = unique_ptr::<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncWaiterTimeoutTask>(*unique_ptr::<
            AsyncWaiterTimeoutTask,
            default_delete<AsyncWaiterTimeoutTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_task(
        __u: *mut unique_ptr<CancelableTask, default_delete<CancelableTask>>,
    ) -> Self {
        let p_ = unique_ptr::<CancelableTask, default_delete<CancelableTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<CancelableTask>(
            *unique_ptr::<CancelableTask, default_delete<CancelableTask>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_finalization_registry_cleanup_task(
        __u: *mut unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>,
    ) -> Self {
        let p_ =
            unique_ptr::<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>::release(
                __u,
            );
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<FinalizationRegistryCleanupTask>(*unique_ptr::<
            FinalizationRegistryCleanupTask,
            default_delete<FinalizationRegistryCleanupTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_global_safepoint_interrupt_task(
        __u: *mut unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>,
    ) -> Self {
        let p_ = unique_ptr::<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<GlobalSafepointInterruptTask>(*unique_ptr::<
            GlobalSafepointInterruptTask,
            default_delete<GlobalSafepointInterruptTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_heartbeat_task(
        __u: *mut unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>>,
    ) -> Self {
        let p_ = unique_ptr::<HeartbeatTask, default_delete<HeartbeatTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<HeartbeatTask>(
            *unique_ptr::<HeartbeatTask, default_delete<HeartbeatTask>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_incremental_marking_job_task(
        __u: *mut unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>,
    ) -> Self {
        let p_ = unique_ptr::<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<IncrementalMarkingJobTask>(*unique_ptr::<
            IncrementalMarkingJobTask,
            default_delete<IncrementalMarkingJobTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task(
        __u: *mut unique_ptr<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>>,
    ) -> Self {
        let p_ =
            unique_ptr::<LimitBasedMemoryReducerTimerTask, default_delete<LimitBasedMemoryReducerTimerTask>>::release(
                __u,
            );
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<LimitBasedMemoryReducerTimerTask>(*unique_ptr::<
            LimitBasedMemoryReducerTimerTask,
            default_delete<LimitBasedMemoryReducerTimerTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_release_pooled_chunks_task(
        __u: *mut unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>,
    ) -> Self {
        let p_ = unique_ptr::<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ReleasePooledChunksTask>(*unique_ptr::<
            ReleasePooledChunksTask,
            default_delete<ReleasePooledChunksTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_memory_pressure_interrupt_task(
        __u: *mut unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>,
    ) -> Self {
        let p_ = unique_ptr::<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MemoryPressureInterruptTask>(*unique_ptr::<
            MemoryPressureInterruptTask,
            default_delete<MemoryPressureInterruptTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task_2(
        __u: *mut unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>,
    ) -> Self {
        let p_ = unique_ptr::<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MemoryReducerTimerTask>(*unique_ptr::<
            MemoryReducerTimerTask,
            default_delete<MemoryReducerTimerTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_minor_gc_job_task(
        __u: *mut unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>,
    ) -> Self {
        let p_ = unique_ptr::<MinorGCJobTask, default_delete<MinorGCJobTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MinorGCJobTask>(
            *unique_ptr::<MinorGCJobTask, default_delete<MinorGCJobTask>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_resolve_async_waiter_promises_task(
        __u: *mut unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>,
    ) -> Self {
        let p_ =
            unique_ptr::<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ResolveAsyncWaiterPromisesTask>(*unique_ptr::<
            ResolveAsyncWaiterPromisesTask,
            default_delete<ResolveAsyncWaiterPromisesTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_stress_concurrent_allocation_task(
        __u: *mut unique_ptr<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>>,
    ) -> Self {
        let p_ =
            unique_ptr::<StressConcurrentAllocationTask, default_delete<StressConcurrentAllocationTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<StressConcurrentAllocationTask>(*unique_ptr::<
            StressConcurrentAllocationTask,
            default_delete<StressConcurrentAllocationTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_task_on_context_dispose(
        __u: *mut unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>>,
    ) -> Self {
        let p_ = unique_ptr::<TaskOnContextDispose, default_delete<TaskOnContextDispose>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<TaskOnContextDispose>(*unique_ptr::<
            TaskOnContextDispose,
            default_delete<TaskOnContextDispose>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_clear_weak_script_handle_task(
        __u: *mut unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>,
    ) -> Self {
        let p_ = unique_ptr::<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ClearWeakScriptHandleTask>(*unique_ptr::<
            ClearWeakScriptHandleTask,
            default_delete<ClearWeakScriptHandleTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_wasm_gc_foreground_task(
        __u: *mut unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>,
    ) -> Self {
        let p_ = unique_ptr::<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<WasmGCForegroundTask>(*unique_ptr::<
            WasmGCForegroundTask,
            default_delete<WasmGCForegroundTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_compile_task(
        __u: *mut unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>,
    ) -> Self {
        let p_ = unique_ptr::<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncCompileJobCompileTask>(*unique_ptr::<
            AsyncCompileJobCompileTask,
            default_delete<AsyncCompileJobCompileTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_log_codes_task(
        __u: *mut unique_ptr<LogCodesTask, default_delete<LogCodesTask>>,
    ) -> Self {
        let p_ = unique_ptr::<LogCodesTask, default_delete<LogCodesTask>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<LogCodesTask>(
            *unique_ptr::<LogCodesTask, default_delete<LogCodesTask>>::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>> {
    #[inline]
    pub unsafe fn from_unique_ptr_on_heap_consumed_preparse_data(
        __u: *mut unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ConsumedPreparseData>::new::<OnHeapConsumedPreparseData>(*unique_ptr::<
            OnHeapConsumedPreparseData,
            default_delete<OnHeapConsumedPreparseData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_zone_consumed_preparse_data(
        __u: *mut unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ConsumedPreparseData>::new::<ZoneConsumedPreparseData>(*unique_ptr::<
            ZoneConsumedPreparseData,
            default_delete<ZoneConsumedPreparseData>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr<DecodingState, default_delete<DecodingState>> {
    #[inline]
    pub unsafe fn from_unique_ptr_decode_number_of_functions(
        __u: *mut unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>::release(
                __u,
            ))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<DecodingState>::new::<DecodeNumberOfFunctions>(*unique_ptr::<
            DecodeNumberOfFunctions,
            default_delete<DecodeNumberOfFunctions>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_decode_section_length(
        __u: *mut unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<DecodeSectionLength, default_delete<DecodeSectionLength>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<DecodingState>::new::<DecodeSectionLength>(*unique_ptr::<
            DecodeSectionLength,
            default_delete<DecodeSectionLength>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    #[inline]
    pub unsafe fn from_unique_ptr_bigint_mirror(
        __u: *mut unique_ptr<BigIntMirror, default_delete<BigIntMirror>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<BigIntMirror, default_delete<BigIntMirror>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ValueMirror>::new::<BigIntMirror>(
            *unique_ptr::<BigIntMirror, default_delete<BigIntMirror>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_function_mirror(
        __u: *mut unique_ptr<FunctionMirror, default_delete<FunctionMirror>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<FunctionMirror, default_delete<FunctionMirror>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ValueMirror>::new::<FunctionMirror>(*unique_ptr::<
            FunctionMirror,
            default_delete<FunctionMirror>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_location_mirror(
        __u: *mut unique_ptr<LocationMirror, default_delete<LocationMirror>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<LocationMirror, default_delete<LocationMirror>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ValueMirror>::new::<LocationMirror>(*unique_ptr::<
            LocationMirror,
            default_delete<LocationMirror>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_number_mirror(
        __u: *mut unique_ptr<NumberMirror, default_delete<NumberMirror>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<NumberMirror, default_delete<NumberMirror>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ValueMirror>::new::<NumberMirror>(
            *unique_ptr::<NumberMirror, default_delete<NumberMirror>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_symbol_mirror(
        __u: *mut unique_ptr<SymbolMirror, default_delete<SymbolMirror>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<SymbolMirror, default_delete<SymbolMirror>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ValueMirror>::new::<SymbolMirror>(
            *unique_ptr::<SymbolMirror, default_delete<SymbolMirror>>::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline]
    pub unsafe fn from_unique_ptr_search_match(
        __u: *mut unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>,
    ) -> Self {
        let p_ = unique_ptr::<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<SearchMatch>() } else { &raw mut (*p_).base_search_match },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<SearchMatch>::new::<Debugger::SearchMatch>(*unique_ptr::<
            Debugger::SearchMatch,
            default_delete<Debugger::SearchMatch>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __u: *mut Self) -> *mut Self {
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

impl unique_ptr<BreakIterator, default_delete<BreakIterator>> {
    #[inline]
    pub unsafe fn assign_move_break_iterator(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_break_iterator(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_break_iterator(this: *mut Self) {
        Self::reset_break_iterator(this, std::ptr::null_mut::<BreakIterator>());
    }

    #[inline]
    pub unsafe fn reset_break_iterator(this: *mut Self, __p: *mut BreakIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }.call_break_iterator(tmp);
        }
    }
}

impl unique_ptr<Calendar, default_delete<Calendar>> {
    #[inline]
    pub unsafe fn assign_move_calendar(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_calendar(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) { Self::reset_calendar(this, std::ptr::null_mut::<Calendar>()); }

    #[inline]
    pub unsafe fn reset_calendar(this: *mut Self, __p: *mut Calendar) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Calendar> { _empty: 0, _of: std::marker::PhantomData }.call_calendar(tmp);
        }
    }
}

impl unique_ptr<PluralRules, default_delete<PluralRules>> {
    #[inline]
    pub unsafe fn assign_move_plural_rules(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_plural_rules(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_plural_rules(this: *mut Self) {
        Self::reset_plural_rules(this, std::ptr::null_mut::<PluralRules>());
    }

    #[inline]
    pub unsafe fn reset_plural_rules(this: *mut Self, __p: *mut PluralRules) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PluralRules> { _empty: 0, _of: std::marker::PhantomData }.call_plural_rules(tmp);
        }
    }
}

impl unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    #[inline]
    pub unsafe fn assign_move_simple_date_format(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_simple_date_format(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        Self::reset_simple_date_format(this, std::ptr::null_mut::<SimpleDateFormat>());
    }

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

impl unique_ptr<TimeZone, default_delete<TimeZone>> {
    #[inline]
    pub unsafe fn assign_move_time_zone(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_time_zone(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_time_zone(this: *mut Self) { Self::reset_time_zone(this, std::ptr::null_mut::<TimeZone>()); }

    #[inline]
    pub unsafe fn reset_time_zone(this: *mut Self, __p: *mut TimeZone) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TimeZone> { _empty: 0, _of: std::marker::PhantomData }.call_time_zone(tmp);
        }
    }
}

impl unique_ptr<UnicodeString, default_delete<UnicodeString>> {
    #[inline]
    pub unsafe fn assign_move_unicode_string(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_unicode_string(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        Self::reset_unicode_string(this, std::ptr::null_mut::<UnicodeString>());
    }

    #[inline]
    pub unsafe fn reset_unicode_string(this: *mut Self, __p: *mut UnicodeString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnicodeString> { _empty: 0, _of: std::marker::PhantomData }.call_unicode_string(tmp);
        }
    }
}

impl UniquePtrDefaultDelete<BasicTimeZone> {
    #[inline]
    pub unsafe fn destroy_basic_time_zone(this: *mut Self) {
        Self::reset_basic_time_zone(this, std::ptr::null::<BasicTimeZone>());
    }

    #[inline]
    pub unsafe fn reset_basic_time_zone(this: *mut Self, __p: *const BasicTimeZone) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BasicTimeZone> { _empty: 0, _of: std::marker::PhantomData }.call_basic_time_zone(tmp);
        }
    }
}

impl unique_ptr<Collator, default_delete<Collator>> {
    #[inline]
    pub unsafe fn destroy_collator(this: *mut Self) { Self::reset_collator(this, std::ptr::null_mut::<Collator>()); }

    #[inline]
    pub unsafe fn reset_collator(this: *mut Self, __p: *mut Collator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Collator> { _empty: 0, _of: std::marker::PhantomData }.call_collator(tmp);
        }
    }
}

impl unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>> {
    #[inline]
    pub unsafe fn destroy_date_interval_format(this: *mut Self) {
        Self::reset_date_interval_format(this, std::ptr::null_mut::<DateIntervalFormat>());
    }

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

impl unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>> {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        Self::reset_date_time_pattern_generator(this, std::ptr::null_mut::<DateTimePatternGenerator>());
    }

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

impl unique_ptr<ListFormatter, default_delete<ListFormatter>> {
    #[inline]
    pub unsafe fn destroy_list_formatter(this: *mut Self) {
        Self::reset_list_formatter(this, std::ptr::null_mut::<ListFormatter>());
    }

    #[inline]
    pub unsafe fn reset_list_formatter(this: *mut Self, __p: *mut ListFormatter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }.call_list_formatter(tmp);
        }
    }
}

impl unique_ptr<Locale, default_delete<Locale>> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) { Self::reset_locale(this, std::ptr::null_mut::<Locale>()); }

    #[inline]
    pub unsafe fn reset_locale(this: *mut Self, __p: *mut Locale) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Locale> { _empty: 0, _of: std::marker::PhantomData }.call_locale(tmp);
        }
    }
}

impl unique_ptr<LocaleDisplayNames, default_delete<LocaleDisplayNames>> {
    #[inline]
    pub unsafe fn destroy_locale_display_names(this: *mut Self) {
        Self::reset_locale_display_names(this, std::ptr::null_mut::<LocaleDisplayNames>());
    }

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

impl unique_ptr<NumberingSystem, default_delete<NumberingSystem>> {
    #[inline]
    pub unsafe fn destroy_numbering_system(this: *mut Self) {
        Self::reset_numbering_system(this, std::ptr::null_mut::<NumberingSystem>());
    }

    #[inline]
    pub unsafe fn reset_numbering_system(this: *mut Self, __p: *mut NumberingSystem) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NumberingSystem> { _empty: 0, _of: std::marker::PhantomData }.call_numbering_system(tmp);
        }
    }
}

impl unique_ptr<StringEnumeration, default_delete<StringEnumeration>> {
    #[inline]
    pub unsafe fn destroy_string_enumeration(this: *mut Self) {
        Self::reset_string_enumeration(this, std::ptr::null_mut::<StringEnumeration>());
    }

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

impl unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        Self::reset_i32_hash_value_type(this, std::ptr::null_mut::<HashNodeI32Map>());
    }

    #[inline]
    pub unsafe fn reset_i32_hash_value_type(this: *mut Self, __p: *mut HashNodeI32Map) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeI32Map>>::call_i32(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>> {
    #[inline]
    pub unsafe fn destroy_i32_unordered_map(this: *mut Self) {
        Self::reset_builtin(this, std::ptr::null_mut::<HashNodeI32UnorderedMap>());
    }

    #[inline]
    pub unsafe fn reset_builtin(this: *mut Self, __p: *mut HashNodeI32UnorderedMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeI32UnorderedMap>>::call_builtin(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<HashNodeCallProbabilities, __hash_node_destructor<allocator<HashNodeCallProbabilities>>> {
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

impl unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>> {
    #[inline]
    pub unsafe fn destroy_string_unordered_map(this: *mut Self) {
        Self::reset_instance_type(this, std::ptr::null_mut::<HashNodeStringUnorderedMap>());
    }

    #[inline]
    pub unsafe fn reset_instance_type(this: *mut Self, __p: *mut HashNodeStringUnorderedMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeStringUnorderedMap>>::call_instance_type(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> {
    #[inline]
    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        Self::reset_ephemeron_hash_table(this, std::ptr::null_mut::<HashNodeI32FlatHashSet>());
    }

    #[inline]
    pub unsafe fn reset_ephemeron_hash_table(this: *mut Self, __p: *mut HashNodeI32FlatHashSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeI32FlatHashSet>>::call_ephemeron_hash_table(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrNativeModuleHashValueTypeWeakScriptHandle {
    #[inline]
    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        Self::reset_native_module(
            this,
            std::ptr::null_mut::<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_native_module(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<
                allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>,
            >::call_native_module(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    #[inline]
    pub unsafe fn destroy_thread_struct(this: *mut Self) {
        Self::reset_thread_struct(this, std::ptr::null_mut::<__thread_struct>());
    }

    #[inline]
    pub unsafe fn reset_thread_struct(this: *mut Self, __p: *mut __thread_struct) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<__thread_struct> { _empty: 0, _of: std::marker::PhantomData }.call_thread_struct(tmp);
        }
    }
}

impl unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst> {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeStringConst>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeStringConst) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeDeleterStringConst::call_value_type(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>> {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeMeasureUnit>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeMeasureUnit) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeMeasureUnit>>::call_measure_unit(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrStringValueTypeCalendar {
    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) {
        Self::reset_string_value_type_value_type(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>>::call_calendar(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeDateTimePatternGenerator {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        Self::reset_string_value_type_value_type(
            this,
            std::ptr::null_mut::<
                __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<
                allocator<
                    __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
                >,
            >::call_date_time_pattern_generator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeSimpleDateFormat {
    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        Self::reset_string_value_type_value_type(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<
                allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
            >::call_simple_date_format(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        Self::reset_usize(this, std::ptr::null_mut::<__tree_node<usize, usize>>());
    }

    #[inline]
    pub unsafe fn reset_usize(this: *mut Self, __p: *mut __tree_node<usize, usize>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeDeleterUsizeUsizeAllocator::call::<usize>(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr<ostream, default_delete<ostream>> {
    #[inline]
    pub unsafe fn destroy_ostream(this: *mut Self) { Self::reset_ostream(this, std::ptr::null_mut::<ostream>()); }

    #[inline]
    pub unsafe fn reset_ostream(this: *mut Self, __p: *mut ostream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ostream> { _empty: 0, _of: std::marker::PhantomData }.call_ostream(tmp);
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

impl unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>> {
    #[inline]
    pub unsafe fn assign_mutrtcvoid_remote_object(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_vector(this, std::ptr::null_mut::<VectorRemoteObject>());
        this
    }
}

impl unique_ptr<Provider, default_delete<Provider>> {
    #[inline]
    pub unsafe fn assign_mutrtcvoid_provider(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_ptr_4(this, std::ptr::null_mut::<Provider>());
        this
    }
}

impl UniquePtrStringValueTypeString {
    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut TreeNodeStringConst { (*this).__ptr }
}

impl SandboxChars {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            SandboxFreeDeleter { _empty: 0 }.call(tmp as *mut rt::c_void);
        }
    }
}

impl unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut KnownNodeAspects) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            KnownNodeAspectsDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFormatterState) { UniquePtrFormatterState::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDefaultDelete<BasicTimeZone> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultDelete<BasicTimeZone>) {
        UniquePtrDefaultDelete::<BasicTimeZone>::destroy_basic_time_zone(this)
    }
}

impl rt::Destroy for UniquePtrDefaultDelete<RegisterConfiguration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultDelete<RegisterConfiguration>) {
        UniquePtrDefaultDelete::<RegisterConfiguration>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<heap::Heap, default_delete<heap::Heap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<heap::Heap, default_delete<heap::Heap>>) {
        unique_ptr::<heap::Heap, default_delete<heap::Heap>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Visitor, default_delete<Visitor>>) {
        unique_ptr::<Visitor, default_delete<Visitor>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>) {
        unique_ptr::<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>) {
        unique_ptr::<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>>) {
        unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>) {
        unique_ptr::<VerificationVisitor, default_delete<VerificationVisitor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BaseSpace, default_delete<BaseSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BaseSpace, default_delete<BaseSpace>>) {
        unique_ptr::<BaseSpace, default_delete<BaseSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>>) {
        unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>) {
        unique_ptr::<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>) {
        unique_ptr::<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LargePageSpace, default_delete<LargePageSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LargePageSpace, default_delete<LargePageSpace>>) {
        unique_ptr::<LargePageSpace, default_delete<LargePageSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Marker, default_delete<Marker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Marker, default_delete<Marker>>) {
        unique_ptr::<Marker, default_delete<Marker>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>) {
        unique_ptr::<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>) {
        unique_ptr::<MarkingStateBase, default_delete<MarkingStateBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MetricRecorder, default_delete<MetricRecorder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MetricRecorder, default_delete<MetricRecorder>>) {
        unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>>) {
        unique_ptr::<NormalPageSpace, default_delete<NormalPageSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>) {
        unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SlotSet, SlotSetDeleter>) {
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::destroy_slot_set(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>>) {
        unique_ptr::<IncrementalSweepTask, default_delete<IncrementalSweepTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>) {
        unique_ptr::<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>>) {
        unique_ptr::<ActiveSystemPages, default_delete<ActiveSystemPages>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>) {
        unique_ptr::<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrWorklistLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorklistLocal) { UniquePtrWorklistLocal::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrEphemeronHashTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEphemeronHashTable) { UniquePtrEphemeronHashTable::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr<BreakIterator, default_delete<BreakIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>) {
        unique_ptr::<BreakIterator, default_delete<BreakIterator>>::destroy_break_iterator(this)
    }
}

impl rt::Destroy for unique_ptr<Calendar, default_delete<Calendar>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Calendar, default_delete<Calendar>>) {
        unique_ptr::<Calendar, default_delete<Calendar>>::destroy_calendar(this)
    }
}

impl rt::Destroy for unique_ptr<Collator, default_delete<Collator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Collator, default_delete<Collator>>) {
        unique_ptr::<Collator, default_delete<Collator>>::destroy_collator(this)
    }
}

impl rt::Destroy for unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>) {
        unique_ptr::<DateIntervalFormat, default_delete<DateIntervalFormat>>::destroy_date_interval_format(this)
    }
}

impl rt::Destroy for unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>) {
        unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::destroy_date_time_pattern_generator(this)
    }
}

impl rt::Destroy for unique_ptr<ListFormatter, default_delete<ListFormatter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListFormatter, default_delete<ListFormatter>>) {
        unique_ptr::<ListFormatter, default_delete<ListFormatter>>::destroy_list_formatter(this)
    }
}

impl rt::Destroy for unique_ptr<Locale, default_delete<Locale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Locale, default_delete<Locale>>) {
        unique_ptr::<Locale, default_delete<Locale>>::destroy_locale(this)
    }
}

impl rt::Destroy for unique_ptr<NumberingSystem, default_delete<NumberingSystem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NumberingSystem, default_delete<NumberingSystem>>) {
        unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>::destroy_numbering_system(this)
    }
}

impl rt::Destroy for unique_ptr<PluralRules, default_delete<PluralRules>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PluralRules, default_delete<PluralRules>>) {
        unique_ptr::<PluralRules, default_delete<PluralRules>>::destroy_plural_rules(this)
    }
}

impl rt::Destroy for unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>) {
        unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::destroy_simple_date_format(this)
    }
}

impl rt::Destroy for unique_ptr<StringEnumeration, default_delete<StringEnumeration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringEnumeration, default_delete<StringEnumeration>>) {
        unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::destroy_string_enumeration(this)
    }
}

impl rt::Destroy for unique_ptr<TimeZone, default_delete<TimeZone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TimeZone, default_delete<TimeZone>>) {
        unique_ptr::<TimeZone, default_delete<TimeZone>>::destroy_time_zone(this)
    }
}

impl rt::Destroy for UniquePtrI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32Allocator) { UniquePtrI32Allocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32RecyclingZoneAllocator) {
        UniquePtrI32RecyclingZoneAllocator::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<__empty_state, default_delete<__empty_state>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__empty_state, default_delete<__empty_state>>) {
        unique_ptr::<__empty_state, default_delete<__empty_state>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMemoryChunkHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkHashNode) { UniquePtrMemoryChunkHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrZone {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZone) { UniquePtrZone::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCompilationDependency {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationDependency) { UniquePtrCompilationDependency::destroy_2(this) }
}

impl rt::Destroy for UniquePtrOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOperation) { UniquePtrOperation::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashNode) { UniquePtrBasicBlockHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptFrame) { UniquePtrDeoptFrame::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrVirtualObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVirtualObject) { UniquePtrVirtualObject::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32Ptr) { UniquePtrI32Ptr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashNode) { UniquePtrI32HashNode::destroy::<()>(this) }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>,
    ) {
        <unique_ptr_2<HashNodeIterationCount, __hash_node_destructor<ZoneAllocator<HashNodeIterationCount>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>>,
    ) {
        <unique_ptr_2<HashNodeLoopInfo, __hash_node_destructor<ZoneAllocator<HashNodeLoopInfo>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<HashNodeSimd128ReplaceLaneOp, __hash_node_destructor<ZoneAllocator<HashNodeSimd128ReplaceLaneOp>>>>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        <unique_ptr_2<HashNodeBasicBlockBasicBlock, __hash_node_destructor<allocator<HashNodeBasicBlockBasicBlock>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockHashValueTypeNodeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashValueTypeNodeBase) {
        UniquePtrBasicBlockHashValueTypeNodeBase::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge) {
        UniquePtrBasicBlockHashValueTypeGeneratorSplitEdge::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>>) {
        <unique_ptr_2<HashNodeBlock, __hash_node_destructor<ZoneAllocator<HashNodeBlock>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>>,
    ) {
        <unique_ptr_2<HashNodeI32DeoptFrame, __hash_node_destructor<allocator<HashNodeI32DeoptFrame>>>>::destroy::<()>(
            this,
        )
    }
}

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
        <unique_ptr_2<HashNodeBasicBlockNodeBase, __hash_node_destructor<allocator<HashNodeBasicBlockNodeBase>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeOpIndexNodeBase, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexNodeBase>>>>::destroy_2(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>,
    ) {
        <unique_ptr_2<HashNodeI32VirtualObject, __hash_node_destructor<allocator<HashNodeI32VirtualObject>>>>::destroy::<
            (),
        >(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodeHashValueType) { UniquePtrWasmCodeHashValueType::destroy_5(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>) {
        <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>) {
        <unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>,
    ) {
        <unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrPageMemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageMemoryRegion) { UniquePtrPageMemoryRegion::destroy_5(this) }
}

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
        <unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>) {
        <unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>>::destroy_i32_map(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>>) {
        <unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>>>::destroy_3(this)
    }
}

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
        >>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>>,
    ) {
        <unique_ptr_2<HashNodeInjectedScript, __hash_node_destructor<allocator<HashNodeInjectedScript>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>,
    ) {
        <unique_ptr_2<HashNodeInspectedContext, __hash_node_destructor<allocator<HashNodeInspectedContext>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeI32UnorderedMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeI32UnorderedMap) {
        UniquePtrI32HashValueTypeI32UnorderedMap::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeV8ConsoleMessageStorage) {
        UniquePtrI32HashValueTypeV8ConsoleMessageStorage::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeI32Vector) {
        UniquePtrI32HashValueTypeI32Vector::destroy_3(this)
    }
}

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
        <unique_ptr_2<HashNodeProfileStackTrace, __hash_node_destructor<allocator<HashNodeProfileStackTrace>>>>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeSampler) { UniquePtrI32HashValueTypeSampler::destroy_3(this) }
}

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
        <unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>) {
        <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>>) {
        <unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>>>::destroy_3(this)
    }
}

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
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>,
    ) {
        <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>,
    ) {
        <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>>,
    ) {
        <unique_ptr_2<HashNodeObjectI32, __hash_node_destructor<allocator<HashNodeObjectI32>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>>,
    ) {
        <unique_ptr_2<HashNodeScopeInfoHandle, __hash_node_destructor<allocator<HashNodeScopeInfoHandle>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>>,
    ) {
        <unique_ptr_2<HashNodeScopeInfoTagged, __hash_node_destructor<allocator<HashNodeScopeInfoTagged>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>,
    ) {
        <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<HashNodeScheduleGraphNode, __hash_node_destructor<ZoneAllocator<HashNodeScheduleGraphNode>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<HashNodeNodeI32HashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32HashValueType>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>>,
    ) {
        <unique_ptr_2<HashNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeValueNode>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>>,
    ) {
        <unique_ptr_2<HashNodeVariable, __hash_node_destructor<ZoneAllocator<HashNodeVariable>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>>) {
        <unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>,
    ) {
        <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::destroy::<()>(
            this,
        )
    }
}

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
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>,
    ) {
        <unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>,
    ) {
        <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>,
    ) {
        <unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>,
    ) {
        <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeFlag) { UniquePtrStringHashValueTypeFlag::destroy_6(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>>,
    ) {
        <unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>>>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>,
    ) {
        <unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeU32) { UniquePtrU32HashValueTypeU32::destroy_3(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>) {
        <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>) {
        <unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>>,
    ) {
        <unique_ptr_2<HashNodeBranchHint, __hash_node_destructor<allocator<HashNodeBranchHint>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::destroy_2(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>,
    ) {
        <unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>>::destroy_2(
            this,
        )
    }
}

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
        <unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>>::destroy_2(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeVirtualObjectU32,
            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
        >,
    ) {
        <unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>>,
    ) {
        <unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeStrUsize, __hash_node_destructor<allocator<HashNodeStrUsize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeStrUsize, __hash_node_destructor<allocator<HashNodeStrUsize>>>) {
        <unique_ptr_2<HashNodeStrUsize, __hash_node_destructor<allocator<HashNodeStrUsize>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeU16, __hash_node_destructor<allocator<HashNodeU16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU16, __hash_node_destructor<allocator<HashNodeU16>>>) {
        <unique_ptr_2<HashNodeU16, __hash_node_destructor<allocator<HashNodeU16>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeI8) { UniquePtrUsizeHashValueTypeI8::destroy_3(this) }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeUsize) { UniquePtrUsizeHashValueTypeUsize::destroy_3(this) }
}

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
        <unique_ptr_2<HashNodeAsyncStackTraceUsize, __hash_node_destructor<allocator<HashNodeAsyncStackTraceUsize>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>) {
        <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>) {
        <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>>,
    ) {
        <unique_ptr_2<HashNodeCancelable, __hash_node_destructor<allocator<HashNodeCancelable>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>,
    ) {
        <unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBasePageHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasePageHashValueType) { UniquePtrBasePageHashValueType::destroy_5(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>>,
    ) {
        <unique_ptr_2<HashNodeI32UnorderedMap, __hash_node_destructor<allocator<HashNodeI32UnorderedMap>>>>::destroy_i32_unordered_map(this)
    }
}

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
        <unique_ptr_2<HashNodeCallProbabilities, __hash_node_destructor<allocator<HashNodeCallProbabilities>>>>::destroy_call_probabilities(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>>,
    ) {
        <unique_ptr_2<HashNodeU32Builtin, __hash_node_destructor<allocator<HashNodeU32Builtin>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>,
    ) {
        <unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>>) {
        <unique_ptr_2<HashNodeCluster, __hash_node_destructor<allocator<HashNodeCluster>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>,
    ) {
        <unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::destroy::<()>(
            this,
        )
    }
}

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
        <unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>,
    ) {
        <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::destroy_2(
            this,
        )
    }
}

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
        <unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>>>::destroy_string_unordered_map(this)
    }
}

impl rt::Destroy for UniquePtrIsolateHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateHashValueType) { UniquePtrIsolateHashValueType::destroy_5(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>,
    ) {
        <unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeWasmGCForegroundTask, __hash_node_destructor<allocator<HashNodeWasmGCForegroundTask>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>,
    ) {
        <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>) {
        <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutablePage) { UniquePtrMutablePage::destroy_3(this) }
}

impl rt::Destroy for UniquePtrSamplingHeapProfilerSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfilerSample) {
        UniquePtrSamplingHeapProfilerSample::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>>) {
        <unique_ptr_2<HashNodeI32Scope, __hash_node_destructor<allocator<HashNodeI32Scope>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>,
    ) {
        <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::destroy_i32_flat_hash_set(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeStrHeapObject, __hash_node_destructor<allocator<HashNodeStrHeapObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeStrHeapObject, __hash_node_destructor<allocator<HashNodeStrHeapObject>>>,
    ) {
        <unique_ptr_2<HashNodeStrHeapObject, __hash_node_destructor<allocator<HashNodeStrHeapObject>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>>,
    ) {
        <unique_ptr_2<HashNodeHeapObject, __hash_node_destructor<allocator<HashNodeHeapObject>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>) {
        <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>>,
    ) {
        <unique_ptr_2<HashNodeBoolNode, __hash_node_destructor<ZoneAllocator<HashNodeBoolNode>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>>,
    ) {
        <unique_ptr_2<HashNodeI32Node, __hash_node_destructor<ZoneAllocator<HashNodeI32Node>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>,
    ) {
        <unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::destroy::<()>(
            this,
        )
    }
}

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
        <unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodePackNodeZoneVector, __hash_node_destructor<ZoneAllocator<HashNodePackNodeZoneVector>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeShufflePackNode, __hash_node_destructor<ZoneAllocator<HashNodeShufflePackNode>>>>::destroy::<
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>>,
    ) {
        <unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>,
    ) {
        <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>>,
    ) {
        <unique_ptr_2<HashNodeValueType, __hash_node_destructor<ZoneAllocator<HashNodeValueType>>>>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        <unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::destroy_2(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeVirtualObjectValueNode, __hash_node_destructor<allocator<HashNodeVirtualObjectValueNode>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeVirtualObjectValueNode,
            __hash_node_destructor<allocator<HashNodeVirtualObjectValueNode>>,
        >,
    ) {
        <unique_ptr_2<HashNodeVirtualObjectValueNode, __hash_node_destructor<allocator<HashNodeVirtualObjectValueNode>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBytecode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytecode) { UniquePtrBytecode::destroy_5(this) }
}

impl rt::Destroy for UniquePtrAsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncCompileJob) { UniquePtrAsyncCompileJob::destroy_5(this) }
}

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
        >>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeNativeModuleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeNativeModuleInfo) {
        UniquePtrNativeModuleHashValueTypeNativeModuleInfo::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeWeakScriptHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeWeakScriptHandle) {
        UniquePtrNativeModuleHashValueTypeWeakScriptHandle::destroy_weak_script_handle(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleHashValueTypeWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashValueTypeWasmCode) {
        UniquePtrNativeModuleHashValueTypeWasmCode::destroy_3(this)
    }
}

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
        <unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>>>::destroy_3(this)
    }
}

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
        >>::destroy_3(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>,
    ) {
        <unique_ptr_2<HashNodeV8DebuggerScript, __hash_node_destructor<allocator<HashNodeV8DebuggerScript>>>>::destroy_6(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>>) {
        <unique_ptr_2<HashNodeScript, __hash_node_destructor<allocator<HashNodeScript>>>>::destroy_10(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeValue) {
        UniquePtrString16HashValueTypeValue::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>>,
    ) {
        <unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>>>::destroy_6(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeI32) {
        UniquePtrString16HashValueTypeI32::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>>) {
        <unique_ptr_2<HashNodeI32Pair, __hash_node_destructor<allocator<HashNodeI32Pair>>>>::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>,
    ) {
        <unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>>::destroy_7(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>,
    ) {
        <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<HashNodeI32V8DebuggerAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8DebuggerAgentImpl>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeI32V8RuntimeAgentImpl, __hash_node_destructor<allocator<HashNodeI32V8RuntimeAgentImpl>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeAsyncStackTraceVoid, __hash_node_destructor<allocator<HashNodeAsyncStackTraceVoid>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeVoid_2, __hash_node_destructor<allocator<HashNodeUsizeVoid_2>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeVoid_2, __hash_node_destructor<allocator<HashNodeUsizeVoid_2>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeVoid_2, __hash_node_destructor<allocator<HashNodeUsizeVoid_2>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<HashNodeSerializerReference, __hash_node_destructor<allocator<HashNodeSerializerReference>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>,
    ) {
        <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmWrapperHandle) { UniquePtrWasmWrapperHandle::destroy_3(this) }
}

impl rt::Destroy for UniquePtrEvaluateCallbackSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackSharedPtr) {
        UniquePtrEvaluateCallbackSharedPtr::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrU32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashNode) { UniquePtrU32HashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTraceStateObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTraceStateObserver) { UniquePtrTraceStateObserver::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrAllocationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationObserver) { UniquePtrAllocationObserver::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeEntry) { UniquePtrCodeEntry::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHandle) { UniquePtrHeapObjectHandle::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrModuleZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrModuleZoneAllocator) { UniquePtrModuleZoneAllocator::destroy_2(this) }
}

impl rt::Destroy for UniquePtrStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHandle) { UniquePtrStringHandle::destroy_2(this) }
}

impl rt::Destroy for UniquePtrIsolateHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateHashNode) { UniquePtrIsolateHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTagged) { UniquePtrHeapObjectTagged::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectTagged) { UniquePtrObjectTagged::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSourceTextModuleTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleTagged) { UniquePtrSourceTextModuleTagged::destroy_2(this) }
}

impl rt::Destroy for UniquePtrNodeHashNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeHashNodeAllocator) { UniquePtrNodeHashNodeAllocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrNodeHashNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeHashNodeZoneAllocator) {
        UniquePtrNodeHashNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashNodeZoneAllocator) {
        UniquePtrOpIndexHashNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInlinedAllocationHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationHashNode) {
        UniquePtrInlinedAllocationHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleHashNode) { UniquePtrNativeModuleHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCanonicalGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalGroup) { UniquePtrCanonicalGroup::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCanonicalSingletonGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalSingletonGroup) {
        UniquePtrCanonicalSingletonGroup::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodeHashNode) { UniquePtrWasmCodeHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrWeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakPtr) { UniquePtrWeakPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrString16HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashNode) { UniquePtrString16HashNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrVoidHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidHashNode) { UniquePtrVoidHashNode::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<__loop, default_delete<__loop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__loop, default_delete<__loop>>) {
        unique_ptr::<__loop, default_delete<__loop>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<__node, default_delete<__node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__node, default_delete<__node>>) {
        unique_ptr::<__node, default_delete<__node>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrI8State {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8State) { UniquePtrI8State::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>) {
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::destroy_thread_struct(this)
    }
}

impl rt::Destroy for unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>) {
        <unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16Allocator) { UniquePtrU16Allocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrMemoryChunkTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkTreeNode) { UniquePtrMemoryChunkTreeNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrAstModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstModuleRequest) { UniquePtrAstModuleRequest::destroy_2(this) }
}

impl rt::Destroy for unique_ptr_2<__tree_node<*const graph::Block, *const graph::Block>, TreeDeleterBlockCmp> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<__tree_node<*const graph::Block, *const graph::Block>, TreeDeleterBlockCmp>,
    ) {
        <unique_ptr_2<__tree_node<*const graph::Block, *const graph::Block>, TreeDeleterBlockCmp>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBlockTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockTreeNode) { UniquePtrBlockTreeNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrHeapObjectHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHeader) { UniquePtrHeapObjectHeader::destroy_3(this) }
}

impl rt::Destroy for UniquePtrWeakCallbackItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakCallbackItem) { UniquePtrWeakCallbackItem::destroy_3(this) }
}

impl rt::Destroy for UniquePtrI32TreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeAllocator) { UniquePtrI32TreeNodeAllocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrI32TreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeZoneAllocator) {
        UniquePtrI32TreeNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>) {
        <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>>::destroy_i8(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>,
    ) {
        <unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>,
    ) {
        <unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>>::destroy_measure_unit(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>,
    ) {
        <unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>>::destroy_3(
            this,
        )
    }
}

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
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>>,
    ) {
        <unique_ptr_2<TreeNodeAstRawString, __tree_node_destructor<ZoneAllocator<TreeNodeAstRawString>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeSourceTextModuleDescriptorEntry_2,
        __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry_2>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourceTextModuleDescriptorEntry_2,
            __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry_2>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeSourceTextModuleDescriptorEntry_2,
            __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry_2>>,
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>>) {
        <unique_ptr_2<TreeNodeU8Ptr, __tree_node_destructor<allocator<TreeNodeU8Ptr>>>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for UniquePtrF64ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrF64ValueType) { UniquePtrF64ValueType::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>>) {
        <unique_ptr_2<TreeNodeU32F64, __tree_node_destructor<ZoneAllocator<TreeNodeU32F64>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>>,
    ) {
        <unique_ptr_2<TreeNodeOsrScopeState, __tree_node_destructor<ZoneAllocator<TreeNodeOsrScopeState>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>>,
    ) {
        <unique_ptr_2<TreeNodeStackSegment, __tree_node_destructor<allocator<TreeNodeStackSegment>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>,
    ) {
        <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::destroy_3(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>>,
    ) {
        <unique_ptr_2<TreeNodeI32UnorderedSet, __tree_node_destructor<allocator<TreeNodeI32UnorderedSet>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>>,
    ) {
        <unique_ptr_2<TreeNodeCaseClause, __tree_node_destructor<allocator<TreeNodeCaseClause>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>>) {
        <unique_ptr_2<TreeNodeScript, __tree_node_destructor<allocator<TreeNodeScript>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>>) {
        <unique_ptr_2<TreeNodeJumpInfo, __tree_node_destructor<allocator<TreeNodeJumpInfo>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>>,
    ) {
        <unique_ptr_2<TreeNodeI32ZoneMap, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneMap>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>>,
    ) {
        <unique_ptr_2<TreeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeBasicBlock>>>>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeInductionVariable, __tree_node_destructor<ZoneAllocator<TreeNodeInductionVariable>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>) {
        <unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>>::destroy::<()>(this)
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
        <unique_ptr_2<TreeNodeNodePersistentMapI32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>>,
    ) {
        <unique_ptr_2<TreeNodePhiMapValue, __tree_node_destructor<ZoneAllocator<TreeNodePhiMapValue>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeContextScopeInfo, __tree_node_destructor<ZoneAllocator<TreeNodeContextScopeInfo>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>>,
    ) {
        <unique_ptr_2<TreeNodeInt32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeInt32Constant>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeSmiConstant, __tree_node_destructor<ZoneAllocator<TreeNodeSmiConstant>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeTaggedIndexConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTaggedIndexConstant>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>>,
    ) {
        <unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>>>::destroy::<()>(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodeV8InspectorSessionImpl, __tree_node_destructor<allocator<TreeNodeV8InspectorSessionImpl>>>>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrIsizeValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeValueType) { UniquePtrIsizeValueType::destroy_11(this) }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeIntPtrConstant, __tree_node_destructor<ZoneAllocator<TreeNodeIntPtrConstant>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>>) {
        <unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>>,
    ) {
        <unique_ptr_2<TreeNodeI32I32Pair, __tree_node_destructor<allocator<TreeNodeI32I32Pair>>>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>>) {
        <unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>>,
    ) {
        <unique_ptr_2<TreeNodeU32UsizePair, __tree_node_destructor<allocator<TreeNodeU32UsizePair>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>) {
        <unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>>::destroy::<()>(this)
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
        <unique_ptr_2<TreeNodeBranchCondition, __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>) {
        <unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>>>::destroy_2(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodeInstructionOperand, __tree_node_destructor<ZoneAllocator<TreeNodeInstructionOperand>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizePairString, __tree_node_destructor<allocator<TreeNodeUsizePairString>>>>::destroy_5(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrStringValueTypeCalendar {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeCalendar) {
        UniquePtrStringValueTypeCalendar::destroy_calendar(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeDateTimePatternGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeDateTimePatternGenerator) {
        UniquePtrStringValueTypeDateTimePatternGenerator::destroy_date_time_pattern_generator(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeSimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeSimpleDateFormat) {
        UniquePtrStringValueTypeSimpleDateFormat::destroy_simple_date_format(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>,
    ) {
        <unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>,
    ) {
        <unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>>::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrSlotKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSlotKind) { UniquePtrSlotKind::destroy_2(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>>) {
        <unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>>,
    ) {
        <unique_ptr_2<TreeNodeBoolU32, __tree_node_destructor<ZoneAllocator<TreeNodeBoolU32>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>) {
        <unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<TreeNodeStringBasicStringU32, __tree_node_destructor<allocator<TreeNodeStringBasicStringU32>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>>,
    ) {
        <unique_ptr_2<TreeNodeU32PairU8, __tree_node_destructor<allocator<TreeNodeU32PairU8>>>>::destroy::<()>(this)
    }
}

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
        >>::destroy_9(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>>,
    ) {
        <unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>>>::destroy_9(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>) {
        <unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>>,
    ) {
        <unique_ptr_2<TreeNodeInliningTree, __tree_node_destructor<ZoneAllocator<TreeNodeInliningTree>>>>::destroy_2(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodeNodeObservation, __tree_node_destructor<ZoneAllocator<TreeNodeNodeObservation>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>) {
        <unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>>::destroy::<()>(this)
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
        <unique_ptr_2<TreeNodeNodePersistentMapU32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>>>::destroy_2(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>,
    ) {
        <unique_ptr_2<TreeNodeUint32Constant, __tree_node_destructor<ZoneAllocator<TreeNodeUint32Constant>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>>,
    ) {
        <unique_ptr_2<TreeNodeMovableLabel, __tree_node_destructor<ZoneAllocator<TreeNodeMovableLabel>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>>) {
        <unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>>>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>>,
    ) {
        <unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>>) {
        <unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeAllocationNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeAllocationNode) {
        UniquePtrUsizeValueTypeAllocationNode::destroy_11(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeWasmCode) { UniquePtrUsizeValueTypeWasmCode::destroy_11(this) }
}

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
        <unique_ptr_2<TreeNodeU32UsizeValueType, __tree_node_destructor<allocator<TreeNodeU32UsizeValueType>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>>,
    ) {
        <unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>>>::destroy_3(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>,
    ) {
        <unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>) {
        <unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>>,
    ) {
        <unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>>>::destroy_3(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodeFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeFloat64Constant>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeHeapConstantUsize, __tree_node_destructor<ZoneAllocator<TreeNodeHeapConstantUsize>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeHoleyFloat64Constant, __tree_node_destructor<ZoneAllocator<TreeNodeHoleyFloat64Constant>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>) {
        <unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>>::destroy_3(this)
    }
}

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
        >>::destroy::<()>(this)
    }
}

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
        <unique_ptr_2<TreeNodeWasmCompileControls, __tree_node_destructor<allocator<TreeNodeWasmCompileControls>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>) {
        <unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeHeadAndTailIsolate, __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>>>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLabel) { UniquePtrLabel::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>>,
    ) {
        <unique_ptr_2<TreeNodeRootConstant, __tree_node_destructor<ZoneAllocator<TreeNodeRootConstant>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>>) {
        <unique_ptr_2<TreeNodeU32Smi, __tree_node_destructor<ZoneAllocator<TreeNodeU32Smi>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeZone, __tree_node_destructor<allocator<TreeNodeUsizeZone>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<TreeNodeAstNodeSourceRanges, __tree_node_destructor<ZoneAllocator<TreeNodeAstNodeSourceRanges>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeMigrateMovesDummy, __tree_node_destructor<ZoneAllocator<TreeNodeMigrateMovesDummy>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeMoveKey, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeMoveKey>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeBasicBlock, __tree_node_destructor<ZoneAllocator<TreeNodeNodeBasicBlock>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplValueType) {
        UniquePtrCodeAssemblerVariableImplValueType::destroy::<()>(this)
    }
}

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
        >>::destroy_3(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeTrustedConstant, __tree_node_destructor<ZoneAllocator<TreeNodeTrustedConstant>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>>,
    ) {
        <unique_ptr_2<TreeNodeUsePosition, __tree_node_destructor<ZoneAllocator<TreeNodeUsePosition>>>>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>,
    ) {
        <unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeMapRefZoneVector, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneVector>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>) {
        <unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>>::destroy::<()>(this)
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
        <unique_ptr_2<TreeNodeMapRefZoneCompactSet, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeVector, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVector>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>) {
        <unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>) {
        <unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>>,
    ) {
        <unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>,
    ) {
        <unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>>::destroy::<()>(this)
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
        >>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>) {
        <unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>>::destroy::<()>(this)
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
        <unique_ptr_2<TreeNodeFieldOrElementValue, __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeBlockAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeBlockAssessments>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeDelayedAssessments, __tree_node_destructor<ZoneAllocator<TreeNodeDelayedAssessments>>>>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        >>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeI32TopLevelLiveRange, __tree_node_destructor<ZoneAllocator<TreeNodeI32TopLevelLiveRange>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeAllocatedOperand, __tree_node_destructor<ZoneAllocator<TreeNodeAllocatedOperand>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>) {
        <unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>>,
    ) {
        <unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>>,
    ) {
        <unique_ptr_2<TreeNodeUsizeOpIndex, __tree_node_destructor<ZoneAllocator<TreeNodeUsizeOpIndex>>>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrOpIndexValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexValueType) { UniquePtrOpIndexValueType::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>>) {
        <unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>>>::destroy_3(this)
    }
}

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
        <unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>>>::destroy_2(this)
    }
}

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
        <unique_ptr_2<TreeNodeBoundsCheckInfo, __tree_node_destructor<ZoneAllocator<TreeNodeBoundsCheckInfo>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodeUse, __tree_node_destructor<allocator<TreeNodeNodeUse>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodeUse, __tree_node_destructor<allocator<TreeNodeNodeUse>>>) {
        <unique_ptr_2<TreeNodeNodeUse, __tree_node_destructor<allocator<TreeNodeNodeUse>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>>) {
        <unique_ptr_2<TreeNodeRange, __tree_node_destructor<ZoneAllocator<TreeNodeRange>>>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>,
    ) {
        <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleCacheKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleCacheKey) { UniquePtrNativeModuleCacheKey::destroy_4(this) }
}

impl rt::Destroy for UniquePtrString16ValueTypeDisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeDisassemblyCollectorImpl) {
        UniquePtrString16ValueTypeDisassemblyCollectorImpl::destroy_9(this)
    }
}

impl rt::Destroy for UniquePtrString16ValueTypeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeLocation) {
        UniquePtrString16ValueTypeLocation::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>>>::destroy_4(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>>,
    ) {
        <unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>>>::destroy_3(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrNativeModuleTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleTreeNode) { UniquePtrNativeModuleTreeNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringView) { UniquePtrStringView::destroy_3(this) }
}

impl rt::Destroy for UniquePtrValueNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeTuple) { UniquePtrValueNodeTuple::destroy_2(this) }
}

impl rt::Destroy for UniquePtrU32TreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeAllocator) { UniquePtrU32TreeNodeAllocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrU32TreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeZoneAllocator) {
        UniquePtrU32TreeNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>) {
        <unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>>::destroy_usize(this)
    }
}

impl rt::Destroy for UniquePtrUsizeTreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeTreeNodeAllocator) { UniquePtrUsizeTreeNodeAllocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAddressRegion) { UniquePtrAddressRegion::destroy_3(this) }
}

impl rt::Destroy for UniquePtrElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrElementsKind) { UniquePtrElementsKind::destroy_3(this) }
}

impl rt::Destroy for UniquePtrSourceTextModuleHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleHandle) { UniquePtrSourceTextModuleHandle::destroy_2(this) }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment) { UniquePtrSegmentedTableSegment::destroy_3(this) }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_2) { UniquePtrSegmentedTableSegment_2::destroy_3(this) }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_3) { UniquePtrSegmentedTableSegment_3::destroy_3(this) }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_4) { UniquePtrSegmentedTableSegment_4::destroy_3(this) }
}

impl rt::Destroy for UniquePtrAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAccessorPair) { UniquePtrAccessorPair::destroy_3(this) }
}

impl rt::Destroy for UniquePtrVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVariable) { UniquePtrVariable::destroy_3(this) }
}

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplTreeNode) {
        UniquePtrCodeAssemblerVariableImplTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstructionOperandZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionOperandZoneAllocator) {
        UniquePtrInstructionOperandZoneAllocator::destroy_2(this)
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

impl rt::Destroy for UniquePtrNodeTreeNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeTreeNodeAllocator) { UniquePtrNodeTreeNodeAllocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrNodeTreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeTreeNodeZoneAllocator) {
        UniquePtrNodeTreeNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberAllocator) { UniquePtrRpoNumberAllocator::destroy_3(this) }
}

impl rt::Destroy for UniquePtrRpoNumberZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberZoneAllocator) { UniquePtrRpoNumberZoneAllocator::destroy_2(this) }
}

impl rt::Destroy for UniquePtrOpIndexTreeNodeZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexTreeNodeZoneAllocator) {
        UniquePtrOpIndexTreeNodeZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrStoreOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreOp) { UniquePtrStoreOp::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockTreeNode) { UniquePtrBasicBlockTreeNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrInlinedAllocationTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationTreeNode) {
        UniquePtrInlinedAllocationTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrPropertyKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyKey) { UniquePtrPropertyKey::destroy_2(this) }
}

impl rt::Destroy for UniquePtrValueNodeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeTreeNode) { UniquePtrValueNodeTreeNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrString16TreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16TreeNode) { UniquePtrString16TreeNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrVoidTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidTreeNode) { UniquePtrVoidTreeNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrPersistentNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPersistentNode) { UniquePtrPersistentNode::destroy_3(this) }
}

impl rt::Destroy for unique_ptr<ostream, default_delete<ostream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ostream, default_delete<ostream>>) {
        unique_ptr::<ostream, default_delete<ostream>>::destroy_ostream(this)
    }
}

impl rt::Destroy for UniquePtrPendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPendingAssessment) { UniquePtrPendingAssessment::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n>) {
        <unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32PairTemporaryBufferDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairTemporaryBufferDeleter) {
        UniquePtrI32PairTemporaryBufferDeleter::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairAllocator) { UniquePtrI32PairAllocator::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanU8, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanU8, *mut __destruct_n>) {
        <unique_ptr_2<PairU8SpanU8, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanU8, __temporary_buffer_deleter<PairU8SpanU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanU8, __temporary_buffer_deleter<PairU8SpanU8>>) {
        <unique_ptr_2<PairU8SpanU8, __temporary_buffer_deleter<PairU8SpanU8>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n>) {
        <unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n>>::destroy_domain_dispatcher(this)
    }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>>,
    ) {
        <unique_ptr_2<PairU8SpanDomainDispatcher, __temporary_buffer_deleter<PairU8SpanDomainDispatcher>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrUsizePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePairAllocator) { UniquePtrUsizePairAllocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStringTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringTagged) { UniquePtrStringTagged::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultForegroundTaskRunnerNestability) {
        UniquePtrDefaultForegroundTaskRunnerNestability::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrFnPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFnPair) { UniquePtrFnPair::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdleTask) { UniquePtrIdleTask::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTaskAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskAllocator) { UniquePtrTaskAllocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobUniquePtr) {
        UniquePtrTurbofanCompilationJobUniquePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedEventBase) { UniquePtrDelayedEventBase::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrV8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8ConsoleMessage) { UniquePtrV8ConsoleMessage::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
    ) {
        unique_ptr::<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>) {
        unique_ptr::<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32VectorDefaultDelete {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32VectorDefaultDelete) {
        UniquePtrI32VectorDefaultDelete::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>) {
        unique_ptr::<VectorBreakLocation, default_delete<VectorBreakLocation>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>) {
        unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>) {
        unique_ptr::<VectorDebugSymbols, default_delete<VectorDebugSymbols>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorLocation, default_delete<VectorLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorLocation, default_delete<VectorLocation>>) {
        unique_ptr::<VectorLocation, default_delete<VectorLocation>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>) {
        unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>) {
        unique_ptr::<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorScope, default_delete<VectorScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScope, default_delete<VectorScope>>) {
        unique_ptr::<VectorScope, default_delete<VectorScope>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>) {
        unique_ptr::<VectorScriptPosition, default_delete<VectorScriptPosition>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>) {
        unique_ptr::<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) {
        unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) {
        unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>) {
        unique_ptr::<VectorCoverageRange, default_delete<VectorCoverageRange>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>) {
        unique_ptr::<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>) {
        unique_ptr::<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>) {
        unique_ptr::<VectorProfileNode, default_delete<VectorProfileNode>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>) {
        unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>) {
        unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>) {
        unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>) {
        unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
    ) {
        unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::destroy_4(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
    ) {
        unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>) {
        unique_ptr::<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>) {
        unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>) {
        unique_ptr::<VectorRemoteObject, default_delete<VectorRemoteObject>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>) {
        unique_ptr::<VectorDomain_2, default_delete<VectorDomain_2>>::destroy_4(this)
    }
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
    unsafe fn destroy(this: *mut UniquePtrString16Vector) { UniquePtrString16Vector::destroy_4(this) }
}

impl rt::Destroy for unique_ptr<Duration, default_delete<Duration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Duration, default_delete<Duration>>) {
        unique_ptr::<Duration, default_delete<Duration>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<Instant, default_delete<Instant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Instant, default_delete<Instant>>) {
        unique_ptr::<Instant, default_delete<Instant>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<ParsedDate, default_delete<ParsedDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedDate, default_delete<ParsedDate>>) {
        unique_ptr::<ParsedDate, default_delete<ParsedDate>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>) {
        unique_ptr::<ParsedDateTime, default_delete<ParsedDateTime>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>) {
        unique_ptr::<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<PlainDate, default_delete<PlainDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainDate, default_delete<PlainDate>>) {
        unique_ptr::<PlainDate, default_delete<PlainDate>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<PlainDateTime, default_delete<PlainDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainDateTime, default_delete<PlainDateTime>>) {
        unique_ptr::<PlainDateTime, default_delete<PlainDateTime>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>) {
        unique_ptr::<PlainMonthDay, default_delete<PlainMonthDay>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<PlainTime, default_delete<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainTime, default_delete<PlainTime>>) {
        unique_ptr::<PlainTime, default_delete<PlainTime>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>) {
        unique_ptr::<PlainYearMonth, default_delete<PlainYearMonth>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<Provider, default_delete<Provider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Provider, default_delete<Provider>>) {
        unique_ptr::<Provider, default_delete<Provider>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>) {
        unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::destroy_5(this)
    }
}

impl rt::Destroy for SandboxChars {
    #[inline(always)]
    unsafe fn destroy(this: *mut SandboxChars) { SandboxChars::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUsizeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeRecyclingZoneAllocator) {
        UniquePtrUsizeRecyclingZoneAllocator::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<*mut usize, default_delete<*mut usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<*mut usize, default_delete<*mut usize>>) {
        unique_ptr::<*mut usize, default_delete<*mut usize>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<AllocationProfile, default_delete<AllocationProfile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocationProfile, default_delete<AllocationProfile>>) {
        unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationProfileNode) { UniquePtrAllocationProfileNode::destroy::<()>(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>) {
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>) {
        unique_ptr::<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>) {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<CppHeap, default_delete<CppHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppHeap, default_delete<CppHeap>>) {
        unique_ptr::<CppHeap, default_delete<CppHeap>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>) {
        unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>) {
        unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<Extension, default_delete<Extension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Extension, default_delete<Extension>>) {
        unique_ptr::<Extension, default_delete<Extension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScript) { UniquePtrScript::destroy_2::<()>(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IdleTask, default_delete<IdleTask>>) {
        unique_ptr::<IdleTask, default_delete<IdleTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_source_info_t, default_delete<wasm_source_info_t>>) {
        unique_ptr::<wasm_source_info_t, default_delete<wasm_source_info_t>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JobHandle, default_delete<JobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobHandle, default_delete<JobHandle>>) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JobTask, default_delete<JobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTask, default_delete<JobTask>>) {
        unique_ptr::<JobTask, default_delete<JobTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>) {
        unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<Platform, default_delete<Platform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Platform, default_delete<Platform>>) {
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>) {
        unique_ptr::<PropertyDescriptor, default_delete<PropertyDescriptor>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>) {
        unique_ptr::<ScopedBlockingCall, default_delete<ScopedBlockingCall>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>) {
        unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CachedData, default_delete<CachedData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CachedData, default_delete<CachedData>>) {
        unique_ptr::<CachedData, default_delete<CachedData>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>) {
        unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>) {
        unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>,
    ) {
        unique_ptr::<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>) {
        unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<Task, default_delete<Task>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Task, default_delete<Task>>) {
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<TracingController, default_delete<TracingController>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracingController, default_delete<TracingController>>) {
        unique_ptr::<TracingController, default_delete<TracingController>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>) {
        unique_ptr::<WasmStreamingImpl, default_delete<WasmStreamingImpl>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>) {
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>,
    ) {
        unique_ptr::<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>) {
        unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>,
    ) {
        unique_ptr::<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<RegionAllocator, default_delete<RegionAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegionAllocator, default_delete<RegionAllocator>>) {
        unique_ptr::<RegionAllocator, default_delete<RegionAllocator>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>,
    ) {
        unique_ptr::<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<RecursionLevel, default_delete<RecursionLevel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecursionLevel, default_delete<RecursionLevel>>) {
        unique_ptr::<RecursionLevel, default_delete<RecursionLevel>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<PropertyIterator, default_delete<PropertyIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyIterator, default_delete<PropertyIterator>>) {
        unique_ptr::<PropertyIterator, default_delete<PropertyIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ScopeIterator, default_delete<ScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopeIterator, default_delete<ScopeIterator>>) {
        unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>) {
        unique_ptr::<StackTraceIterator, default_delete<StackTraceIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>>) {
        unique_ptr::<AsyncCompilationResolver, default_delete<AsyncCompilationResolver>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncGC, default_delete<AsyncGC>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncGC, default_delete<AsyncGC>>) {
        unique_ptr::<AsyncGC, default_delete<AsyncGC>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<CancelableFuncTask, default_delete<CancelableFuncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableFuncTask, default_delete<CancelableFuncTask>>) {
        unique_ptr::<CancelableFuncTask, default_delete<CancelableFuncTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>>) {
        unique_ptr::<CancelableIdleFuncTask, default_delete<CancelableIdleFuncTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        unique_ptr::<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>>) {
        unique_ptr::<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>) {
        unique_ptr::<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>) {
        unique_ptr::<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>>) {
        unique_ptr::<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>>) {
        unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>>) {
        unique_ptr::<MoveListenerImpl, default_delete<MoveListenerImpl>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>) {
        unique_ptr::<ParallelClearingJob, default_delete<ParallelClearingJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ParallelItem, default_delete<ParallelItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelItem, default_delete<ParallelItem>>) {
        unique_ptr::<ParallelItem, default_delete<ParallelItem>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob) {
        UniquePtrParallelWeakHandlesProcessorJob::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob_2) {
        UniquePtrParallelWeakHandlesProcessorJob_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>) {
        unique_ptr::<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>) {
        unique_ptr::<RunInterruptsTask, default_delete<RunInterruptsTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<SourceStream, default_delete<SourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SourceStream, default_delete<SourceStream>>) {
        unique_ptr::<SourceStream, default_delete<SourceStream>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>,
    ) {
        unique_ptr::<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>) {
        unique_ptr::<ActivateMemoryReducerTask, default_delete<ActivateMemoryReducerTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>) {
        unique_ptr::<AlignedCachedData, default_delete<AlignedCachedData>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>,
    ) {
        unique_ptr::<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>::destroy_2::<()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<SweepingJob, default_delete<SweepingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SweepingJob, default_delete<SweepingJob>>) {
        unique_ptr::<SweepingJob, default_delete<SweepingJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>) {
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>) {
        unique_ptr::<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>) {
        unique_ptr::<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BackingStore, default_delete<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStore, default_delete<BackingStore>>) {
        unique_ptr::<BackingStore, default_delete<BackingStore>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>) {
        unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>) {
        unique_ptr::<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>>) {
        unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CancelableTask, default_delete<CancelableTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelableTask, default_delete<CancelableTask>>) {
        unique_ptr::<CancelableTask, default_delete<CancelableTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>>) {
        unique_ptr::<CodeAddressMap, default_delete<CodeAddressMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>) {
        unique_ptr::<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CodeSpace, default_delete<CodeSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeSpace, default_delete<CodeSpace>>) {
        unique_ptr::<CodeSpace, default_delete<CodeSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompilationStatistics, default_delete<CompilationStatistics>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationStatistics, default_delete<CompilationStatistics>>) {
        unique_ptr::<CompilationStatistics, default_delete<CompilationStatistics>>::destroy_6::<Malloced>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>) {
        unique_ptr::<JobTaskMajor, default_delete<JobTaskMajor>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>) {
        unique_ptr::<JobTaskMinor, default_delete<JobTaskMinor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>>) {
        unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<TaskState, default_delete<TaskState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskState, default_delete<TaskState>>) {
        unique_ptr::<TaskState, default_delete<TaskState>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        >(this)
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
        unique_ptr::<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>) {
        unique_ptr::<ConsumedPreparseData, default_delete<ConsumedPreparseData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Coverage, default_delete<Coverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Coverage, default_delete<Coverage>>) {
        unique_ptr::<Coverage, default_delete<Coverage>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>>) {
        unique_ptr::<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>>) {
        unique_ptr::<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppMarkingState, default_delete<CppMarkingState>>) {
        unique_ptr::<CppMarkingState, default_delete<CppMarkingState>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrSampleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSampleInfo) { UniquePtrSampleInfo::destroy::<()>(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>,
    ) {
        unique_ptr::<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>) {
        unique_ptr::<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugPropertyIterator, default_delete<DebugPropertyIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugPropertyIterator, default_delete<DebugPropertyIterator>>) {
        unique_ptr::<DebugPropertyIterator, default_delete<DebugPropertyIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>>) {
        unique_ptr::<DebugScopeIterator, default_delete<DebugScopeIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptimizationLiteral) { UniquePtrDeoptimizationLiteral::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<DisplayNamesInternal, default_delete<DisplayNamesInternal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DisplayNamesInternal, default_delete<DisplayNamesInternal>>) {
        unique_ptr::<DisplayNamesInternal, default_delete<DisplayNamesInternal>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>) {
        unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Evacuator, default_delete<Evacuator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Evacuator, default_delete<Evacuator>>) {
        unique_ptr::<Evacuator, default_delete<Evacuator>>::destroy_6::<Malloced>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>) {
        unique_ptr::<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>::destroy::<(), (), ()>(
            this,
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<FreeList, default_delete<FreeList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FreeList, default_delete<FreeList>>) {
        unique_ptr::<FreeList, default_delete<FreeList>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<GCExtension, default_delete<GCExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCExtension, default_delete<GCExtension>>) {
        unique_ptr::<GCExtension, default_delete<GCExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>>) {
        unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>,
    ) {
        unique_ptr::<GlobalSafepointInterruptTask, default_delete<GlobalSafepointInterruptTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrSourceTextModuleInState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleInState) {
        UniquePtrSourceTextModuleInState::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTrustedObject) { UniquePtrTrustedObject::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>,
    ) {
        unique_ptr::<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrHeapEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapEntryAllocator) { UniquePtrHeapEntryAllocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapGraphEdge) { UniquePtrHeapGraphEdge::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<HeapProfiler, default_delete<HeapProfiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapProfiler, default_delete<HeapProfiler>>) {
        unique_ptr::<HeapProfiler, default_delete<HeapProfiler>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>) {
        unique_ptr::<HeapSnapshot, default_delete<HeapSnapshot>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>>) {
        unique_ptr::<HeartbeatTask, default_delete<HeartbeatTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>) {
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>) {
        unique_ptr::<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<JitLogger, default_delete<JitLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JitLogger, default_delete<JitLogger>>) {
        unique_ptr::<JitLogger, default_delete<JitLogger>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>) {
        unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
    ) {
        unique_ptr::<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>>) {
        unique_ptr::<LimitBasedMemoryReducer, default_delete<LimitBasedMemoryReducer>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<LogFile, default_delete<LogFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogFile, default_delete<LogFile>>) {
        unique_ptr::<LogFile, default_delete<LogFile>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>) {
        unique_ptr::<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>>) {
        unique_ptr::<LowLevelLogger, default_delete<LowLevelLogger>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>>) {
        unique_ptr::<MainMarkingVisitor, default_delete<MainMarkingVisitor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>>) {
        unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingWorklists, default_delete<MarkingWorklists>>) {
        unique_ptr::<MarkingWorklists, default_delete<MarkingWorklists>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>) {
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        unique_ptr::<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryPool, default_delete<MemoryPool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryPool, default_delete<MemoryPool>>) {
        unique_ptr::<MemoryPool, default_delete<MemoryPool>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>) {
        unique_ptr::<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>) {
        unique_ptr::<MemoryPressureInterruptTask, default_delete<MemoryPressureInterruptTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<MemoryReducer, default_delete<MemoryReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducer, default_delete<MemoryReducer>>) {
        unique_ptr::<MemoryReducer, default_delete<MemoryReducer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>) {
        unique_ptr::<MemoryReducerTimerTask, default_delete<MemoryReducerTimerTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryReducerBase, default_delete<MemoryReducerBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryReducerBase, default_delete<MemoryReducerBase>>) {
        unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>) {
        unique_ptr::<MinorGCJobTask, default_delete<MinorGCJobTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>>) {
        unique_ptr::<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectIterator, default_delete<ObjectIterator>>) {
        unique_ptr::<ObjectIterator, default_delete<ObjectIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>) {
        unique_ptr::<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OldSpace, default_delete<OldSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OldSpace, default_delete<OldSpace>>) {
        unique_ptr::<OldSpace, default_delete<OldSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>) {
        unique_ptr::<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>,
    ) {
        unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::destroy_2::<()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        unique_ptr::<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>) {
        unique_ptr::<PageEvacuationJob, default_delete<PageEvacuationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>>) {
        unique_ptr::<PagedNewSpace, default_delete<PagedNewSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBlockState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState) { UniquePtrBlockState::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBlockState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState_2) { UniquePtrBlockState_2::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PerfBasicLogger, default_delete<PerfBasicLogger>>) {
        unique_ptr::<PerfBasicLogger, default_delete<PerfBasicLogger>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PerfJitLogger, default_delete<PerfJitLogger>>) {
        unique_ptr::<PerfJitLogger, default_delete<PerfJitLogger>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PersistentHandles, default_delete<PersistentHandles>>) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<PluralRulesInternal, default_delete<PluralRulesInternal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PluralRulesInternal, default_delete<PluralRulesInternal>>) {
        unique_ptr::<PluralRulesInternal, default_delete<PluralRulesInternal>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>) {
        unique_ptr::<PointersUpdatingJob, default_delete<PointersUpdatingJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Profiler, default_delete<Profiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Profiler, default_delete<Profiler>>) {
        unique_ptr::<Profiler, default_delete<Profiler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>) {
        unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>) {
        unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::destroy_2::<()>(this)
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
        >(this)
    }
}

impl rt::Destroy for UniquePtrCompressedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompressedEntry) { UniquePtrCompressedEntry::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<AllocationNode, default_delete<AllocationNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) {
        unique_ptr::<AllocationNode, default_delete<AllocationNode>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>) {
        unique_ptr::<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Scavenger, default_delete<Scavenger>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Scavenger, default_delete<Scavenger>>) {
        unique_ptr::<Scavenger, default_delete<Scavenger>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>,
    ) {
        unique_ptr::<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>) {
        unique_ptr::<ScavengerJobTask, default_delete<ScavengerJobTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>) {
        unique_ptr::<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>>) {
        unique_ptr::<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>) {
        unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SharedSpace, default_delete<SharedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedSpace, default_delete<SharedSpace>>) {
        unique_ptr::<SharedSpace, default_delete<SharedSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>>,
    ) {
        unique_ptr::<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<SharedTrustedSpace, default_delete<SharedTrustedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedTrustedSpace, default_delete<SharedTrustedSpace>>) {
        unique_ptr::<SharedTrustedSpace, default_delete<SharedTrustedSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>) {
        unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::destroy_6::<Malloced>(this)
    }
}

impl rt::Destroy for unique_ptr<Space, default_delete<Space>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Space, default_delete<Space>>) {
        unique_ptr::<Space, default_delete<Space>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>>) {
        unique_ptr::<StatisticsExtension, default_delete<StatisticsExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StickySpace, default_delete<StickySpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StickySpace, default_delete<StickySpace>>) {
        unique_ptr::<StickySpace, default_delete<StickySpace>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>) {
        unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>) {
        unique_ptr::<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<BlockVector, default_delete<BlockVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BlockVector, default_delete<BlockVector>>) {
        unique_ptr::<BlockVector, default_delete<BlockVector>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StringTable, default_delete<StringTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringTable, default_delete<StringTable>>) {
        unique_ptr::<StringTable, default_delete<StringTable>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StringTableData, default_delete<StringTableData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringTableData, default_delete<StringTableData>>) {
        unique_ptr::<StringTableData, default_delete<StringTableData>>::destroy_6::<StringTableData>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>) {
        unique_ptr::<MajorSweeperJob, default_delete<MajorSweeperJob>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>) {
        unique_ptr::<MinorSweeperJob, default_delete<MinorSweeperJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Symbolizer, default_delete<Symbolizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Symbolizer, default_delete<Symbolizer>>) {
        unique_ptr::<Symbolizer, default_delete<Symbolizer>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>>) {
        unique_ptr::<TaskOnContextDispose, default_delete<TaskOnContextDispose>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Ticker, default_delete<Ticker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Ticker, default_delete<Ticker>>) {
        unique_ptr::<Ticker, default_delete<Ticker>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>>) {
        unique_ptr::<TriggerFailureExtension, default_delete<TriggerFailureExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>>) {
        unique_ptr::<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TrustedSpace, default_delete<TrustedSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TrustedSpace, default_delete<TrustedSpace>>) {
        unique_ptr::<TrustedSpace, default_delete<TrustedSpace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobPtr) {
        UniquePtrTurbofanCompilationJobPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>) {
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TypedSlots, default_delete<TypedSlots>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>) {
        unique_ptr::<TypedSlots, default_delete<TypedSlots>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>>) {
        unique_ptr::<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>) {
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>>) {
        unique_ptr::<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>) {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>>) {
        unique_ptr::<WeakObjectsLocal, default_delete<WeakObjectsLocal>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrYoungGenerationMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrYoungGenerationMarkingVisitor) {
        UniquePtrYoungGenerationMarkingVisitor::destroy::<(), (), ()>(this)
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
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>>) {
        unique_ptr::<YoungPendingAllocations, default_delete<YoungPendingAllocations>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Zone, default_delete<Zone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Zone, default_delete<Zone>>) {
        unique_ptr::<Zone, default_delete<Zone>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>) {
        unique_ptr::<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>) {
        unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>) {
        unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>) {
        unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<JobDispatcher, default_delete<JobDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobDispatcher, default_delete<JobDispatcher>>) {
        unique_ptr::<JobDispatcher, default_delete<JobDispatcher>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockRecyclingZoneAllocator) {
        UniquePtrBasicBlockRecyclingZoneAllocator::destroy::<()>(this)
    }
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

impl rt::Destroy for unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>>) {
        <unique_ptr_2<CaseInfo, __temporary_buffer_deleter<CaseInfo>>>::destroy::<()>(this)
    }
}

impl rt::Destroy
    for unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>,
    ) {
        unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::destroy_2::<
            (),
        >(this)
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
        unique_ptr::<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CodeGenerator, default_delete<CodeGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeGenerator, default_delete<CodeGenerator>>) {
        unique_ptr::<CodeGenerator, default_delete<CodeGenerator>>::destroy::<(), (), ()>(this)
    }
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

impl rt::Destroy for unique_ptr<JSHeapBroker, default_delete<JSHeapBroker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JSHeapBroker, default_delete<JSHeapBroker>>) {
        unique_ptr::<JSHeapBroker, default_delete<JSHeapBroker>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeAllocator) { UniquePtrNodeAllocator::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrNodeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeRecyclingZoneAllocator) {
        UniquePtrNodeRecyclingZoneAllocator::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>>) {
        unique_ptr::<PipelineCompilationJob, default_delete<PipelineCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrNodeState_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState_3) { UniquePtrNodeState_3::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrRpoNumberAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberAllocatorDestructor) {
        UniquePtrRpoNumberAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>) {
        unique_ptr::<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>::destroy_6::<Malloced>(
            this,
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
        unique_ptr::<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexRecyclingZoneAllocator) {
        UniquePtrOpIndexRecyclingZoneAllocator::destroy::<()>(this)
    }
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

impl rt::Destroy for UniquePtrBoolSnapshotTableEntryNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBoolSnapshotTableEntryNoKeyData) {
        UniquePtrBoolSnapshotTableEntryNoKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodeSnapshotTableEntryNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeSnapshotTableEntryNoKeyData) {
        UniquePtrValueNodeSnapshotTableEntryNoKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMapMaskAndOr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMapMaskAndOr) { UniquePtrMapMaskAndOr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryKeyData) {
        UniquePtrOpIndexSnapshotTableEntryKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryVariableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryVariableData) {
        UniquePtrOpIndexSnapshotTableEntryVariableData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryKeyData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryKeyData_2) {
        UniquePtrOpIndexSnapshotTableEntryKeyData_2::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStoreObservability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreObservability) { UniquePtrStoreObservability::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeSnapshotTableEntry) {
        UniquePtrTypeSnapshotTableEntry::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodeSnapshotTableEntryNoKeyData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeSnapshotTableEntryNoKeyData_2) {
        UniquePtrValueNodeSnapshotTableEntryNoKeyData_2::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodeSnapshotTableEntryObjectField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodeSnapshotTableEntryObjectField) {
        UniquePtrValueNodeSnapshotTableEntryObjectField::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueTypeSnapshotTableEntry) {
        UniquePtrValueTypeSnapshotTableEntry::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<SwitchOpCase, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SwitchOpCase, *mut __destruct_n>) {
        <unique_ptr_2<SwitchOpCase, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>>) {
        <unique_ptr_2<SwitchOpCase, __temporary_buffer_deleter<SwitchOpCase>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>) {
        unique_ptr::<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRegisterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegisterInfo) { UniquePtrRegisterInfo::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>>) {
        unique_ptr::<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>>) {
        unique_ptr::<PrototypeAssignments, default_delete<PrototypeAssignments>>::destroy_2::<()>(this)
    }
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

impl rt::Destroy for unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>) {
        unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>) {
        unique_ptr::<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>) {
        unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>,
    ) {
        unique_ptr::<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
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

impl rt::Destroy for unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>) {
        unique_ptr::<DelayedEventBase, default_delete<DelayedEventBase>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<RecorderTask, default_delete<RecorderTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecorderTask, default_delete<RecorderTask>>) {
        unique_ptr::<RecorderTask, default_delete<RecorderTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>) {
        unique_ptr::<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>) {
        unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<*mut Tree, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut Tree, *mut __destruct_n>) {
        <unique_ptr_2<*mut Tree, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<*mut Tree, __temporary_buffer_deleter<*mut Tree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut Tree, __temporary_buffer_deleter<*mut Tree>>) {
        <unique_ptr_2<*mut Tree, __temporary_buffer_deleter<*mut Tree>>>::destroy::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>>) {
        unique_ptr::<BackgroundCompileJob, default_delete<BackgroundCompileJob>>::destroy::<(), (), ()>(this)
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
        unique_ptr::<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>) {
        unique_ptr::<ClearWeakScriptHandleTask, default_delete<ClearWeakScriptHandleTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>) {
        unique_ptr::<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<QueueImpl, default_delete<QueueImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<QueueImpl, default_delete<QueueImpl>>) {
        unique_ptr::<QueueImpl, default_delete<QueueImpl>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>) {
        unique_ptr::<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        >(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>) {
        unique_ptr::<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>) {
        unique_ptr::<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>>) {
        unique_ptr::<WriteOutPGOTask, default_delete<WriteOutPGOTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>) {
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>) {
        unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompilationStateCallback, default_delete<CompilationStateCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationStateCallback, default_delete<CompilationStateCallback>>) {
        unique_ptr::<CompilationStateCallback, default_delete<CompilationStateCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>) {
        unique_ptr::<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>>) {
        unique_ptr::<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>) {
        unique_ptr::<CompilationEventCallback, default_delete<CompilationEventCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompilationState, default_delete<CompilationState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompilationState, default_delete<CompilationState>>) {
        unique_ptr::<CompilationState, default_delete<CompilationState>>::destroy_6::<CompilationState>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugInfo, default_delete<DebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugInfo, default_delete<DebugInfo>>) {
        unique_ptr::<DebugInfo, default_delete<DebugInfo>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>) {
        unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>>) {
        unique_ptr::<DeserializeCodeTask, default_delete<DeserializeCodeTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FastApiData, default_delete<FastApiData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FastApiData, default_delete<FastApiData>>) {
        unique_ptr::<FastApiData, default_delete<FastApiData>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>>) {
        unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
    ) {
        unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<NamesProvider, default_delete<NamesProvider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamesProvider, default_delete<NamesProvider>>) {
        unique_ptr::<NamesProvider, default_delete<NamesProvider>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<NativeModule, default_delete<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeModule, default_delete<NativeModule>>) {
        unique_ptr::<NativeModule, default_delete<NativeModule>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>) {
        unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfileInformation, default_delete<ProfileInformation>>) {
        unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StackMemory, default_delete<StackMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackMemory, default_delete<StackMemory>>) {
        unique_ptr::<StackMemory, default_delete<StackMemory>>::destroy_6::<Malloced>(this)
    }
}

impl rt::Destroy for unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>) {
        unique_ptr::<StreamingDecoder, default_delete<StreamingDecoder>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>>) {
        unique_ptr::<DecodeFunctionBody, default_delete<DecodeFunctionBody>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>>) {
        unique_ptr::<DecodeFunctionLength, default_delete<DecodeFunctionLength>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>) {
        unique_ptr::<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>) {
        unique_ptr::<DecodeSectionID, default_delete<DecodeSectionID>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>) {
        unique_ptr::<DecodeSectionLength, default_delete<DecodeSectionLength>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>>) {
        unique_ptr::<DecodeSectionPayload, default_delete<DecodeSectionPayload>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DecodingState, default_delete<DecodingState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DecodingState, default_delete<DecodingState>>) {
        unique_ptr::<DecodingState, default_delete<DecodingState>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>) {
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>,
    ) {
        unique_ptr::<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<WasmCode, default_delete<WasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmCode, default_delete<WasmCode>>) {
        unique_ptr::<WasmCode, default_delete<WasmCode>>::destroy_2::<()>(this)
    }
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

impl rt::Destroy for unique_ptr<IsolateInfo, default_delete<IsolateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IsolateInfo, default_delete<IsolateInfo>>) {
        unique_ptr::<IsolateInfo, default_delete<IsolateInfo>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<LogCodesTask, default_delete<LogCodesTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogCodesTask, default_delete<LogCodesTask>>) {
        unique_ptr::<LogCodesTask, default_delete<LogCodesTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>) {
        unique_ptr::<NativeModuleInfo, default_delete<NativeModuleInfo>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<WasmExport, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<WasmExport, *mut __destruct_n>) {
        <unique_ptr_2<WasmExport, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>>) {
        <unique_ptr_2<WasmExport, __temporary_buffer_deleter<WasmExport>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>) {
        unique_ptr::<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>) {
        unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>>) {
        unique_ptr::<DefaultJobHandle, default_delete<DefaultJobHandle>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>>) {
        unique_ptr::<DefaultJobWorker, default_delete<DefaultJobWorker>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>) {
        unique_ptr::<DefaultPlatform, default_delete<DefaultPlatform>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>,
    ) {
        unique_ptr::<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<TracedValue, default_delete<TracedValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracedValue, default_delete<TracedValue>>) {
        unique_ptr::<TracedValue, default_delete<TracedValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Notification, default_delete<Notification>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Notification, default_delete<Notification>>) {
        unique_ptr::<Notification, default_delete<Notification>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PreSerialized, default_delete<PreSerialized>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PreSerialized, default_delete<PreSerialized>>) {
        unique_ptr::<PreSerialized, default_delete<PreSerialized>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProtocolError, default_delete<ProtocolError>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProtocolError, default_delete<ProtocolError>>) {
        unique_ptr::<ProtocolError, default_delete<ProtocolError>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Response, default_delete<Response>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Response, default_delete<Response>>) {
        unique_ptr::<Response, default_delete<Response>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DeferredMessage, default_delete<DeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeferredMessage, default_delete<DeferredMessage>>) {
        unique_ptr::<DeferredMessage, default_delete<DeferredMessage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>) {
        unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WeakPtr, default_delete<WeakPtr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakPtr, default_delete<WeakPtr>>) {
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>) {
        unique_ptr::<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>>) {
        unique_ptr::<OutgoingDeferredMessage, default_delete<OutgoingDeferredMessage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ParserHandler, default_delete<ParserHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParserHandler, default_delete<ParserHandler>>) {
        unique_ptr::<ParserHandler, default_delete<ParserHandler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Serializable, default_delete<Serializable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Serializable, default_delete<Serializable>>) {
        unique_ptr::<Serializable, default_delete<Serializable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrState) { UniquePtrState::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<BigIntMirror, default_delete<BigIntMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BigIntMirror, default_delete<BigIntMirror>>) {
        unique_ptr::<BigIntMirror, default_delete<BigIntMirror>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>) {
        unique_ptr::<EmptyStringBuffer, default_delete<EmptyStringBuffer>>::destroy::<(), (), ()>(this)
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

impl rt::Destroy for UniquePtrEvaluateCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackEvaluateCallbackWrapper) {
        UniquePtrEvaluateCallbackEvaluateCallbackWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRunScriptCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunScriptCallback) { UniquePtrRunScriptCallback::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for unique_ptr<FunctionMirror, default_delete<FunctionMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionMirror, default_delete<FunctionMirror>>) {
        unique_ptr::<FunctionMirror, default_delete<FunctionMirror>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>) {
        unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>>) {
        unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LocationMirror, default_delete<LocationMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LocationMirror, default_delete<LocationMirror>>) {
        unique_ptr::<LocationMirror, default_delete<LocationMirror>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NumberMirror, default_delete<NumberMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NumberMirror, default_delete<NumberMirror>>) {
        unique_ptr::<NumberMirror, default_delete<NumberMirror>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ObjectMirror, default_delete<ObjectMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectMirror, default_delete<ObjectMirror>>) {
        unique_ptr::<ObjectMirror, default_delete<ObjectMirror>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>) {
        unique_ptr::<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<StringBuffer16, default_delete<StringBuffer16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer16, default_delete<StringBuffer16>>) {
        unique_ptr::<StringBuffer16, default_delete<StringBuffer16>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<StringBuffer8, default_delete<StringBuffer8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer8, default_delete<StringBuffer8>>) {
        unique_ptr::<StringBuffer8, default_delete<StringBuffer8>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SymbolMirror, default_delete<SymbolMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SymbolMirror, default_delete<SymbolMirror>>) {
        unique_ptr::<SymbolMirror, default_delete<SymbolMirror>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AsyncStackTrace, default_delete<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncStackTrace, default_delete<AsyncStackTrace>>) {
        unique_ptr::<AsyncStackTrace, default_delete<AsyncStackTrace>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>) {
        unique_ptr::<DeepSerializationResult, default_delete<DeepSerializationResult>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>) {
        unique_ptr::<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<InspectedContext, default_delete<InspectedContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InspectedContext, default_delete<InspectedContext>>) {
        unique_ptr::<InspectedContext, default_delete<InspectedContext>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>) {
        unique_ptr::<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>>) {
        unique_ptr::<RemoteCallFrameId, default_delete<RemoteCallFrameId>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>) {
        unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::destroy_3(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>) {
        unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>) {
        unique_ptr::<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCachedScript) { UniquePtrCachedScript::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>) {
        unique_ptr::<V8DebuggerScript, default_delete<V8DebuggerScript>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>,
    ) {
        unique_ptr::<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>) {
        unique_ptr::<HeapSnapshotTask, default_delete<HeapSnapshotTask>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8Inspector, default_delete<V8Inspector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8Inspector, default_delete<V8Inspector>>) {
        unique_ptr::<V8Inspector, default_delete<V8Inspector>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CancelToken, default_delete<CancelToken>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CancelToken, default_delete<CancelToken>>) {
        unique_ptr::<CancelToken, default_delete<CancelToken>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>) {
        unique_ptr::<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>) {
        unique_ptr::<V8InspectorSession, default_delete<V8InspectorSession>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>) {
        unique_ptr::<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<V8Regex, default_delete<V8Regex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8Regex, default_delete<V8Regex>>) {
        unique_ptr::<V8Regex, default_delete<V8Regex>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTrace, default_delete<V8StackTrace>>) {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>) {
        unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValueMirror, default_delete<ValueMirror>>) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WrapOptions, default_delete<WrapOptions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WrapOptions, default_delete<WrapOptions>>) {
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BinaryValue, default_delete<BinaryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BinaryValue, default_delete<BinaryValue>>) {
        unique_ptr::<BinaryValue, default_delete<BinaryValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>) {
        unique_ptr::<ConsoleMessage, default_delete<ConsoleMessage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>) {
        unique_ptr::<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>::destroy::<(), (), ()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>) {
        unique_ptr::<SearchMatch, default_delete<SearchMatch>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>) {
        unique_ptr::<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CallFrame, default_delete<CallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFrame, default_delete<CallFrame>>) {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugSymbols, default_delete<DebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugSymbols, default_delete<DebugSymbols>>) {
        unique_ptr::<DebugSymbols, default_delete<DebugSymbols>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<Location, default_delete<Location>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Location, default_delete<Location>>) {
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LocationRange, default_delete<LocationRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LocationRange, default_delete<LocationRange>>) {
        unique_ptr::<LocationRange, default_delete<LocationRange>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>) {
        unique_ptr::<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>) {
        unique_ptr::<Debugger::Scope, default_delete<Debugger::Scope>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ScriptPosition, default_delete<ScriptPosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptPosition, default_delete<ScriptPosition>>) {
        unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>) {
        unique_ptr::<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>) {
        unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>) {
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FundamentalValue, default_delete<FundamentalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FundamentalValue, default_delete<FundamentalValue>>) {
        unique_ptr::<FundamentalValue, default_delete<FundamentalValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>) {
        unique_ptr::<CollectGarbageCallback, default_delete<CollectGarbageCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>) {
        unique_ptr::<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>>) {
        unique_ptr::<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>>::destroy::<(), (), ()>(
            this,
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>) {
        unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>) {
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>) {
        unique_ptr::<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>>,
    ) {
        unique_ptr::<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ListValue, default_delete<ListValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListValue, default_delete<ListValue>>) {
        unique_ptr::<ListValue, default_delete<ListValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Protocol::Object, default_delete<Protocol::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Protocol::Object, default_delete<Protocol::Object>>) {
        unique_ptr::<Protocol::Object, default_delete<Protocol::Object>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CoverageRange, default_delete<CoverageRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CoverageRange, default_delete<CoverageRange>>) {
        unique_ptr::<CoverageRange, default_delete<CoverageRange>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>) {
        unique_ptr::<FunctionCoverage, default_delete<FunctionCoverage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>) {
        unique_ptr::<PositionTickInfo, default_delete<PositionTickInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Profile, default_delete<Profile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Profile, default_delete<Profile>>) {
        unique_ptr::<Profile, default_delete<Profile>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProfileNode, default_delete<ProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfileNode, default_delete<ProfileNode>>) {
        unique_ptr::<ProfileNode, default_delete<ProfileNode>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>) {
        unique_ptr::<ScriptCoverage, default_delete<ScriptCoverage>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>>) {
        unique_ptr::<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) {
        unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>) {
        unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>) {
        unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) {
        unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>) {
        unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<CallArgument, default_delete<CallArgument>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallArgument, default_delete<CallArgument>>) {
        unique_ptr::<CallArgument, default_delete<CallArgument>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>) {
        unique_ptr::<Runtime::CallFrame, default_delete<Runtime::CallFrame>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>) {
        unique_ptr::<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<CustomPreview, default_delete<CustomPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CustomPreview, default_delete<CustomPreview>>) {
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>) {
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>>,
    ) {
        unique_ptr::<Runtime::DomainDispatcherImpl, default_delete<Runtime::DomainDispatcherImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<EntryPreview, default_delete<EntryPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EntryPreview, default_delete<EntryPreview>>) {
        unique_ptr::<EntryPreview, default_delete<EntryPreview>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>) {
        unique_ptr::<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) {
        unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>) {
        unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>) {
        unique_ptr::<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ObjectPreview, default_delete<ObjectPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>) {
        unique_ptr::<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>) {
        unique_ptr::<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<PropertyPreview, default_delete<PropertyPreview>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>) {
        unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RemoteObject, default_delete<RemoteObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>) {
        unique_ptr::<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SerializationOptions, default_delete<SerializationOptions>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SerializationOptions, default_delete<SerializationOptions>>) {
        unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StackTrace, default_delete<StackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTrace, default_delete<StackTrace>>) {
        unique_ptr::<StackTrace, default_delete<StackTrace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StackTraceId, default_delete<StackTraceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>) {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for unique_ptr<Domain, default_delete<Domain>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Domain, default_delete<Domain>>) {
        unique_ptr::<Domain, default_delete<Domain>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Schema::Domain, default_delete<Schema::Domain>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Schema::Domain, default_delete<Schema::Domain>>) {
        unique_ptr::<Schema::Domain, default_delete<Schema::Domain>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>>,
    ) {
        unique_ptr::<Schema::DomainDispatcherImpl, default_delete<Schema::DomainDispatcherImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<StringValue, default_delete<StringValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringValue, default_delete<StringValue>>) {
        unique_ptr::<StringValue, default_delete<StringValue>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Protocol::Value, default_delete<Protocol::Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>) {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::destroy::<(), (), ()>(this)
    }
}

impl UniquePtrArray_2<[i8; 0], *mut i8> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr: std::ptr::null_mut::<i8>(), _of: std::marker::PhantomData }
    }
}

impl UniquePtrArray<PlatformDeleter, usize> {
    #[inline]
    pub unsafe fn with_mutrtcvoid(p1: *mut rt::c_void, __deleter: PlatformDeleter) -> Self {
        Self { __ptr: std::ptr::null_mut::<usize>(), __deleter }
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }

    #[inline]
    pub unsafe fn reset_with_ptr(this: *mut Self, __ptr: *mut usize) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __ptr;
        if !tmp.is_null() {
            (*this).__deleter.call(tmp);
        }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        let tmp = (*this).__ptr;
        (*this).__ptr = std::ptr::null_mut::<usize>();
        if !tmp.is_null() {
            (*this).__deleter.call(tmp);
        }
    }
}

impl UniquePtrArray_2<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState> {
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

impl UniquePtrArray_2<[u8; 0], *const u8> {
    #[inline]
    pub unsafe fn from_u8(__u: *mut UniquePtrArray_2<[u8; 0], *mut u8>) -> Self {
        let this = Self { __ptr: UniquePtrArray_2::<[u8; 0], *mut u8>::release(__u), _of: std::marker::PhantomData };
        _ = DefaultDeleteArray::<[u8; 0]>::new(*UniquePtrArray_2::<[u8; 0], *mut u8>::get_deleter(__u));
        this
    }
}

impl rt::Destroy for UniquePtrArray_2<[*mut i8; 0], *mut *mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*mut i8; 0], *mut *mut i8>) {
        UniquePtrArray_2::<[*mut i8; 0], *mut *mut i8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[u16; 0], *mut u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[u16; 0], *mut u16>) {
        UniquePtrArray_2::<[u16; 0], *mut u16>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[*const i8; 0], *mut *const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*const i8; 0], *mut *const i8>) {
        UniquePtrArray_2::<[*const i8; 0], *mut *const i8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[i8; 0], *const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[i8; 0], *const i8>) {
        UniquePtrArray_2::<[i8; 0], *const i8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[*const u8; 0], *mut *const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*const u8; 0], *mut *const u8>) {
        UniquePtrArray_2::<[*const u8; 0], *mut *const u8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[u8; 0], *const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[u8; 0], *const u8>) {
        UniquePtrArray_2::<[u8; 0], *const u8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[i32; 0], *mut i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[i32; 0], *mut i32>) {
        UniquePtrArray_2::<[i32; 0], *mut i32>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[AtomicBool; 0], *mut AtomicBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[AtomicBool; 0], *mut AtomicBool>) {
        UniquePtrArray_2::<[AtomicBool; 0], *mut AtomicBool>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayU32) { UniquePtrArrayU32::destroy(this) }
}

impl rt::Destroy for UniquePtrArray_2<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>) {
        UniquePtrArray_2::<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayWasmFunctionCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayWasmFunctionCoverageData) {
        UniquePtrArrayWasmFunctionCoverageData::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[u8; 0], *mut u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[u8; 0], *mut u8>) {
        UniquePtrArray_2::<[u8; 0], *mut u8>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[u32; 0], *mut u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[u32; 0], *mut u32>) {
        UniquePtrArray_2::<[u32; 0], *mut u32>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray<PlatformDeleter, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray<PlatformDeleter, usize>) {
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[*mut Label; 0], *mut *mut Label> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*mut Label; 0], *mut *mut Label>) {
        UniquePtrArray_2::<[*mut Label; 0], *mut *mut Label>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState>) {
        UniquePtrArray_2::<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState>::destroy_optimizing_compile_task_state(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[WasmCodePointer; 0], *mut WasmCodePointer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[WasmCodePointer; 0], *mut WasmCodePointer>) {
        UniquePtrArray_2::<[WasmCodePointer; 0], *mut WasmCodePointer>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[CallSiteFeedback; 0], *mut CallSiteFeedback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[CallSiteFeedback; 0], *mut CallSiteFeedback>) {
        UniquePtrArray_2::<[CallSiteFeedback; 0], *mut CallSiteFeedback>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[EntryValue; 0], *mut EntryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[EntryValue; 0], *mut EntryValue>) {
        UniquePtrArray_2::<[EntryValue; 0], *mut EntryValue>::destroy(this)
    }
}

impl rt::Destroy
    for UniquePtrArray_2<[ValidateFunctionsStreamingJobDataUnit; 0], *mut ValidateFunctionsStreamingJobDataUnit>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrArray_2<
            [ValidateFunctionsStreamingJobDataUnit; 0],
            *mut ValidateFunctionsStreamingJobDataUnit,
        >,
    ) {
        UniquePtrArray_2::<[ValidateFunctionsStreamingJobDataUnit; 0], *mut ValidateFunctionsStreamingJobDataUnit>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[ValueType; 0], *mut ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[ValueType; 0], *mut ValueType>) {
        UniquePtrArray_2::<[ValueType; 0], *mut ValueType>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[*mut WasmCode; 0], *mut *mut WasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*mut WasmCode; 0], *mut *mut WasmCode>) {
        UniquePtrArray_2::<[*mut WasmCode; 0], *mut *mut WasmCode>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[WasmCodeRange; 0], *mut WasmCodeRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[WasmCodeRange; 0], *mut WasmCodeRange>) {
        UniquePtrArray_2::<[WasmCodeRange; 0], *mut WasmCodeRange>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[WasmDeoptEntry; 0], *mut WasmDeoptEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[WasmDeoptEntry; 0], *mut WasmDeoptEntry>) {
        UniquePtrArray_2::<[WasmDeoptEntry; 0], *mut WasmDeoptEntry>::destroy(this)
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
pub unsafe fn eq_i8(__x: UniquePtrArray_2<[i8; 0], *mut i8>, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_gc_invoker_impl(
    collector: *mut GarbageCollector,
    platform: *mut platform::Platform,
    stack_support: StackSupport,
) -> unique_ptr<GCInvokerImpl, default_delete<GCInvokerImpl>> {
    let p = rt::operator_new(size_of::<GCInvokerImpl>()) as *mut GCInvokerImpl;
    GCInvokerImpl::construct(p, collector, platform, stack_support);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap(
    __args: *mut shared_ptr<platform::Platform>,
    __args_2: *mut HeapOptions,
) -> unique_ptr<
    crate::src::heap::cppgc_internal::heap::Heap,
    default_delete<crate::src::heap::cppgc_internal::heap::Heap>,
> {
    rt::temp!(t, HeapOptions);
    let p = rt::operator_new(size_of::<crate::src::heap::cppgc_internal::heap::Heap>())
        as *mut crate::src::heap::cppgc_internal::heap::Heap;
    crate::src::heap::cppgc_internal::heap::Heap::construct(p, <shared_ptr<platform::Platform>>::new_move(__args), {
        *t.p() = HeapOptions::new_move(__args_2);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap_growing_impl(
    collector: *mut GarbageCollector,
    stats_collector: *mut StatsCollector,
    constraints: HeapResourceConstraints,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
) -> unique_ptr<HeapGrowingImpl, default_delete<HeapGrowingImpl>> {
    let p = rt::operator_new(size_of::<HeapGrowingImpl>()) as *mut HeapGrowingImpl;
    HeapGrowingImpl::construct(p, collector, stats_collector, constraints, marking_support, sweeping_support);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_large_page_space(
    heap: *mut RawHeap,
    index: usize,
) -> unique_ptr<LargePageSpace, default_delete<LargePageSpace>> {
    let p = rt::operator_new(size_of::<LargePageSpace>()) as *mut LargePageSpace;
    LargePageSpace::construct(p, heap, index);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_task(
    marker: *mut MarkerBase,
    stack_state: EmbedderStackState,
) -> unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    let p = rt::operator_new(size_of::<IncrementalMarkingTask>()) as *mut IncrementalMarkingTask;
    IncrementalMarkingTask::construct(p, marker, stack_state);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_normal_page_space(
    heap: *mut RawHeap,
    index: usize,
    is_compactable: bool,
) -> unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>> {
    let p = rt::operator_new(size_of::<NormalPageSpace>()) as *mut NormalPageSpace;
    NormalPageSpace::construct(p, heap, index, is_compactable);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_page_backend(
    normal_page_allocator: *mut PageAllocator,
    large_page_allocator: *mut PageAllocator,
) -> unique_ptr<PageBackend, default_delete<PageBackend>> {
    let p = rt::operator_new(size_of::<PageBackend>()) as *mut PageBackend;
    PageBackend::construct(p, normal_page_allocator, large_page_allocator);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_module_compilation_impl(
    __args: WasmEnabledFeatures,
    __args_2: *mut CompileTimeImports,
) -> unique_ptr<WasmModuleCompilationImpl, default_delete<WasmModuleCompilationImpl>> {
    rt::temp!(t, CompileTimeImports);
    let p = rt::operator_new(size_of::<WasmModuleCompilationImpl>()) as *mut WasmModuleCompilationImpl;
    WasmModuleCompilationImpl::construct(p, __args, {
        CompileTimeImports::construct_move(t.p(), __args_2);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_streaming_impl_i8(
    __args: *mut isolate::Isolate,
    __args_2: *const [i8; 25],
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    rt::temp!(t, CompileTimeImports);
    unique_ptr::with_p(rt::new_at(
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
    __args: *mut isolate::Isolate,
    __args_2: *const i8,
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>> {
    rt::temp!(t, CompileTimeImports);
    unique_ptr::with_p(rt::new_at(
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
) -> unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_emulated_virtual_address_subspace(
    parent_space: *mut VirtualAddressSpace,
    base: usize,
    mapped_size: usize,
    total_size: usize,
) -> unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>()) as *mut EmulatedVirtualAddressSubspace;
    EmulatedVirtualAddressSubspace::construct(p, parent_space, base, mapped_size, total_size);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_region_allocator(
    address: usize,
    size: usize,
    page_size: usize,
) -> unique_ptr<RegionAllocator, default_delete<RegionAllocator>> {
    let p = rt::operator_new(size_of::<RegionAllocator>()) as *mut RegionAllocator;
    RegionAllocator::construct(p, address, size, page_size);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_virtual_address_space_page_allocator(
    vas: *mut VirtualAddressSpace,
) -> unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    let p = rt::operator_new(size_of::<VirtualAddressSpacePageAllocator>()) as *mut VirtualAddressSpacePageAllocator;
    VirtualAddressSpacePageAllocator::construct(p, vas);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_gc(
    __args: *mut Isolate,
    __args_2: Local<PromiseResolver>,
    __args_3: *mut GCOptions,
) -> unique_ptr<AsyncGC, default_delete<AsyncGC>> {
    rt::temp!(t, GCOptions);
    let p = rt::operator_new(size_of::<AsyncGC>()) as *mut AsyncGC;
    AsyncGC::construct(p, __args, __args_2, {
        *t.p() = GCOptions::new_copy(__args_3);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_collect_custom_space_statistics_at_last_gc_task(
    __args: *mut HeapBase,
    __args_2: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
    __args_3: *mut unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
) -> unique_ptr<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>> {
    unique_ptr::<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>::with_p(rt::new_at(rt::operator_new(size_of::<CollectCustomSpaceStatisticsAtLastGCTask>()) as *mut CollectCustomSpaceStatisticsAtLastGCTask, CollectCustomSpaceStatisticsAtLastGCTask::new(__args, &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::new_move(__args_2)).0, unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::new_move(__args_3))))
}

#[inline]
pub unsafe fn make_unique_external_assembler_buffer_impl(
    __args: *mut u8,
    __args_2: i32,
) -> unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>> {
    unique_ptr::<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>::with_p(rt::new_at(
        ExternalAssemblerBufferImpl::operator_new(size_of::<ExternalAssemblerBufferImpl>())
            as *mut ExternalAssemblerBufferImpl,
        ExternalAssemblerBufferImpl::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_icu4_c_plural_rules_backend(
    __args: *mut unique_ptr<PluralRules, default_delete<PluralRules>>,
    __args_2: *mut LocalizedNumberFormatter,
) -> unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>> {
    rt::temp!(t, LocalizedNumberFormatter);
    let p = rt::operator_new(size_of::<ICU4CPluralRulesBackend>()) as *mut ICU4CPluralRulesBackend;
    ICU4CPluralRulesBackend::construct(p, unique_ptr::<PluralRules, default_delete<PluralRules>>::new_move(__args), {
        construct_move_localized_number_formatter(t.p(), __args_2);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_instantiate_bytes_result_resolver(
    isolate: *mut Isolate,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
    module: Local<Value>,
) -> unique_ptr<InstantiateBytesResultResolver, default_delete<InstantiateBytesResultResolver>> {
    let p = rt::operator_new(size_of::<InstantiateBytesResultResolver>()) as *mut InstantiateBytesResultResolver;
    InstantiateBytesResultResolver::construct(p, isolate, context, promise_resolver, module);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_parallel_clearing_job(
    collector: *mut MarkCompactCollector,
) -> unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    let p = rt::operator_new(size_of::<ParallelClearingJob>()) as *mut ParallelClearingJob;
    ParallelClearingJob::construct(p, collector);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_parallel_item(
    __args: *const i8,
    __args_2: *mut function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    __args_3: *mut ParallelItemList,
) -> unique_ptr<ParallelItem, default_delete<ParallelItem>> {
    rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
    rt::temp!(t_2, ParallelItemList);
    let p = rt::operator_new(size_of::<ParallelItem>()) as *mut ParallelItem;
    ParallelItem::construct(
        p,
        __args,
        {
            *t.p() = function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::new_move(__args_2);
            t.live()
        },
        {
            ParallelItemList::construct_move::<{ INLINE_SIZE_4 }, 32>(t_2.p(), __args_3);
            t_2.live()
        },
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_on_mutator_thread_for_global_handles_observer(
    cpp_heap: *mut cpp_heap::CppHeap,
    isolate: *mut isolate::Isolate,
) -> unique_ptr<
    SweepingOnMutatorThreadForGlobalHandlesObserver,
    default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
> {
    let p = rt::operator_new(size_of::<SweepingOnMutatorThreadForGlobalHandlesObserver>())
        as *mut SweepingOnMutatorThreadForGlobalHandlesObserver;
    SweepingOnMutatorThreadForGlobalHandlesObserver::construct(p, cpp_heap, isolate);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_aligned_cached_data(
    data: *const u8,
    length: i32,
) -> unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>> {
    let p = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
    AlignedCachedData::construct(p, data, length);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_state(
    heap: *mut Heap,
    young: ArrayBufferList,
    old: ArrayBufferList,
    type_: ArrayBufferSweeperSweepingType,
    treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    trace_id: usize,
) -> unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>> {
    let p = rt::operator_new(size_of::<ArrayBufferSweeperSweepingState>()) as *mut ArrayBufferSweeperSweepingState;
    ArrayBufferSweeperSweepingState::construct(p, heap, young, old, type_, treat_all_young_as_promoted, trace_id);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_waiter_timeout_task(
    cancelable_task_manager: *mut CancelableTaskManager,
    node: *mut FutexWaitListNode,
) -> unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>> {
    let p = rt::operator_new(size_of::<AsyncWaiterTimeoutTask>()) as *mut AsyncWaiterTimeoutTask;
    AsyncWaiterTimeoutTask::construct(p, cancelable_task_manager, node);
    unique_ptr::with_p(p)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: *mut ScriptStreamingData,
    isolate: *mut isolate::Isolate,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: *mut CompilationDetails,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_task_2(
    __args: *mut isolate::Isolate,
    __args_2: Handle<SharedFunctionInfo>,
    __args_3: *mut unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    __args_4: *mut *mut WorkerThreadRuntimeCallStats,
    __args_5: *mut *mut TimedHistogram,
    __args_6: *mut i32,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::construct(
        p,
        __args,
        __args_2,
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::new_move(__args_3),
        *__args_4,
        *__args_5,
        *__args_6,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_basic_block_profiler_data(
    n_blocks: usize,
) -> unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>> {
    let p = rt::operator_new(size_of::<BasicBlockProfilerData>()) as *mut BasicBlockProfilerData;
    BasicBlockProfilerData::construct(p, n_blocks);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_concurrent_unified_heap_marking_visitor(
    p1: *mut HeapBase,
    p2: *mut Heap,
    p3: *mut ConcurrentMarkingState,
    p4: CollectionType,
) -> unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>> {
    let p =
        rt::operator_new(size_of::<ConcurrentUnifiedHeapMarkingVisitor>()) as *mut ConcurrentUnifiedHeapMarkingVisitor;
    ConcurrentUnifiedHeapMarkingVisitor::construct(p, p1, p2, p3, p4);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_cpp_heap(
    platform: *mut Platform,
    custom_spaces: *const VectorCustomSpaceBase,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
    stack_start_marker: optional<StackStartMarker>,
    allocation_sampler: *mut AllocationSampler,
) -> unique_ptr<cpp_heap::CppHeap, default_delete<cpp_heap::CppHeap>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_metric_recorder_adapter(
    cpp_heap: *mut cpp_heap::CppHeap,
) -> unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>> {
    let p = rt::operator_new(size_of::<MetricRecorderAdapter>()) as *mut MetricRecorderAdapter;
    MetricRecorderAdapter::construct(p, cpp_heap);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_scope_iterator(
    isolate: *mut isolate::Isolate,
    frame_inspector: *mut FrameInspector,
) -> unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>> {
    let p = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
    DebugScopeIterator::construct(p, isolate, frame_inspector);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_embedder_stack_state_scope(
    heap: *mut Heap,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>> {
    let p = rt::operator_new(size_of::<EmbedderStackStateScope>()) as *mut EmbedderStackStateScope;
    EmbedderStackStateScope::construct(p, heap, origin, stack_state);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_free_list(
    small_blocks_mode: SmallBlocksMode,
) -> unique_ptr<FreeList, default_delete<FreeList>> {
    let p = rt::operator_new(size_of::<FreeList>()) as *mut FreeList;
    FreeList::construct(p, small_blocks_mode);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_state(
    __args: *mut isolate::Isolate,
    __args_2: *mut shared_ptr<TaskRunner>,
    __args_3: *mut weak_ptr<BackingStore>,
    __args_4: *mut Global<Promise>,
    __args_5: *mut Global<Context>,
) -> unique_ptr<AsyncState, default_delete<AsyncState>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_global_safepoint(
    group: *mut IsolateGroup,
) -> unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>> {
    let p = rt::operator_new(size_of::<GlobalSafepoint>()) as *mut GlobalSafepoint;
    GlobalSafepoint::construct(p, group);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heartbeat_task(
    isolate: *mut isolate::Isolate,
    mb: *mut MemoryBalancer,
) -> unique_ptr<HeartbeatTask, default_delete<HeartbeatTask>> {
    let p = rt::operator_new(size_of::<HeartbeatTask>()) as *mut HeartbeatTask;
    HeartbeatTask::construct(p, isolate, mb);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_job_task(
    isolate: *mut isolate::Isolate,
    job: *mut IncrementalMarkingJob,
    stack_state: EmbedderStackState,
) -> unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>> {
    let p = rt::operator_new(size_of::<IncrementalMarkingJobTask>()) as *mut IncrementalMarkingJobTask;
    IncrementalMarkingJobTask::construct(p, isolate, job, stack_state);
    unique_ptr::with_p(p)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: *mut isolate::Isolate,
    code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
) -> unique_ptr<JitLogger, default_delete<JitLogger>> {
    let p = rt::operator_new(size_of::<JitLogger>()) as *mut JitLogger;
    JitLogger::construct(p, isolate, code_event_handler);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_lazy_compile_dispatcher(
    isolate: *mut isolate::Isolate,
    platform: *mut Platform,
    max_stack_size: usize,
) -> unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>> {
    let p = rt::operator_new(size_of::<LazyCompileDispatcher>()) as *mut LazyCompileDispatcher;
    LazyCompileDispatcher::construct(p, isolate, platform, max_stack_size);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_low_level_logger(
    isolate: *mut isolate::Isolate,
    name: *const i8,
) -> unique_ptr<LowLevelLogger, default_delete<LowLevelLogger>> {
    let p = rt::operator_new(size_of::<LowLevelLogger>()) as *mut LowLevelLogger;
    LowLevelLogger::construct(p, isolate, name);
    unique_ptr::with_p(p)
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
) -> unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_measure_memory_delegate(
    isolate: *mut Isolate,
    context: Local<Context>,
    promise: Local<PromiseResolver>,
    mode: MeasureMemoryMode,
) -> unique_ptr<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>> {
    let p = rt::operator_new(size_of::<memory_measurement::MeasureMemoryDelegate>())
        as *mut memory_measurement::MeasureMemoryDelegate;
    memory_measurement::MeasureMemoryDelegate::construct(p, isolate, context, promise, mode);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_release_pooled_chunks_task(
    config: MemoryPoolConfig,
    isolate: *mut isolate::Isolate,
    pool: *mut MemoryPool,
    release_epoch: usize,
) -> unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>> {
    let p = rt::operator_new(size_of::<ReleasePooledChunksTask>()) as *mut ReleasePooledChunksTask;
    ReleasePooledChunksTask::construct(p, config, isolate, pool, release_epoch);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_heap_growing(
    stats_collector: *mut StatsCollector,
) -> unique_ptr<MinorGCHeapGrowing, default_delete<MinorGCHeapGrowing>> {
    let p = rt::operator_new(size_of::<MinorGCHeapGrowing>()) as *mut MinorGCHeapGrowing;
    MinorGCHeapGrowing::construct(p, stats_collector);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_job_task(
    isolate: *mut isolate::Isolate,
    job: *mut MinorGCJob,
) -> unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>> {
    let p = rt::operator_new(size_of::<MinorGCJobTask>()) as *mut MinorGCJobTask;
    MinorGCJobTask::construct(p, isolate, job);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_new_large_object_space(
    heap: *mut Heap,
    capacity: usize,
) -> unique_ptr<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>> {
    let p = Malloced::operator_new(size_of::<NewLargeObjectSpace>()) as *mut NewLargeObjectSpace;
    NewLargeObjectSpace::construct(p, heap, capacity);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_on_heap_consumed_preparse_data(
    isolate: *mut LocalIsolate,
    data: Handle<PreparseData>,
) -> unique_ptr<OnHeapConsumedPreparseData, default_delete<OnHeapConsumedPreparseData>> {
    let p = rt::operator_new(size_of::<OnHeapConsumedPreparseData>()) as *mut OnHeapConsumedPreparseData;
    OnHeapConsumedPreparseData::construct(p, isolate, data);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_page_evacuation_job(
    __args: *mut isolate::Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut VectorEvacuator,
    __args_4: *mut VectorParallelWorkItem,
) -> unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    rt::temp!(t, VectorParallelWorkItem);
    let p = rt::operator_new(size_of::<PageEvacuationJob>()) as *mut PageEvacuationJob;
    PageEvacuationJob::construct(p, __args, __args_2, __args_3, {
        *t.p() = VectorParallelWorkItem::new_move(__args_4);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_paged_new_space(
    heap: *mut Heap,
    initial_capacity: usize,
    min_capacity: usize,
    max_capacity: usize,
) -> unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>> {
    let p = Malloced::operator_new(size_of::<PagedNewSpace>()) as *mut PagedNewSpace;
    PagedNewSpace::construct(p, heap, initial_capacity, min_capacity, max_capacity);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_pointers_updating_job(
    __args: *mut isolate::Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut VectorUpdatingItem,
) -> unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    rt::temp!(t, VectorUpdatingItem);
    let p = rt::operator_new(size_of::<PointersUpdatingJob>()) as *mut PointersUpdatingJob;
    PointersUpdatingJob::construct(p, __args, __args_2, {
        *t.p() = VectorUpdatingItem::new_move(__args_3);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_safepoint_scope(
    initiator: *mut isolate::Isolate,
    kind: SafepointKind,
) -> unique_ptr<SafepointScope, default_delete<SafepointScope>> {
    let p = rt::operator_new(size_of::<SafepointScope>()) as *mut SafepointScope;
    SafepointScope::construct(p, initiator, kind);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_allocation_node(
    parent: *mut AllocationNode,
    name: *const i8,
    script_id: i32,
    start_position: i32,
    id: u32,
) -> unique_ptr<AllocationNode, default_delete<AllocationNode>> {
    let p = rt::operator_new(size_of::<AllocationNode>()) as *mut AllocationNode;
    AllocationNode::construct(p, parent, name, script_id, start_position, id);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sampling_thread(
    sampler: *mut Sampler,
    interval_microseconds: i32,
) -> unique_ptr<SamplingThread, default_delete<SamplingThread>> {
    let p = rt::operator_new(size_of::<SamplingThread>()) as *mut SamplingThread;
    SamplingThread::construct(p, sampler, interval_microseconds);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_scavenger(
    heap: *mut Heap,
    is_logging: bool,
    empty_chunks: *mut Worklist<*mut MutablePage, 64>,
    copied_list: *mut Worklist<ScavengedObjectListEntry, 256>,
    promoted_list: *mut Worklist<ScavengedObjectListEntry, 256>,
    ephemeron_table_list: *mut Worklist<Tagged<EphemeronHashTable>, 128>,
    js_weak_refs_list: *mut Worklist<Tagged<JSWeakRef>, 64>,
    weak_cells_list: *mut Worklist<Tagged<WeakCell>, 64>,
    should_handle_weak_objects_weakly: bool,
    promote_all_young_objects: bool,
) -> unique_ptr<Scavenger, default_delete<Scavenger>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_job_task(
    heap: *mut Heap,
    pinned_objects: *const PinnedObjects,
) -> unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    let p = rt::operator_new(size_of::<QuarantinedPageSweeperJobTask>()) as *mut QuarantinedPageSweeperJobTask;
    QuarantinedPageSweeperJobTask::construct(p, heap, pinned_objects);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_scavenger_job_task(
    __args: *mut Heap,
    __args_2: *mut VectorScavenger,
    __args_3: *mut VectorParallelWorkItem,
    __args_4: *mut Worklist<ScavengedObjectListEntry, 256>,
    __args_5: *mut Worklist<ScavengedObjectListEntry, 256>,
    __args_6: *mut atomic<usize, AtomicBaseTrue<usize>>,
) -> unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_semi_space_new_space(
    heap: *mut Heap,
    initial_semispace_capacity: usize,
    min_semispace_capacity_: usize,
    max_semispace_capacity: usize,
) -> unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>> {
    let p = Malloced::operator_new(size_of::<SemiSpaceNewSpace>()) as *mut SemiSpaceNewSpace;
    SemiSpaceNewSpace::construct(p, heap, initial_semispace_capacity, min_semispace_capacity_, max_semispace_capacity);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_shared_read_only_space(
    heap: *mut Heap,
    artifacts: *mut ReadOnlyArtifacts,
) -> unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>> {
    let p = Malloced::operator_new(size_of::<SharedReadOnlySpace>()) as *mut SharedReadOnlySpace;
    SharedReadOnlySpace::construct_with_artifacts(p, heap, artifacts);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sticky_space(p1: *mut Heap) -> unique_ptr<StickySpace, default_delete<StickySpace>> {
    let p = Malloced::operator_new(size_of::<StickySpace>()) as *mut StickySpace;
    StickySpace::construct(p, p1);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_block_vector(capacity: usize) -> unique_ptr<BlockVector, default_delete<BlockVector>> {
    let p = rt::operator_new(size_of::<BlockVector>()) as *mut BlockVector;
    BlockVector::construct(p, capacity);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_symbolizer(
    instruction_stream_map: *mut InstructionStreamMap,
) -> unique_ptr<Symbolizer, default_delete<Symbolizer>> {
    let p = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(p, instruction_stream_map);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_task_on_context_dispose(
    isolate: *mut isolate::Isolate,
    stack_state: EmbedderStackState,
    id: usize,
    gc_count: GCEpoch,
) -> unique_ptr<TaskOnContextDispose, default_delete<TaskOnContextDispose>> {
    let p = rt::operator_new(size_of::<TaskOnContextDispose>()) as *mut TaskOnContextDispose;
    TaskOnContextDispose::construct(p, isolate, stack_state, id, gc_count);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_ticker(
    isolate: *mut isolate::Isolate,
    interval_microseconds: i32,
) -> unique_ptr<Ticker, default_delete<Ticker>> {
    let p = rt::operator_new(size_of::<Ticker>()) as *mut Ticker;
    Ticker::construct(p, isolate, interval_microseconds);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_unified_heap_marker(
    __args: *mut Heap,
    __args_2: *mut HeapBase,
    __args_3: shared_ptr<IncrementalMarkingSchedule>,
    __args_4: *mut *mut platform::Platform,
    __args_5: *const MarkingConfig,
) -> unique_ptr<UnifiedHeapMarker, default_delete<UnifiedHeapMarker>> {
    let p = rt::operator_new(size_of::<UnifiedHeapMarker>()) as *mut UnifiedHeapMarker;
    UnifiedHeapMarker::construct(
        p,
        __args,
        __args_2,
        <shared_ptr<IncrementalMarkingSchedule>>::new_copy(__args_3),
        *__args_4,
        *__args_5,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_weak_objects_local(
    weak_objects: *mut WeakObjects,
) -> unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>> {
    let p = rt::operator_new(size_of::<WeakObjectsLocal>()) as *mut WeakObjectsLocal;
    WeakObjectsLocal::construct(p, weak_objects);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_zone_consumed_preparse_data(
    zone: *mut Zone,
    data: *mut ZonePreparseData,
) -> unique_ptr<ZoneConsumedPreparseData, default_delete<ZoneConsumedPreparseData>> {
    let p = rt::operator_new(size_of::<ZoneConsumedPreparseData>()) as *mut ZoneConsumedPreparseData;
    ZoneConsumedPreparseData::construct(p, zone, data);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_offset_iterator(
    mapping_table: Handle<TrustedByteArray>,
    bytecodes: Handle<BytecodeArray>,
) -> unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>> {
    let p = rt::operator_new(size_of::<BytecodeOffsetIterator>()) as *mut BytecodeOffsetIterator;
    BytecodeOffsetIterator::construct(p, mapping_table, bytecodes);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_code_assembler_turboshaft_compilation_job(
    __args: *mut isolate::Isolate,
    __args_2: Builtin,
    __args_3: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut function_5<*const __policy_storage, Builtin, *mut Handle<Code>>,
    __args_5: *mut AssemblerOptions,
    __args_6: *mut function_3<*mut Zone, *mut CallDescriptor>,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *mut rt::c_void,
    __args_10: *mut i32,
) -> unique_ptr<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>> {
    rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_2, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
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
            *t_2.p() = function_5::<*const __policy_storage, Builtin, *mut Handle<Code>>::new_copy(__args_4);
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_code_generator(
    codegen_zone: *mut Zone,
    frame: *mut Frame,
    linkage: *mut Linkage,
    instructions: *mut InstructionSequence,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut isolate::Isolate,
    osr_helper: optional<OsrHelper>,
    start_source_position: i32,
    jump_opt: *mut JumpOptimizationInfo,
    options: *const AssemblerOptions,
    builtin: Builtin,
    max_unoptimized_frame_height: usize,
    max_pushed_argument_count: usize,
    debug_name: *const i8,
) -> unique_ptr<CodeGenerator, default_delete<CodeGenerator>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_pipeline_compilation_job(
    isolate: *mut isolate::Isolate,
    shared_info: Handle<SharedFunctionInfo>,
    function: Handle<JSFunction>,
    osr_offset: BytecodeOffset,
    code_kind: CodeKind,
) -> unique_ptr<PipelineCompilationJob, default_delete<PipelineCompilationJob>> {
    let p = rt::operator_new(size_of::<PipelineCompilationJob>()) as *mut PipelineCompilationJob;
    PipelineCompilationJob::construct(p, isolate, shared_info, function, osr_offset, code_kind);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_turbofan_pipeline_statistics(
    __args: *mut OptimizedCompilationInfo,
    __args_2: *mut shared_ptr<CompilationStatistics>,
    __args_3: *mut *mut ZoneStats,
) -> unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>> {
    let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
    TurbofanPipelineStatistics::construct(
        p,
        __args,
        <shared_ptr<CompilationStatistics>>::new_move(__args_2),
        *__args_3,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_turboshaft_assembler_builtin_compilation_job(
    __args: *mut isolate::Isolate,
    __args_2: Builtin,
    __args_3: *mut function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>,
    __args_4: *mut function_5<*const __policy_storage, Builtin, *mut Handle<Code>>,
    __args_5: *const AssemblerOptions,
    __args_6: *mut NewBytecodeHandlerCompilationJobTSAClosure,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut BytecodeHandlerData,
    __args_10: *mut *const ProfileDataFromFile,
    __args_11: *mut i32,
) -> unique_ptr<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>> {
    rt::temp!(t, function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>);
    rt::temp!(t_3, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
    rt::temp!(t_2, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<TurboshaftAssemblerBuiltinCompilationJob>())
        as *mut TurboshaftAssemblerBuiltinCompilationJob;
    TurboshaftAssemblerBuiltinCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function_9::<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>::new_copy(__args_3);
            t.live()
        },
        {
            *t_3.p() = function_5::<*const __policy_storage, Builtin, *mut Handle<Code>>::new_copy(__args_4);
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_turboshaft_wrapper_compilation_job(
    __args: *mut isolate::Isolate,
    __args_2: *const CanonicalSig,
    __args_3: WrapperCompilationInfo,
    __args_4: *mut UniquePtrArray_2<[i8; 0], *mut i8>,
    __args_5: *const AssemblerOptions,
) -> unique_ptr<WasmTurboshaftWrapperCompilationJob, default_delete<WasmTurboshaftWrapperCompilationJob>> {
    let p =
        rt::operator_new(size_of::<WasmTurboshaftWrapperCompilationJob>()) as *mut WasmTurboshaftWrapperCompilationJob;
    WasmTurboshaftWrapperCompilationJob::construct(
        p,
        __args,
        __args_2,
        __args_3,
        UniquePtrArray_2::<[i8; 0], *mut i8>::new_move(__args_4),
        __args_5,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_interpreter_compilation_job(
    parse_info: *mut ParseInfo,
    literal: *mut FunctionLiteral,
    script: Handle<Script>,
    allocator: *mut AccountingAllocator,
    eager_inner_literals: *mut vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
    local_isolate: *mut LocalIsolate,
) -> unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>> {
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
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_prototype_assignments(
    __args: *mut variables::Variable,
    __args_2: HoleCheckMode,
    __args_3: *mut ZoneVector<pair<*const AstRawString, *mut Expression>>,
) -> unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>> {
    let p = rt::operator_new(size_of::<PrototypeAssignments>()) as *mut PrototypeAssignments;
    (*p).var = __args;
    (*p).hole_check_mode = __args_2;
    ZoneVector::<pair<*const AstRawString, *mut Expression>>::construct_move(&raw mut (*p).properties, __args_3);
    (*p).duplicates = FlatHashSetAstRawString::new();
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_maglev_code_generator(
    isolate: *mut LocalIsolate,
    compilation_info: *mut MaglevCompilationInfo,
    graph: *mut maglev_graph::Graph,
) -> unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>> {
    let p = rt::operator_new(size_of::<MaglevCodeGenerator>()) as *mut MaglevCodeGenerator;
    MaglevCodeGenerator::construct(p, isolate, compilation_info, graph);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_sequence_node(
    bytecode: optional<Bytecode>,
) -> unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>> {
    let p = rt::operator_new(size_of::<BytecodeSequenceNode>()) as *mut BytecodeSequenceNode;
    BytecodeSequenceNode::construct(p, bytecode);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_job(
    __args: weak_ptr<NativeModule>,
    __args_2: *mut CompilationPhase,
    __args_3: *mut *mut IsolateGroup,
) -> unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    unique_ptr::<BackgroundCompileJob, default_delete<BackgroundCompileJob>>::with_p(rt::new_at(
        rt::operator_new(size_of::<BackgroundCompileJob>()) as *mut BackgroundCompileJob,
        BackgroundCompileJob::new(weak_ptr::<NativeModule>::new_copy(__args), *__args_2, *__args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_call_more_functions_can_be_serialized_callback(
    __args: shared_ptr<NativeModule>,
    __args_2: *mut function<*const __policy_storage, *const shared_ptr<NativeModule>>,
) -> unique_ptr<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>> {
    rt::temp!(t, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
    let p = rt::operator_new(size_of::<CallMoreFunctionsCanBeSerializedCallback>())
        as *mut CallMoreFunctionsCanBeSerializedCallback;
    CallMoreFunctionsCanBeSerializedCallback::construct(p, weak_ptr::<NativeModule>::from_shared_ptr(__args), {
        *t.p() = function::<*const __policy_storage, *const shared_ptr<NativeModule>>::new_move(__args_2);
        t.live()
    });
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_queue_impl(next_steal_task_id: i32) -> unique_ptr<QueueImpl, default_delete<QueueImpl>> {
    let p = rt::operator_new(size_of::<QueueImpl>()) as *mut QueueImpl;
    QueueImpl::construct(p, next_steal_task_id);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_validate_functions_task(
    wire_bytes: ConstVector<u8>,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    error_out: *mut WasmError,
    detected_features: *mut AtomicWasmDetectedFeatures,
) -> unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    let p = rt::operator_new(size_of::<ValidateFunctionsTask>()) as *mut ValidateFunctionsTask;
    ValidateFunctionsTask::construct(p, wire_bytes, module, enabled_features, error_out, detected_features);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_compile_task(
    job: *mut AsyncCompileJob,
    on_foreground: bool,
) -> unique_ptr<AsyncCompileJobCompileTask, default_delete<AsyncCompileJobCompileTask>> {
    let p = rt::operator_new(size_of::<AsyncCompileJobCompileTask>()) as *mut AsyncCompileJobCompileTask;
    AsyncCompileJobCompileTask::construct(p, job, on_foreground);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_streaming_processor(
    job: *mut AsyncCompileJob,
) -> unique_ptr<AsyncStreamingProcessor, default_delete<AsyncStreamingProcessor>> {
    let p = rt::operator_new(size_of::<AsyncStreamingProcessor>()) as *mut AsyncStreamingProcessor;
    AsyncStreamingProcessor::construct(p, job);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_info_impl(
    native_module: *mut NativeModule,
) -> unique_ptr<DebugInfoImpl, default_delete<DebugInfoImpl>> {
    let p = rt::operator_new(size_of::<DebugInfoImpl>()) as *mut DebugInfoImpl;
    DebugInfoImpl::construct(p, native_module);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_side_table(
    __args: i32,
    __args_2: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
) -> unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
    unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::with_p(rt::new_at(
        rt::operator_new(size_of::<DebugSideTable>()) as *mut DebugSideTable,
        DebugSideTable::new(
            __args,
            &mut rt::scoped(vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::new_move(__args_2)).0,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_deserialize_code_task(
    deserializer: *mut NativeModuleDeserializer,
    reloc_queue: *mut DeserializationQueue,
) -> unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    let p = rt::operator_new(size_of::<DeserializeCodeTask>()) as *mut DeserializeCodeTask;
    DeserializeCodeTask::construct(p, deserializer, reloc_queue);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_module_decoder_impl(
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    detected_features: *mut WasmDetectedFeatures,
    tracer: *mut ITracer,
) -> unique_ptr<ModuleDecoderImpl, default_delete<ModuleDecoderImpl>> {
    let p = rt::operator_new(size_of::<ModuleDecoderImpl>()) as *mut ModuleDecoderImpl;
    ModuleDecoderImpl::construct(p, enabled_features, wire_bytes, detected_features, tracer);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_names_provider(
    module: *const WasmModule,
    wire_bytes: ConstVector<u8>,
) -> unique_ptr<NamesProvider, default_delete<NamesProvider>> {
    let p = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
    NamesProvider::construct(p, module, wire_bytes);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_profile_information(
    __args: *mut vector<u32, allocator<u32>>,
    __args_2: *mut vector<u32, allocator<u32>>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::with_p(rt::new_at(
        rt::operator_new(size_of::<ProfileInformation>()) as *mut ProfileInformation,
        ProfileInformation::new(
            &mut rt::scoped(vector::<u32, allocator<u32>>::new_move(__args)).0,
            &mut rt::scoped(vector::<u32, allocator<u32>>::new_move(__args_2)).0,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_decode_function_length(
    section_buffer: *mut SectionBuffer,
    buffer_offset: usize,
    num_remaining_functions: usize,
) -> unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>> {
    let p = rt::operator_new(size_of::<DecodeFunctionLength>()) as *mut DecodeFunctionLength;
    DecodeFunctionLength::construct(p, section_buffer, buffer_offset, num_remaining_functions);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_info(
    isolate: *mut isolate::Isolate,
    log_code: bool,
) -> unique_ptr<IsolateInfo, default_delete<IsolateInfo>> {
    let p = rt::operator_new(size_of::<IsolateInfo>()) as *mut IsolateInfo;
    IsolateInfo::construct(p, isolate, log_code);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_native_module_info(
    __args: shared_ptr<NativeModule>,
) -> unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>> {
    unique_ptr::<NativeModuleInfo, default_delete<NativeModuleInfo>>::with_p(rt::new_at(
        rt::operator_new(size_of::<NativeModuleInfo>()) as *mut NativeModuleInfo,
        NativeModuleInfo::new(weak_ptr::<NativeModule>::from_shared_ptr(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_wasm_function_coverage_data(
    code_ranges: ConstVector<WasmCodeRange>,
) -> unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>> {
    let p = rt::operator_new(size_of::<WasmFunctionCoverageData>()) as *mut WasmFunctionCoverageData;
    WasmFunctionCoverageData::construct(p, code_ranges);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_module_source_map(
    v8_isolate: *mut Isolate,
    src_map_str: Local<v8_primitive::String>,
) -> unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>> {
    let p = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
    WasmModuleSourceMap::construct(p, v8_isolate, src_map_str);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_default_job_worker(
    __args: shared_ptr<DefaultJobState>,
    __args_2: *mut *mut JobTask,
) -> unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    unique_ptr::<DefaultJobWorker, default_delete<DefaultJobWorker>>::with_p(rt::new_at(
        rt::operator_new(size_of::<DefaultJobWorker>()) as *mut DefaultJobWorker,
        DefaultJobWorker::new(weak_ptr::<DefaultJobState>::from_shared_ptr(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_default_platform_ref(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut unique_ptr<TracingController, default_delete<TracingController>>,
    __args_4: *mut PriorityMode,
) -> unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    let p = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::construct(
        p,
        __args,
        __args_2,
        unique_ptr::<TracingController, default_delete<TracingController>>::new_move(__args_3),
        *__args_4,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_default_platform(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut unique_ptr<TracingController, default_delete<TracingController>>,
) -> unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>> {
    let p = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::construct(
        p,
        __args,
        __args_2,
        unique_ptr::<TracingController, default_delete<TracingController>>::new_move(__args_3),
        PriorityMode::DontApply,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_worker_thread(
    runner: *mut DefaultWorkerThreadsTaskRunner,
    priority: ThreadPriority,
) -> unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>
{
    let p = rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerWorkerThread>())
        as *mut DefaultWorkerThreadsTaskRunnerWorkerThread;
    DefaultWorkerThreadsTaskRunnerWorkerThread::construct(p, runner, priority);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_weak_ptr(dispatcher: *mut DomainDispatcher) -> unique_ptr<WeakPtr, default_delete<WeakPtr>> {
    let p = rt::operator_new(size_of::<WeakPtr>()) as *mut WeakPtr;
    WeakPtr::construct(p, dispatcher);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incoming_deferred_message(
    __args: *mut *mut rt::c_void,
    __args_2: *mut span<u8, *const u8>,
) -> unique_ptr<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>> {
    unique_ptr::<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>::with_p(rt::new_at(
        rt::operator_new(size_of::<IncomingDeferredMessage>()) as *mut IncomingDeferredMessage,
        IncomingDeferredMessage::new(SharedPtrU8::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_primitive_value_mirror(
    __args: *mut Isolate,
    __args_2: Local<Primitive>,
    __args_3: *const i8,
) -> unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>> {
    rt::temp!(t, String16);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<PrimitiveValueMirror>()) as *mut PrimitiveValueMirror,
        PrimitiveValueMirror::new(__args, __args_2, {
            String16::construct_from_str(t.p(), __args_3);
            t.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_context_collected_callbacks(
    data: *mut WeakCallbackData,
) -> unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>> {
    let p = rt::operator_new(size_of::<ContextCollectedCallbacks>()) as *mut ContextCollectedCallbacks;
    ContextCollectedCallbacks::construct(p, data);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_v8_debugger_script(
    isolate: *mut Isolate,
    script: Local<debug_interface::Script>,
    had_compile_error: bool,
    execution_context_id: i32,
    agent: *mut V8DebuggerAgentImpl,
    client: *mut V8InspectorClient,
) -> unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>> {
    let p = rt::operator_new(size_of::<V8DebuggerScript>()) as *mut V8DebuggerScript;
    V8DebuggerScript::construct(p, isolate, script, had_compile_error, execution_context_id, agent, client);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap_snapshot_task(
    __args: *mut V8HeapProfilerAgentImpl,
    __args_2: shared_ptr<AsyncCallbacks>,
    __args_3: *mut HeapSnapshotProtocolOptions,
    __args_4: *mut unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>,
) -> unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    unique_ptr::<HeapSnapshotTask, default_delete<HeapSnapshotTask>>::with_p(rt::new_at(
        rt::operator_new(size_of::<HeapSnapshotTask>()) as *mut HeapSnapshotTask,
        HeapSnapshotTask::new(
            __args,
            <shared_ptr<AsyncCallbacks>>::new_copy(__args_2),
            *__args_3,
            unique_ptr::<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>::new_move(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_v8_regex(
    p1: *mut V8InspectorImpl,
    p2: *const String16,
    case_sensitive: bool,
    multiline: bool,
) -> unique_ptr<V8Regex, default_delete<V8Regex>> {
    let p = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
    V8Regex::construct(p, p1, p2, case_sensitive, multiline);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_usize_bool(__n: usize) -> UniquePtrArray_2<[AtomicBool; 0], *mut AtomicBool> {
    let p = rt::operator_new_array(rt::array_size::<AtomicBool>(__n, 0)) as *mut AtomicBool;
    rt::construct_array(p, __n, |e_2| *e_2 = AtomicBool::new_bool());
    UniquePtrArray_2::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

#[inline]
pub unsafe fn make_unique_usize_well_known_import(
    __n: usize,
) -> UniquePtrArray_2<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport> {
    let p = rt::operator_new_array(rt::array_size::<AtomicWellKnownImport>(__n, 0)) as *mut AtomicWellKnownImport;
    rt::construct_array(p, __n, |e_2| *e_2 = AtomicWellKnownImport::new_well_known_import());
    UniquePtrArray_2::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

#[inline]
pub unsafe fn make_unique_usize_wasm_function_coverage_data(__n: usize) -> UniquePtrArrayWasmFunctionCoverageData {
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
        *e_2 = unique_ptr::<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>::new()
    });
    UniquePtrArrayWasmFunctionCoverageData::with___private_constructor_tag(
        rt::zeroed!(__private_constructor_tag),
        p,
        __n,
    )
}

#[inline]
pub unsafe fn make_unique_usize_optimizing_compile_task_state(
    __n: usize,
) -> UniquePtrArray_2<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState> {
    let p = rt::operator_new_array_aligned(rt::array_size::<OptimizingCompileTaskState>(__n, 0), 64usize)
        as *mut OptimizingCompileTaskState;
    p.write_bytes(0, __n);
    UniquePtrArray_2::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

pub unsafe fn make_unique_for_overwrite(__n: usize) -> UniquePtrArray_2<[CallSiteFeedback; 0], *mut CallSiteFeedback> {
    let p = rt::start_array::<CallSiteFeedback, _>(
        rt::operator_new_array(rt::array_size::<CallSiteFeedback>(__n, rt::array_cookie::<CallSiteFeedback>())),
        __n,
    );
    rt::construct_array(p, __n, |e_2| *e_2 = CallSiteFeedback::new());
    UniquePtrArray_2::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::copies::lib::__ostream::basic_ostream::{ostream, ostream_vtable};
use crate::gen_::include::inspector::Debugger::{SearchMatch, SearchMatch_vtable};
use crate::gen_::include::inspector::Schema::{Domain, Domain_vtable};
use crate::gen_::src::inspector::protocol::Console::{
    Backend, ConsoleMessage, ConsoleMessage_vtable, DomainDispatcherImpl, DomainDispatcherImpl_vtable,
};
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, BreakLocation_vtable, CallFrame, CallFrame_vtable, DebugSymbols, DebugSymbols_vtable, Location,
    LocationRange, LocationRange_vtable, Location_vtable, ResolvedBreakpoint, ResolvedBreakpoint_vtable, Scope,
    Scope_vtable, ScriptPosition, ScriptPosition_vtable, WasmDisassemblyChunk, WasmDisassemblyChunk_vtable,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    Backend_CollectGarbageCallback, Backend_CollectGarbageCallback_vtable, Backend_TakeHeapSnapshotCallback,
    Backend_TakeHeapSnapshotCallback_vtable, CollectGarbageCallbackImpl, CollectGarbageCallbackImpl_vtable,
    SamplingHeapProfile, SamplingHeapProfileNode, SamplingHeapProfileNode_vtable, SamplingHeapProfileSample,
    SamplingHeapProfileSample_vtable, SamplingHeapProfile_vtable, TakeHeapSnapshotCallbackImpl,
    TakeHeapSnapshotCallbackImpl_vtable,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, CoverageRange_vtable, FunctionCoverage, FunctionCoverage_vtable, PositionTickInfo,
    PositionTickInfo_vtable, Profile, ProfileNode, ProfileNode_vtable, Profile_vtable, ScriptCoverage,
    ScriptCoverage_vtable,
};
use crate::gen_::src::inspector::protocol::Protocol::{
    BinaryValue, BinaryValue_vtable, DictionaryValue, DictionaryValue_vtable, FundamentalValue,
    FundamentalValue_vtable, ListValue, ListValue_vtable, Object, Object_vtable, StringValue, StringValue_vtable,
    Value, Value_vtable,
};
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallbackImpl, AwaitPromiseCallbackImpl_vtable, Backend_AwaitPromiseCallback,
    Backend_AwaitPromiseCallback_vtable, Backend_CallFunctionOnCallback, Backend_CallFunctionOnCallback_vtable,
    Backend_EvaluateCallback, Backend_EvaluateCallback_vtable, Backend_RunScriptCallback,
    Backend_RunScriptCallback_vtable, Backend_TerminateExecutionCallback, Backend_TerminateExecutionCallback_vtable,
    CallArgument, CallArgument_vtable, CallFunctionOnCallbackImpl, CallFunctionOnCallbackImpl_vtable, CustomPreview,
    CustomPreview_vtable, DeepSerializedValue_vtable, EntryPreview, EntryPreview_vtable, EvaluateCallbackImpl,
    EvaluateCallbackImpl_vtable, ExceptionDetails, ExceptionDetails_vtable, ExecutionContextDescription,
    ExecutionContextDescription_vtable, InternalPropertyDescriptor, InternalPropertyDescriptor_vtable, ObjectPreview,
    ObjectPreview_vtable, PrivatePropertyDescriptor, PrivatePropertyDescriptor_vtable, PropertyDescriptor_vtable,
    PropertyPreview, PropertyPreview_vtable, RemoteObject, RemoteObject_vtable, RunScriptCallbackImpl,
    RunScriptCallbackImpl_vtable, SerializationOptions, SerializationOptions_vtable, StackTrace, StackTraceId,
    StackTraceId_vtable, StackTrace_vtable, TerminateExecutionCallbackImpl, TerminateExecutionCallbackImpl_vtable,
};
use crate::imports::{__Cr_dtor_2cf9a, number_ctor_LocalizedNumberFormatter_ref_998b0};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceBase_vtable};
use crate::include::cppgc::heap::{
    Heap, Heap_HeapOptions, Heap_MarkingType, Heap_ResourceConstraints, Heap_StackSupport, Heap_SweepingType,
    Heap_vtable, StackStartMarker,
};
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::{Visitor, Visitor_vtable};
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode, priority_mode};
use crate::include::libplatform::v8_tracing::{
    TraceBuffer, TraceBufferChunk, TraceBuffer_vtable, TraceConfig, TraceWriter, TraceWriter_vtable,
};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_callbacks::JitCodeEvent;
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::{
    CppHeap, CppHeap_vtable, CustomSpaceStatisticsReceiver, CustomSpaceStatisticsReceiver_vtable,
};
use crate::include::v8_extension::{Extension, Extension_vtable};
use crate::include::v8_inspector::{
    DeepSerializationResult, DeepSerializedValue, StringBuffer, StringBuffer_vtable, V8Inspector, V8InspectorClient,
    V8InspectorSession, V8InspectorSession_Inspectable, V8InspectorSession_Inspectable_vtable,
    V8InspectorSession_vtable, V8Inspector_vtable, V8StackTrace, V8StackTrace_vtable,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::PropertyDescriptor;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{
    ConvertableToTraceFormat, ConvertableToTraceFormat_vtable, IdleTask, IdleTask_vtable, JobHandle, JobHandle_vtable,
    JobTask, JobTask_vtable, PageAllocator, PageAllocator_vtable, Platform, Platform_vtable, ScopedBlockingCall,
    ScopedBlockingCall_vtable, ScopedBoostablePriority, ScopedBoostablePriority_vtable, Task, TaskRunner, Task_vtable,
    TracingController, TracingController_vtable, VirtualAddressSpace,
};
use crate::include::v8_primitive::Primitive;
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfile_vtable, DiscardedSamplesDelegate, DiscardedSamplesDelegate_vtable,
    EmbedderGraph_Node, EmbedderGraph_Node_vtable,
};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_script::{
    Script, ScriptCompiler_CachedData, ScriptCompiler_CompilationDetails, ScriptCompiler_CompileOptions,
    ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_ExternalSourceStream, ScriptCompiler_ExternalSourceStreamBase,
    ScriptCompiler_ExternalSourceStreamBase_vtable, ScriptCompiler_ExternalSourceStream_vtable,
    ScriptCompiler_FlexibleExternalSourceStream, ScriptCompiler_FlexibleExternalSourceStream_vtable, ScriptType,
};
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegate_vtable, MeasureMemoryMode};
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_WasmDetectedFeatures_0, atomic_u32, atomic_usize};
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_8eaa9, __Cr_function_fn_06830, __Cr_function_fn_101aa, __Cr_function_fn_7a52a,
    __Cr_function_fn_a4d7b, __Cr_function_fn_d0930, __policy_storage,
};
use crate::lib::__hash_table::{
    __bucket_list_deallocator_417e, __hash_node, __hash_node_057e, __hash_node_0605, __hash_node_08ec,
    __hash_node_0e35, __hash_node_1443, __hash_node_2ed0, __hash_node_4a94, __hash_node_5227, __hash_node_54bb,
    __hash_node_5591, __hash_node_55d5, __hash_node_5af7, __hash_node_67c9, __hash_node_6e32, __hash_node_6f99,
    __hash_node_7c4a, __hash_node_911d, __hash_node_9a30, __hash_node_a6ad, __hash_node_bd3b, __hash_node_c54d,
    __hash_node_c5af, __hash_node_d457, __hash_node_d494, __hash_node_destructor, __hash_node_df8d, __hash_node_eaaf,
    __hash_node_ebb4, __hash_node_f2e5,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_37d1, allocator_4deb, allocator_54da, allocator_6b4e, allocator_6c1c, allocator_85cf,
    allocator___hash_node_String16_void_ptr, allocator___tree_node_String16_void_ptr, allocator_beea, allocator_c6d6,
    allocator_dbf3, allocator_e3d5, allocator_ecf5, allocator_f4fb, allocator_f909, allocator_fc35,
};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_default_delete_c09b7, __Cr_unique_ptr_017f_4017f, __Cr_unique_ptr_017f_9017f,
    __Cr_unique_ptr_178b_4178b, __Cr_unique_ptr_1e5d_51e5d, __Cr_unique_ptr_2343_02343,
    __Cr_unique_ptr_3555_b991b97f56513555, __Cr_unique_ptr_362e_3362e, __Cr_unique_ptr_3dab3,
    __Cr_unique_ptr_4061_b7728be979bb4061, __Cr_unique_ptr_4763_94763, __Cr_unique_ptr_4b0b_34b0b,
    __Cr_unique_ptr_4ed7_04ed7, __Cr_unique_ptr_51e6_151e6, __Cr_unique_ptr_51e6_851e6, __Cr_unique_ptr_51e9_751e9,
    __Cr_unique_ptr_55b7_f55b7, __Cr_unique_ptr_5c72d, __Cr_unique_ptr_6213_26213, __Cr_unique_ptr_65b5_365b5,
    __Cr_unique_ptr_66d9_766d9, __Cr_unique_ptr_6888_a6888, __Cr_unique_ptr_6eb9_f6eb9, __Cr_unique_ptr_6fe7_d6fe7,
    __Cr_unique_ptr_71ee_771ee, __Cr_unique_ptr_724b_0724b, __Cr_unique_ptr_73f7_c73f7, __Cr_unique_ptr_759c_e759c,
    __Cr_unique_ptr_794c_e794c, __Cr_unique_ptr_7d93_a7d93, __Cr_unique_ptr_7f51_77f51, __Cr_unique_ptr_81ab_a81ab,
    __Cr_unique_ptr_8323_18323, __Cr_unique_ptr_8323_98323, __Cr_unique_ptr_8429_28429, __Cr_unique_ptr_8618_28618,
    __Cr_unique_ptr_8b37_18b37, __Cr_unique_ptr_8dd9_98dd9, __Cr_unique_ptr_8f9f_18f9f, __Cr_unique_ptr_905f_f905f,
    __Cr_unique_ptr_9154_09154, __Cr_unique_ptr_9154_b9154, __Cr_unique_ptr_997c_f997c, __Cr_unique_ptr_9ae0_79ae0,
    __Cr_unique_ptr_BackingStore_43bf7, __Cr_unique_ptr_BlockState_15746, __Cr_unique_ptr_BlockState_bf09d,
    __Cr_unique_ptr_Block_7c98d, __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae,
    __Cr_unique_ptr_CompileTask_6d514, __Cr_unique_ptr_CompileTask_83b8e, __Cr_unique_ptr_CppHeap_84e1f,
    __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_Data_995ad, __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    __Cr_unique_ptr_DeepSerializedValue_a42c1, __Cr_unique_ptr_DomainDispatcherImpl_4747e,
    __Cr_unique_ptr_DomainDispatcherImpl_4dfe4, __Cr_unique_ptr_DomainDispatcherImpl_9092a,
    __Cr_unique_ptr_DomainDispatcherImpl_d24ed, __Cr_unique_ptr_DomainDispatcherImpl_dc3f1,
    __Cr_unique_ptr_DomainDispatcherImpl_f1857, __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_Domain_c2cac,
    __Cr_unique_ptr_GCTask_59481, __Cr_unique_ptr_GCTask_c9275, __Cr_unique_ptr_Heap_aa969, __Cr_unique_ptr_Heap_f7447,
    __Cr_unique_ptr_Impl_92705, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_JobTask_098f2,
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_JobTask_2c182, __Cr_unique_ptr_JobTask_7b486,
    __Cr_unique_ptr_Job_65847, __Cr_unique_ptr_Job_f7b25, __Cr_unique_ptr_Local_3566e, __Cr_unique_ptr_Local_73533,
    __Cr_unique_ptr_Local_e0e41, __Cr_unique_ptr_MeasureMemoryDelegate_1f441,
    __Cr_unique_ptr_MeasureMemoryDelegate_67388, __Cr_unique_ptr_PageAllocator_3c9d7,
    __Cr_unique_ptr_PageAllocator_59bc4, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_Platform_6668f,
    __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_PropertyDescriptor_e0e2f,
    __Cr_unique_ptr_RemoteObject_1e809, __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3,
    __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_StackTraceId_4ced2, __Cr_unique_ptr_StackTraceId_8b5b0,
    __Cr_unique_ptr_StackTrace_d8333, __Cr_unique_ptr_StackTrace_df7a0, __Cr_unique_ptr_Task_7a399,
    __Cr_unique_ptr_Task_a41a4, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_e9f22,
    __Cr_unique_ptr_TimerTask_38cf4, __Cr_unique_ptr_TimerTask_95446, __Cr_unique_ptr_TracingController_8df68,
    __Cr_unique_ptr_TracingController_f7ec3, __Cr_unique_ptr_a04f_ba04f, __Cr_unique_ptr_a96e_7a96e,
    __Cr_unique_ptr_b539b, __Cr_unique_ptr_b617_2b617, __Cr_unique_ptr_b9cf3, __Cr_unique_ptr_bb24_fbb24,
    __Cr_unique_ptr_c0e9_8c0e9, __Cr_unique_ptr_c12b_0c12b, __Cr_unique_ptr_c12b_1c12b, __Cr_unique_ptr_c792_2c792,
    __Cr_unique_ptr_cc2b_1cc2b, __Cr_unique_ptr_d73f_6d73f, __Cr_unique_ptr_e533_5e533, __Cr_unique_ptr_e8c8_7e8c8,
    __Cr_unique_ptr_e8c8_fe8c8, __Cr_unique_ptr_f4b7_5f4b7, __Cr_unique_ptr_fea1_5fea1,
    __Cr_unique_ptr_i8_ptr_array_36965, __Cr_unique_ptr_i8_ptr_array_deb9d,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100, __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    default_delete_Local, unique_ptr_0048, unique_ptr_0150, unique_ptr_0189, unique_ptr_0274, unique_ptr_038d,
    unique_ptr_03cb, unique_ptr_047b, unique_ptr_06b5, unique_ptr_083d, unique_ptr_0868, unique_ptr_08d0,
    unique_ptr_0944, unique_ptr_098d, unique_ptr_09f2, unique_ptr_0a24, unique_ptr_0aaa, unique_ptr_0abd,
    unique_ptr_0ac8, unique_ptr_0af6, unique_ptr_0c3a, unique_ptr_0dca, unique_ptr_0e3c, unique_ptr_0e62,
    unique_ptr_0eaf, unique_ptr_0ee4, unique_ptr_0fe6, unique_ptr_1007, unique_ptr_111b, unique_ptr_1129,
    unique_ptr_1240, unique_ptr_1328, unique_ptr_1365, unique_ptr_13db, unique_ptr_1496, unique_ptr_14e5,
    unique_ptr_156b, unique_ptr_15a5, unique_ptr_1716, unique_ptr_1719, unique_ptr_182b, unique_ptr_18b4,
    unique_ptr_1996, unique_ptr_19c8, unique_ptr_1a91, unique_ptr_1bac, unique_ptr_1f56, unique_ptr_225d,
    unique_ptr_2284, unique_ptr_242f, unique_ptr_2497, unique_ptr_25a2, unique_ptr_25b3, unique_ptr_2770,
    unique_ptr_2781, unique_ptr_27b9, unique_ptr_2874, unique_ptr_289b, unique_ptr_28d4, unique_ptr_295d,
    unique_ptr_2a27, unique_ptr_2a29, unique_ptr_2b1c, unique_ptr_2b6c, unique_ptr_2d4b, unique_ptr_2f64,
    unique_ptr_3180, unique_ptr_31d7, unique_ptr_33c8, unique_ptr_342a, unique_ptr_3449, unique_ptr_3472,
    unique_ptr_3498, unique_ptr_34a6, unique_ptr_34c8, unique_ptr_375e, unique_ptr_37ce, unique_ptr_3910,
    unique_ptr_3936, unique_ptr_39d8, unique_ptr_3ac5, unique_ptr_3bf1, unique_ptr_3e55, unique_ptr_3f92,
    unique_ptr_3ffe, unique_ptr_41e5, unique_ptr_426b, unique_ptr_4346, unique_ptr_43ca, unique_ptr_43da,
    unique_ptr_43f6, unique_ptr_44a9, unique_ptr_4769, unique_ptr_477b, unique_ptr_47ae, unique_ptr_4812,
    unique_ptr_4834, unique_ptr_4861, unique_ptr_4897, unique_ptr_4a08, unique_ptr_4a63, unique_ptr_4ab5,
    unique_ptr_4d60, unique_ptr_4ef3, unique_ptr_4fc3, unique_ptr_500e, unique_ptr_5037, unique_ptr_50b2,
    unique_ptr_50f4, unique_ptr_516c, unique_ptr_5217, unique_ptr_522f, unique_ptr_52c8, unique_ptr_54b9,
    unique_ptr_557f, unique_ptr_5659, unique_ptr_566b, unique_ptr_5676, unique_ptr_56e7, unique_ptr_5729,
    unique_ptr_5794, unique_ptr_581d, unique_ptr_585b, unique_ptr_5875, unique_ptr_5884, unique_ptr_58c3,
    unique_ptr_5944, unique_ptr_597c, unique_ptr_5a5c, unique_ptr_5b10, unique_ptr_5b85, unique_ptr_5ddf,
    unique_ptr_5eac, unique_ptr_5f38, unique_ptr_5f82, unique_ptr_5fbc, unique_ptr_609d, unique_ptr_61b4,
    unique_ptr_62dd, unique_ptr_6316, unique_ptr_6335, unique_ptr_6359, unique_ptr_6526, unique_ptr_6581,
    unique_ptr_6590, unique_ptr_65c0, unique_ptr_65db, unique_ptr_6601, unique_ptr_676a, unique_ptr_67ac,
    unique_ptr_67c2, unique_ptr_67e3, unique_ptr_6925, unique_ptr_6bb9, unique_ptr_6bcb, unique_ptr_6c9e,
    unique_ptr_6e9b, unique_ptr_6f2d, unique_ptr_6f32, unique_ptr_7166, unique_ptr_717e, unique_ptr_7285,
    unique_ptr_73d9, unique_ptr_74b1, unique_ptr_7544, unique_ptr_759b, unique_ptr_763f, unique_ptr_7662,
    unique_ptr_7699, unique_ptr_7715, unique_ptr_776d, unique_ptr_778c, unique_ptr_77ae, unique_ptr_77d9,
    unique_ptr_78c7, unique_ptr_7944, unique_ptr_7cfa, unique_ptr_7d60, unique_ptr_7d83, unique_ptr_7dab,
    unique_ptr_7df9, unique_ptr_7e5c, unique_ptr_7e73, unique_ptr_7f10, unique_ptr_7f59, unique_ptr_7f6c,
    unique_ptr_7f9d, unique_ptr_81a5, unique_ptr_82cb, unique_ptr_8457, unique_ptr_85d2, unique_ptr_863b,
    unique_ptr_86e3, unique_ptr_86e5, unique_ptr_899c, unique_ptr_89d4, unique_ptr_8c99, unique_ptr_8cd4,
    unique_ptr_8cde, unique_ptr_8dff, unique_ptr_8e08, unique_ptr_8ecb, unique_ptr_91b0, unique_ptr_9452,
    unique_ptr_946e, unique_ptr_9534, unique_ptr_9537, unique_ptr_968b, unique_ptr_969b, unique_ptr_9718,
    unique_ptr_9774, unique_ptr_9839, unique_ptr_9847, unique_ptr_9896, unique_ptr_99d5, unique_ptr_9a34,
    unique_ptr_9c46, unique_ptr_9d21, unique_ptr_9f0a, unique_ptr_9f2c, unique_ptr_ActivateMemoryReducerTask,
    unique_ptr_ActiveSystemPages, unique_ptr_AlignedCachedData, unique_ptr_AllocationNode,
    unique_ptr_AllocationObserver, unique_ptr_AllocationProfile, unique_ptr_AllocationTracker,
    unique_ptr_AllocationTrackerForDebugging, unique_ptr_Allocator, unique_ptr_AllocatorPolicy,
    unique_ptr_ArrayBufferSweeper, unique_ptr_AssemblerBuffer, unique_ptr_AssumptionsJournal,
    unique_ptr_AstValueFactory, unique_ptr_AsyncCompilationResolver, unique_ptr_AsyncCompileJob, unique_ptr_AsyncGC,
    unique_ptr_AsyncStackTrace, unique_ptr_AsyncState, unique_ptr_AsyncStreamingProcessor,
    unique_ptr_AsyncWaiterTimeoutTask, unique_ptr_AwaitPromiseCallback, unique_ptr_AwaitPromiseCallbackImpl,
    unique_ptr_BackgroundCompileJob, unique_ptr_BackgroundCompileTask, unique_ptr_BackgroundDeserializeTask,
    unique_ptr_BackingStoreBase, unique_ptr_BaseSpace, unique_ptr_BaselineBatchCompilerJob,
    unique_ptr_BasicBlockProfilerData, unique_ptr_BigIntMirror, unique_ptr_BinaryValue, unique_ptr_BlockVector,
    unique_ptr_BoundedPageAllocator, unique_ptr_BreakIterator, unique_ptr_BreakLocation,
    unique_ptr_BytecodeOffsetIterator, unique_ptr_BytecodeSequenceNode, unique_ptr_CachedData,
    unique_ptr_CachedScript_ptr_7284, unique_ptr_Calendar, unique_ptr_CallArgument, unique_ptr_CallFunctionOnCallback,
    unique_ptr_CallFunctionOnCallbackImpl, unique_ptr_CallSiteFeedback_array, unique_ptr_CalleeSavedRegisters,
    unique_ptr_CancelToken, unique_ptr_CancelableFuncTask, unique_ptr_CancelableIdleFuncTask,
    unique_ptr_CancelableIdleTask, unique_ptr_CancelableTask, unique_ptr_CancelableTaskManager,
    unique_ptr_CanonicalHandlesMap, unique_ptr_CaseInfo_0ab5, unique_ptr_Case_21d1,
    unique_ptr_ClassNameAsHeapObjectNameScope, unique_ptr_ClearWeakScriptHandleTask, unique_ptr_CodeAddressMap,
    unique_ptr_CodeGenerator, unique_ptr_CodeLargeObjectSpace, unique_ptr_CodeRange, unique_ptr_CodeSpace,
    unique_ptr_CodeTracer, unique_ptr_Collator, unique_ptr_CollectGarbageCallback,
    unique_ptr_CollectGarbageCallbackImpl, unique_ptr_CollectionBarrier, unique_ptr_CommandLineAPIScope,
    unique_ptr_CompactionWorklists, unique_ptr_CompilationEventCallback, unique_ptr_CompilationState,
    unique_ptr_CompilationStateCallback, unique_ptr_CompilationStatistics, unique_ptr_CompilationUnitBuilder,
    unique_ptr_CompileStep, unique_ptr_ConcurrentBaselineCompiler, unique_ptr_ConcurrentMarking,
    unique_ptr_ConcurrentMarkingTask, unique_ptr_ConcurrentMarkingVisitor, unique_ptr_ConcurrentSweepTask,
    unique_ptr_ConsoleMessage, unique_ptr_ConsumeCodeCacheTask, unique_ptr_ConsumedPreparseData,
    unique_ptr_ContextCollectedCallbacks, unique_ptr_ConvertableToTraceFormat, unique_ptr_Coverage,
    unique_ptr_CoverageRange, unique_ptr_CppMarkingState, unique_ptr_CpuProfile,
    unique_ptr_CpuProfileMaxSamplesCallbackTask, unique_ptr_CpuProfiler, unique_ptr_CpuProfilesCollection,
    unique_ptr_CpuTraceMarkExtension, unique_ptr_CurrentGCInfo, unique_ptr_CustomPreview, unique_ptr_CustomSpaceBase,
    unique_ptr_CustomSpaceStatisticsReceiver, unique_ptr_DateIntervalFormat, unique_ptr_DateTimePatternGenerator,
    unique_ptr_DebugInfo, unique_ptr_DebugInfoImpl, unique_ptr_DebugPropertyIterator, unique_ptr_DebugScopeIterator,
    unique_ptr_DebugSideTable, unique_ptr_DebugSideTableBuilder, unique_ptr_DebugSymbols,
    unique_ptr_DebugWasmScopeIterator, unique_ptr_DecodeFunctionBody, unique_ptr_DecodeFunctionLength,
    unique_ptr_DecodeNumberOfFunctions, unique_ptr_DecodeSectionID, unique_ptr_DecodeSectionLength,
    unique_ptr_DecodeSectionPayload, unique_ptr_DecodedNameSection, unique_ptr_DecodingState,
    unique_ptr_DeepSerializationResult, unique_ptr_DefaultAssemblerBuffer, unique_ptr_DefaultJobHandle,
    unique_ptr_DefaultJobWorker, unique_ptr_DefaultPlatform, unique_ptr_DeferredMessage, unique_ptr_DelayedEventBase,
    unique_ptr_DelayedEvent_WasmModuleCompiled, unique_ptr_DeoptimizedFrameInfo, unique_ptr_DeserializeCodeTask,
    unique_ptr_DictionaryValue, unique_ptr_DisableBreak, unique_ptr_DisassemblyCollectorImpl,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_DisplayNamesInternal, unique_ptr_DomainDispatcher,
    unique_ptr_Duration, unique_ptr_EmbedderStackStateScope, unique_ptr_EmbedderState, unique_ptr_EmptyStringBuffer,
    unique_ptr_EmulatedVirtualAddressSubspace, unique_ptr_EntryPreview, unique_ptr_EphemeronRememberedSet,
    unique_ptr_Evacuator, unique_ptr_EvaluateCallback, unique_ptr_EvaluateCallbackImpl, unique_ptr_ExceptionDetails,
    unique_ptr_ExecutionContextDescription, unique_ptr_Extension, unique_ptr_ExternalAssemblerBufferImpl,
    unique_ptr_ExternalSourceStream, unique_ptr_ExternalSourceStreamBase, unique_ptr_ExternalizeStringExtension,
    unique_ptr_FastApiData, unique_ptr_FinalizationRegistryCleanupTask, unique_ptr_FlexibleExternalSourceStream,
    unique_ptr_FrameInspector, unique_ptr_FreeHandlerBase, unique_ptr_FreeList, unique_ptr_FunctionCoverage,
    unique_ptr_FunctionMirror, unique_ptr_FundamentalValue, unique_ptr_GCExtension, unique_ptr_GCInvokerImpl,
    unique_ptr_GCTracer, unique_ptr_GlobalSafepoint, unique_ptr_GlobalSafepointInterruptTask, unique_ptr_Global_Script,
    unique_ptr_HeapEntriesAllocator, unique_ptr_HeapEntry_ptr_b086, unique_ptr_HeapGrowingImpl,
    unique_ptr_HeapObjectsFilter, unique_ptr_HeapObjectsMap, unique_ptr_HeapProfiler,
    unique_ptr_HeapProfilerNativeMoveListener, unique_ptr_HeapSnapshot, unique_ptr_HeapSnapshotProgress,
    unique_ptr_HeapSnapshotTask, unique_ptr_HeartbeatTask, unique_ptr_ICU4CPluralRulesBackend, unique_ptr_IdleTask,
    unique_ptr_IncomingDeferredMessage, unique_ptr_IncrementalMarking, unique_ptr_IncrementalMarkingJob,
    unique_ptr_IncrementalMarkingSchedule, unique_ptr_IncrementalMarkingTask, unique_ptr_IncrementalSweepTask,
    unique_ptr_InspectableHeapObject, unique_ptr_InspectedContext, unique_ptr_Instant,
    unique_ptr_InstantiateBytesResultResolver, unique_ptr_InstantiationResultResolver,
    unique_ptr_InternalPropertyDescriptor, unique_ptr_InterpreterCompilationJob, unique_ptr_IsolateInfo,
    unique_ptr_IsolateSafepoint, unique_ptr_JSHeapBroker, unique_ptr_JitLogger, unique_ptr_JobDispatcher,
    unique_ptr_JobHandle, unique_ptr_JobTaskMajor, unique_ptr_JobTaskMinor, unique_ptr_JsonTraceValue,
    unique_ptr_JumpOptimizationInfo, unique_ptr_Label_ptr_array, unique_ptr_LargePageSpace,
    unique_ptr_LazyCompileDispatcher, unique_ptr_LiftoffFrameDescriptionForDeopt, unique_ptr_LimitBasedMemoryReducer,
    unique_ptr_ListFormatter, unique_ptr_ListValue, unique_ptr_LocalHandles, unique_ptr_LocalIsolate,
    unique_ptr_Locale, unique_ptr_LocaleDisplayNames, unique_ptr_Location, unique_ptr_LocationMirror,
    unique_ptr_LocationRange, unique_ptr_LogCodesTask, unique_ptr_LogFile, unique_ptr_LowLevelLogger,
    unique_ptr_MaglevCodeGenerator, unique_ptr_MaglevCompilationInfo, unique_ptr_MaglevCompilationJob,
    unique_ptr_MaglevGraphLabeller, unique_ptr_MaglevPipelineStatistics, unique_ptr_MaglevPrintingVisitor,
    unique_ptr_MainMarkingVisitor, unique_ptr_MajorSweeperJob, unique_ptr_MarkCompactCollector, unique_ptr_Marker,
    unique_ptr_MarkerBase, unique_ptr_MarkingBarrier, unique_ptr_MarkingStateBase, unique_ptr_MarkingWorklists,
    unique_ptr_MemoryAllocator, unique_ptr_MemoryMappedFile, unique_ptr_MemoryMeasurement, unique_ptr_MemoryPool,
    unique_ptr_MemoryPressureInterruptTask, unique_ptr_MemoryReducer, unique_ptr_MemoryReducerBase,
    unique_ptr_MessageBuilder, unique_ptr_MetricRecorder, unique_ptr_MetricRecorderAdapter,
    unique_ptr_MinorGCHeapGrowing, unique_ptr_MinorGCJob, unique_ptr_MinorMarkSweepCollector,
    unique_ptr_MinorMarkingState, unique_ptr_MinorSweeperJob, unique_ptr_ModuleDecoderImpl,
    unique_ptr_MoveListenerImpl, unique_ptr_Mutex, unique_ptr_NameBuffer, unique_ptr_NamesProvider,
    unique_ptr_NativeModule, unique_ptr_NativeModuleInfo, unique_ptr_NewLargeObjectSpace, unique_ptr_Node,
    unique_ptr_NodeSpace_Node, unique_ptr_NodeState_ptr_2f5a, unique_ptr_NodeState_ptr_3335,
    unique_ptr_NodeState_ptr_675d, unique_ptr_Node_ptr_6461, unique_ptr_Node_ptr_ptr_0c3c,
    unique_ptr_Node_ptr_ptr_a440, unique_ptr_NormalPageSpace, unique_ptr_Notification, unique_ptr_NumberMirror,
    unique_ptr_NumberingSystem, unique_ptr_Object, unique_ptr_ObjectIterator, unique_ptr_ObjectMirror,
    unique_ptr_ObjectPreview, unique_ptr_ObjectStats, unique_ptr_OffsetsProvider, unique_ptr_OldLargeObjectSpace,
    unique_ptr_OldSpace, unique_ptr_OnHeapConsumedPreparseData, unique_ptr_OpIndex_ptr_dd4a,
    unique_ptr_OptimizedCompilationJob, unique_ptr_OptimizingCompileTaskExecutor,
    unique_ptr_OptimizingCompileTaskState_array, unique_ptr_OutgoingDeferredMessage, unique_ptr_PageBackend,
    unique_ptr_PageEvacuationJob, unique_ptr_PageMemoryRegion, unique_ptr_PagedNewSpace,
    unique_ptr_PagedSpaceAllocatorPolicy, unique_ptr_ParallelClearingJob, unique_ptr_ParallelItem,
    unique_ptr_ParsedDate, unique_ptr_ParsedDateTime, unique_ptr_ParsedZonedDateTime, unique_ptr_ParserHandler,
    unique_ptr_PerfBasicLogger, unique_ptr_PerfJitLogger, unique_ptr_PersistentHandles,
    unique_ptr_PersistentHandlesList, unique_ptr_PipelineCompilationJob, unique_ptr_PipelineData, unique_ptr_PlainDate,
    unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth,
    unique_ptr_PluralRules, unique_ptr_PluralRulesInternal, unique_ptr_PointersUpdatingJob,
    unique_ptr_PositionTickInfo, unique_ptr_PostponeInterruptsScope, unique_ptr_PreFinalizerHandler,
    unique_ptr_PreSerialized, unique_ptr_PrimitiveValueMirror, unique_ptr_PrivatePropertyDescriptor,
    unique_ptr_Profile, unique_ptr_ProfileInformation, unique_ptr_ProfileNode, unique_ptr_Profiler,
    unique_ptr_ProfilerCodeObserver, unique_ptr_ProfilerEventsProcessor, unique_ptr_ProfilerListener,
    unique_ptr_ProfilingScope, unique_ptr_PropertyIterator, unique_ptr_PropertyPreview, unique_ptr_ProtocolError,
    unique_ptr_ProtocolPromiseHandler, unique_ptr_PrototypeAssignments, unique_ptr_Provider,
    unique_ptr_QuarantinedPageSweeper, unique_ptr_QueueImpl, unique_ptr_RareData, unique_ptr_ReadOnlyArtifacts,
    unique_ptr_ReadOnlyHeap, unique_ptr_RecursionLevel, unique_ptr_RegExpMacroAssembler, unique_ptr_RegionAllocator,
    unique_ptr_ReleasePooledChunksTask, unique_ptr_RememberedSetUpdatingItem, unique_ptr_RemoteCallFrameId,
    unique_ptr_RemoteObjectId, unique_ptr_ResolveAsyncWaiterPromisesTask, unique_ptr_ResolvedBreakpoint,
    unique_ptr_Response, unique_ptr_RpoNumber_ptr_ed1d, unique_ptr_RunInterruptsTask, unique_ptr_RunScriptCallback,
    unique_ptr_RunScriptCallbackImpl, unique_ptr_SafepointScope, unique_ptr_Sample, unique_ptr_SampleInfo_ptr_1e6a,
    unique_ptr_Sampler, unique_ptr_SamplingHeapProfile, unique_ptr_SamplingHeapProfileNode,
    unique_ptr_SamplingHeapProfileSample, unique_ptr_SamplingHeapProfiler, unique_ptr_SamplingThread,
    unique_ptr_Scavenger, unique_ptr_ScavengerCollector, unique_ptr_ScavengerJobTask, unique_ptr_Scope,
    unique_ptr_ScopeIterator, unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_ScriptStreamingData,
    unique_ptr_ScriptStreamingTask, unique_ptr_SemiSpaceNewSpace, unique_ptr_Serializable,
    unique_ptr_SerializationOptions, unique_ptr_SharedLargeObjectSpace, unique_ptr_SharedObjectConveyorHandles,
    unique_ptr_SharedReadOnlySpace, unique_ptr_SharedSpace, unique_ptr_SharedTrustedLargeObjectSpace,
    unique_ptr_SharedTrustedSpace, unique_ptr_SimpleDateFormat, unique_ptr_SnapshotData_ptr_01fa,
    unique_ptr_SnapshotData_ptr_058a, unique_ptr_SnapshotData_ptr_0df6, unique_ptr_SnapshotData_ptr_2831,
    unique_ptr_SnapshotData_ptr_30e8, unique_ptr_SnapshotData_ptr_383d, unique_ptr_SnapshotData_ptr_6ae2,
    unique_ptr_SnapshotData_ptr_7608, unique_ptr_SnapshotData_ptr_8d53, unique_ptr_SnapshotData_ptr_95d4,
    unique_ptr_SnapshotData_ptr_b481, unique_ptr_SourcePositionTable, unique_ptr_SourceStream, unique_ptr_Space,
    unique_ptr_Stack, unique_ptr_StackMemory, unique_ptr_StackTraceIterator, unique_ptr_State_ptr_382b,
    unique_ptr_State_ptr_6f9a, unique_ptr_StatisticsExtension, unique_ptr_StatsCollector, unique_ptr_StatsScope,
    unique_ptr_StickySpace, unique_ptr_Storage, unique_ptr_StreamingDecoder, unique_ptr_StreamingProcessor,
    unique_ptr_StressConcurrentAllocationTask, unique_ptr_StringBuffer, unique_ptr_StringBuffer16,
    unique_ptr_StringBuffer8, unique_ptr_StringEnumeration, unique_ptr_StringForwardingTable, unique_ptr_StringTable,
    unique_ptr_StringValue, unique_ptr_StringsStorage, unique_ptr_Sweeper, unique_ptr_SweeperImpl,
    unique_ptr_SweepingJob, unique_ptr_SweepingOnMutatorThreadObserver, unique_ptr_SweepingState,
    unique_ptr_SymbolMirror, unique_ptr_Symbolizer, unique_ptr_TakeHeapSnapshotCallback,
    unique_ptr_TakeHeapSnapshotCallbackImpl, unique_ptr_TaskOnContextDispose, unique_ptr_TaskState,
    unique_ptr_TemporaryObjectsTracker, unique_ptr_TerminateExecutionCallback,
    unique_ptr_TerminateExecutionCallbackImpl, unique_ptr_TerminateTask, unique_ptr_Ticker, unique_ptr_TimeZone,
    unique_ptr_TraceBuffer, unique_ptr_TraceBufferChunk, unique_ptr_TraceConfig, unique_ptr_TraceWriter,
    unique_ptr_TracedValue, unique_ptr_TracingCpuProfilerImpl, unique_ptr_Tree_ptr_79af,
    unique_ptr_TriggerFailureExtension, unique_ptr_TrustedLargeObjectSpace, unique_ptr_TrustedSpace,
    unique_ptr_TurbofanCompilationJob, unique_ptr_TurbofanPipelineStatistics, unique_ptr_TurboshaftCompilationJob,
    unique_ptr_TypedSlots, unique_ptr_UnicodeString, unique_ptr_UnifiedHeapMarker,
    unique_ptr_UnifiedHeapVerificationVisitor, unique_ptr_Unit_array, unique_ptr_UnoptimizedCompilationJob,
    unique_ptr_UnreachableObjectsFilter, unique_ptr_UpdatingItem, unique_ptr_Utf16CharacterStream,
    unique_ptr_V8ConsoleAgentImpl, unique_ptr_V8ConsoleMessage, unique_ptr_V8ConsoleMessageStorage,
    unique_ptr_V8Debugger, unique_ptr_V8DebuggerAgentImpl, unique_ptr_V8DebuggerScript,
    unique_ptr_V8HeapProfilerAgentImpl, unique_ptr_V8Inspector, unique_ptr_V8InspectorSession,
    unique_ptr_V8InspectorSessionImpl, unique_ptr_V8ProfilerAgentImpl, unique_ptr_V8Regex,
    unique_ptr_V8RuntimeAgentImpl, unique_ptr_V8SchemaAgentImpl, unique_ptr_V8StackTrace, unique_ptr_V8StackTraceImpl,
    unique_ptr_ValidateFunctionsStreamingJob, unique_ptr_ValidateFunctionsTask, unique_ptr_Value,
    unique_ptr_ValueMirror, unique_ptr_ValueType_array, unique_ptr_Value_array, unique_ptr_VerificationVisitor,
    unique_ptr_VirtualAddressSpace, unique_ptr_VirtualAddressSpacePageAllocator, unique_ptr_Visitor,
    unique_ptr_WasmCode, unique_ptr_WasmCodePointer_array, unique_ptr_WasmCodeRange_array,
    unique_ptr_WasmCode_ptr_array, unique_ptr_WasmDeoptEntry_array, unique_ptr_WasmDisassemblyChunk,
    unique_ptr_WasmExport_8839, unique_ptr_WasmFunctionCoverageData, unique_ptr_WasmGCForegroundTask,
    unique_ptr_WasmModuleSourceMap, unique_ptr_WasmStreaming, unique_ptr_WasmStreamingImpl,
    unique_ptr_WeakCallbackJobTask, unique_ptr_WeakPtr, unique_ptr_WorkerThread, unique_ptr_WrapOptions,
    unique_ptr_WriteOutPGOTask, unique_ptr_YoungGenerationMarkingVisitor_0, unique_ptr_YoungPendingAllocations,
    unique_ptr_Zone, unique_ptr_ZoneConsumedPreparseData, unique_ptr_ZonedDateTime, unique_ptr___empty_state_i8,
    unique_ptr___loop_i8, unique_ptr___node_i8, unique_ptr___state_i8_ptr_3d8a, unique_ptr___thread_struct,
    unique_ptr_a120, unique_ptr_a127, unique_ptr_a184, unique_ptr_a302, unique_ptr_a31d, unique_ptr_a416,
    unique_ptr_a459, unique_ptr_a515, unique_ptr_a57f, unique_ptr_a639, unique_ptr_a777, unique_ptr_a811,
    unique_ptr_a821, unique_ptr_aadf, unique_ptr_aae5, unique_ptr_abbd, unique_ptr_afa1,
    unique_ptr_array_PersistentNode_256, unique_ptr_atomic_WellKnownImport_array, unique_ptr_atomic_bool_array,
    unique_ptr_atomic_u32_array, unique_ptr_b065, unique_ptr_b081, unique_ptr_b0cd, unique_ptr_b137, unique_ptr_b30e,
    unique_ptr_b348, unique_ptr_b35b, unique_ptr_b3ae, unique_ptr_b46c, unique_ptr_b471, unique_ptr_b4f2,
    unique_ptr_b541, unique_ptr_b5a4, unique_ptr_b609, unique_ptr_b7b0, unique_ptr_bb90, unique_ptr_bc70,
    unique_ptr_bd73, unique_ptr_bdbe, unique_ptr_be3d, unique_ptr_bec8, unique_ptr_bef6, unique_ptr_c024,
    unique_ptr_c0d7, unique_ptr_c12f, unique_ptr_c17f, unique_ptr_c243, unique_ptr_c277, unique_ptr_c293,
    unique_ptr_c2b7, unique_ptr_c2de, unique_ptr_c33c, unique_ptr_c3a5, unique_ptr_c40c, unique_ptr_c470,
    unique_ptr_c51f, unique_ptr_c59f, unique_ptr_c5dc, unique_ptr_c6e8, unique_ptr_c716, unique_ptr_c729,
    unique_ptr_c76d, unique_ptr_c88d, unique_ptr_cb6c, unique_ptr_cba8, unique_ptr_cc48, unique_ptr_cc8b,
    unique_ptr_ccbe, unique_ptr_cd43, unique_ptr_cd51, unique_ptr_cd53, unique_ptr_cda0, unique_ptr_ce7e,
    unique_ptr_cee4, unique_ptr_const_i8_array, unique_ptr_const_u8_array, unique_ptr_d0c5, unique_ptr_d16c,
    unique_ptr_d1e6, unique_ptr_d2a7, unique_ptr_d35e, unique_ptr_d557, unique_ptr_d598, unique_ptr_d5b1,
    unique_ptr_d675, unique_ptr_d6de, unique_ptr_d86b, unique_ptr_d8f8, unique_ptr_d8fc, unique_ptr_d8fe,
    unique_ptr_da18, unique_ptr_dc4a, unique_ptr_dc55, unique_ptr_ddfa, unique_ptr_de10, unique_ptr_dea7,
    unique_ptr_df85, unique_ptr_e003, unique_ptr_e039, unique_ptr_e2b3, unique_ptr_e32c, unique_ptr_e32e,
    unique_ptr_e462, unique_ptr_e485, unique_ptr_e4f0, unique_ptr_e522, unique_ptr_e57e, unique_ptr_e59c,
    unique_ptr_e764, unique_ptr_e8d0, unique_ptr_e94c, unique_ptr_ea35, unique_ptr_ea6c, unique_ptr_eb5a,
    unique_ptr_ebb4, unique_ptr_ebe8, unique_ptr_f025, unique_ptr_f043, unique_ptr_f057, unique_ptr_f13f,
    unique_ptr_f20b, unique_ptr_f295, unique_ptr_f2c8, unique_ptr_f336, unique_ptr_f396, unique_ptr_f3a3,
    unique_ptr_f3ae, unique_ptr_f3d1, unique_ptr_f40c, unique_ptr_f54d, unique_ptr_f618, unique_ptr_f73d,
    unique_ptr_f795, unique_ptr_f7b4, unique_ptr_f7c5, unique_ptr_f83a, unique_ptr_f93d, unique_ptr_fae6,
    unique_ptr_faec, unique_ptr_fbee, unique_ptr_fc6e, unique_ptr_fca2, unique_ptr_fccb, unique_ptr_fcf1,
    unique_ptr_fd45, unique_ptr_fe83, unique_ptr_ff60, unique_ptr_i32_array, unique_ptr_i32_ptr_37ba,
    unique_ptr_i32_ptr_9071, unique_ptr_i8_array, unique_ptr_map_u32_NameMap, unique_ptr_map_u32_WireBytesRef,
    unique_ptr_ostream, unique_ptr_u16_array, unique_ptr_u32_array, unique_ptr_u8_array, unique_ptr_u8_ptr_array,
    unique_ptr_usize_ptr, unique_ptr_usize_ptr_3965, unique_ptr_vector_String16, unique_ptr_vector_i32,
    unique_ptr_vector_u8, unique_ptr_vector_unique_ptr_BreakLocation, unique_ptr_vector_unique_ptr_CallArgument,
    unique_ptr_vector_unique_ptr_CoverageRange, unique_ptr_vector_unique_ptr_DebugSymbols,
    unique_ptr_vector_unique_ptr_Domain, unique_ptr_vector_unique_ptr_EntryPreview,
    unique_ptr_vector_unique_ptr_Location, unique_ptr_vector_unique_ptr_LocationRange,
    unique_ptr_vector_unique_ptr_ProfileNode, unique_ptr_vector_unique_ptr_RemoteObject,
    unique_ptr_vector_unique_ptr_Scope, unique_ptr_vector_unique_ptr_ScriptCoverage,
    unique_ptr_vector_unique_ptr_ScriptPosition, unique_ptr_vector_unique_ptr_SearchMatch, unique_ptr_vector_usize,
    unique_ptr_wasm_source_info_t,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__thread::thread::__thread_struct;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_1115___tree_deleter, __tree_52ea___tree_deleter, __tree_9077___tree_deleter,
    __tree_af6c___tree_deleter, __tree_b651___tree_deleter, __tree_node_00c2, __tree_node_05fb, __tree_node_0f1e,
    __tree_node_1ad7, __tree_node_1af7, __tree_node_2b94, __tree_node_3e1f, __tree_node_43a7, __tree_node_47d6,
    __tree_node_84b9, __tree_node_97bc, __tree_node_9f1a, __tree_node_b6a4, __tree_node_d3eb, __tree_node_destructor,
    __tree_node_e851, __tree_node_f711, __tree_node_f73a, __tree_usize_less_usize_allocator_usize___tree_deleter,
};
use crate::lib::__utility::pair::{
    pair_0cf4, pair_3afd, pair_Isolate_ptr_3e0a, pair_const_String16_041c, pair_const_i32_SmallVector_i32_32,
    pair_const_string_MeasureUnit, pair_const_string_OrderedStats, pair_const_string_PhaseStats,
    pair_const_string_const_string, pair_const_string_d470, pair_const_string_efc8,
    pair_const_string_unique_ptr_Calendar, pair_const_string_vector_Flag_ptr, pair_const_u32_NameMap,
    pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::__vector::vector::{
    PinnedObjects, __Cr_vector_Entry_37bb5, __Cr_vector_unique_ptr_CallFrame_38dbf,
    __Cr_vector_unique_ptr_CallFrame_bff3d, __Cr_vector_unique_ptr_Domain_d7375,
    __Cr_vector_unique_ptr_SearchMatch_c7530, vector_0004, vector_002f, vector_BigO, vector_CustomSpaceIndex,
    vector_FunctionLiteral_ptr, vector_JsType, vector_String16, vector_b750, vector_c41a, vector_db6f,
    vector_unique_ptr_BreakLocation, vector_unique_ptr_CallArgument, vector_unique_ptr_CoverageRange,
    vector_unique_ptr_CustomSpaceBase, vector_unique_ptr_DebugSymbols, vector_unique_ptr_EntryPreview,
    vector_unique_ptr_Evacuator, vector_unique_ptr_FunctionCoverage, vector_unique_ptr_Location,
    vector_unique_ptr_LocationRange, vector_unique_ptr_PositionTickInfo, vector_unique_ptr_ProfileNode,
    vector_unique_ptr_PropertyDescriptor, vector_unique_ptr_PropertyPreview, vector_unique_ptr_RemoteObject,
    vector_unique_ptr_ResolvedBreakpoint, vector_unique_ptr_Scavenger, vector_unique_ptr_Scope,
    vector_unique_ptr_ScriptCoverage, vector_unique_ptr_ScriptPosition, vector_unique_ptr_UpdatingItem,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{map_u32_NameMap, map_u32_WireBytesRef};
use crate::lib::regex::{
    __empty_state_i8, __empty_state_i8_vtable, __loop_i8, __loop_i8_vtable, __node_i8, __node_i8_vtable,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::locdspnm::{LocaleDisplayNames, LocaleDisplayNames_vtable};
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, Locale_vtable};
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumeration_vtable};
use crate::lib::third_party::icu::source::common::unicode::unistr::{UnicodeString, UnicodeString_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::basictz::{BasicTimeZone, BasicTimeZone_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, Calendar_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, Collator_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{DateIntervalFormat, DateIntervalFormat_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::{
    DateTimePatternGenerator, DateTimePatternGenerator_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::{ListFormatter, ListFormatter_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::{NumberingSystem, NumberingSystem_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::{PluralRules, PluralRules_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::{SimpleDateFormat, SimpleDateFormat_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZone_vtable};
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::unordered_map::unordered_map_i32_shared_ptr_InspectedContext;
use crate::lib::unordered_set::unordered_set_Tagged_HeapObject_Hasher;
use crate::opaque::{
    GCEpochTag, __hash_value_type_String16_716b, __hash_value_type_a458, __hash_value_type_c768,
    __hash_value_type_i32_SmallVector_i32_32, __hash_value_type_string_vector_Flag_ptr, __value_type_Isolate_ptr_b0c6,
    __value_type_const_string_MeasureUnit, __value_type_const_string_const_string, __value_type_string_43e6,
    __value_type_string_800c, __value_type_string_OrderedStats, __value_type_string_PhaseStats,
    __value_type_string_unique_ptr_Calendar, __value_type_u32_NameMap,
};
use crate::src::ast::ast::{FunctionLiteral, HoleCheckMode};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::variables::Variable;
use crate::src::base::bounded_page_allocator::{
    BoundedPageAllocator, BoundedPageAllocator_vtable, PageFreeingMode, PageInitializationMode,
};
use crate::src::base::emulated_virtual_address_subspace::{
    EmulatedVirtualAddressSubspace, EmulatedVirtualAddressSubspace_vtable,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::{OS_MemoryMappedFile, OS_MemoryMappedFile_vtable, Thread_Priority};
use crate::src::base::region_allocator::RegionAllocator;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::base::virtual_address_space_page_allocator::{
    VirtualAddressSpacePageAllocator, VirtualAddressSpacePageAllocator_vtable,
};
use crate::src::baseline::baseline_batch_compiler::{
    BaselineBatchCompilerJob, ConcurrentBaselineCompiler, ConcurrentBaselineCompiler_JobDispatcher,
    ConcurrentBaselineCompiler_JobDispatcher_vtable,
};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::bigint::bigint::Platform_Deleter;
use crate::src::bigint::bigint_internal::Storage;
use crate::src::bigint::tostring::RecursionLevel;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_trace::{JsonTraceValue, JsonTraceValue_vtable};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{
    AssemblerBuffer, AssemblerBuffer_vtable, AssemblerOptions, DefaultAssemblerBuffer, DefaultAssemblerBuffer_vtable,
    ExternalAssemblerBufferImpl, ExternalAssemblerBufferImpl_vtable, JumpOptimizationInfo,
};
use crate::src::codegen::compiler::{
    BackgroundCompileTask, BackgroundDeserializeTask, OptimizedCompilationJob, OptimizedCompilationJob_vtable,
    ScriptStreamingData, StressBackgroundCompileThread_SourceStream, StressBackgroundCompileThread_SourceStream_vtable,
    TurbofanCompilationJob, TurbofanCompilationJob_vtable, UnoptimizedCompilationJob, UnoptimizedCompilationJob_vtable,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::{RegisterConfiguration, RegisterConfiguration_vtable};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::code_generator::{CodeGenerator, CodeGenerator_vtable};
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel_Type, CodeAssemblerState,
};
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::{
    CodeAssemblerTurboshaftCompilationJob, CodeAssemblerTurboshaftCompilationJob_vtable, PipelineCompilationJob,
    PipelineCompilationJob_vtable, Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    Pipeline_NewBytecodeHandlerCompilationJob_Lambda, Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda, TurboshaftAssemblerBuiltinCompilationJob,
    TurboshaftAssemblerBuiltinCompilationJob_vtable, WasmTurboshaftWrapperCompilationJob,
    WasmTurboshaftWrapperCompilationJob_vtable,
};
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::{
    TurboshaftCompilationJob, TurboshaftCompilationJob_vtable,
};
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_StatsScope};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{
    LazyCompileDispatcher, LazyCompileDispatcher_JobTask, LazyCompileDispatcher_JobTask_vtable,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutor, OptimizingCompileTaskExecutor_CompileTask,
    OptimizingCompileTaskExecutor_CompileTask_vtable, OptimizingCompileTaskState,
};
use crate::src::debug::debug::{Debug_TemporaryObjectsTracker, Debug_TemporaryObjectsTracker_vtable, DisableBreak};
use crate::src::debug::debug_coverage::Coverage;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{
    PropertyIterator, PropertyIterator_vtable, ScopeIterator, ScopeIterator_vtable, StackTraceIterator,
    StackTraceIterator_vtable,
};
use crate::src::debug::debug_property_iterator::{DebugPropertyIterator, DebugPropertyIterator_vtable};
use crate::src::debug::debug_scope_iterator::{DebugScopeIterator, DebugScopeIterator_vtable};
use crate::src::debug::debug_wasm_objects::{DebugWasmScopeIterator, DebugWasmScopeIterator_vtable};
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::diagnostics::perf_jit::{PerfJitLogger, PerfJitLogger_vtable};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::futex_emulation::{
    AsyncWaiterTimeoutTask, AsyncWaiterTimeoutTask_vtable, FutexWaitListNode, FutexWaitListNode_AsyncState,
    ResolveAsyncWaiterPromisesTask, ResolveAsyncWaiterPromisesTask_vtable,
};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::extensions::cputracemark_extension::{CpuTraceMarkExtension, CpuTraceMarkExtension_vtable};
use crate::src::extensions::externalize_string_extension::{ExternalizeStringExtension, ExternalizeStringExtension_vtable};
use crate::src::extensions::gc_extension::{AsyncGC, AsyncGC_vtable, GCExtension, GCExtension_vtable, GCOptions};
use crate::src::extensions::statistics_extension::{StatisticsExtension, StatisticsExtension_vtable};
use crate::src::extensions::trigger_failure_extension::{TriggerFailureExtension, TriggerFailureExtension_vtable};
use crate::src::handles::global_handles::GlobalHandles_NodeSpace_Node;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesList};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use crate::src::heap::allocation_observer::{AllocationObserver, AllocationObserver_vtable};
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferList, ArrayBufferSweeper, ArrayBufferSweeper_SweepingState,
    ArrayBufferSweeper_SweepingState_SweepingJob, ArrayBufferSweeper_SweepingState_SweepingJob_vtable,
    ArrayBufferSweeper_SweepingType, ArrayBufferSweeper_TreatAllYoungAsPromoted,
};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::base::worklist::{
    Worklist, Worklist_Local, Worklist_Tagged_EphemeronHashTable_128, Worklist_Tagged_JSWeakRef_64,
    Worklist_Tagged_WeakCell_64,
};
use crate::src::heap::code_range::{CodeRange, CodeRange_vtable};
use crate::src::heap::collection_barrier::{
    BackgroundCollectionInterruptTask, BackgroundCollectionInterruptTask_vtable, CollectionBarrier,
};
use crate::src::heap::concurrent_marking::{
    ConcurrentMarking, ConcurrentMarking_JobTaskMajor, ConcurrentMarking_JobTaskMajor_vtable,
    ConcurrentMarking_JobTaskMinor, ConcurrentMarking_JobTaskMinor_vtable, ConcurrentMarking_TaskState,
};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarkingTask, ConcurrentMarkingTask_vtable};
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::{
    GCInvoker_GCInvokerImpl, GCInvoker_GCInvokerImpl_GCTask, GCInvoker_GCInvokerImpl_GCTask_vtable,
};
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing_HeapGrowingImpl;
use crate::src::heap::cppgc_internal::heap_page::BasePage_SlotSetDeleter;
use crate::src::heap::cppgc_internal::heap_space::{
    BaseSpace, BaseSpace_vtable, LargePageSpace, LargePageSpace_vtable, NormalPageSpace, NormalPageSpace_vtable,
};
use crate::src::heap::cppgc_internal::marker::{
    Marker, MarkerBase, MarkerBase_IncrementalMarkingTask, MarkerBase_IncrementalMarkingTask_vtable, MarkerBase_vtable,
    Marker_vtable, WeakCallbackJobTask, WeakCallbackJobTask_vtable,
};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase, MarkingStateBase_vtable};
use crate::src::heap::cppgc_internal::marking_verifier::{VerificationVisitor, VerificationVisitor_vtable};
use crate::src::heap::cppgc_internal::marking_visitor::{ConcurrentMarkingVisitor, ConcurrentMarkingVisitor_vtable};
use crate::src::heap::cppgc_internal::metric_recorder::{MetricRecorder, MetricRecorder_vtable};
use crate::src::heap::cppgc_internal::page_memory::{PageBackend, PageMemoryRegion};
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::{
    ConcurrentSweepTask, ConcurrentSweepTask_vtable, FreeHandlerBase, FreeHandlerBase_vtable, Sweeper_SweeperImpl,
    Sweeper_SweeperImpl_IncrementalSweepTask, Sweeper_SweeperImpl_IncrementalSweepTask_vtable,
    Sweeper_SweepingOnMutatorThreadObserver, Sweeper_SweepingOnMutatorThreadObserver_vtable,
};
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CollectCustomSpaceStatisticsAtLastGCTask_vtable,
    CppHeap_MetricRecorderAdapter, CppHeap_MetricRecorderAdapter_vtable, MinorGCHeapGrowing, MinorGCHeapGrowing_vtable,
    MoveListenerImpl, MoveListenerImpl_vtable, SweepingOnMutatorThreadForGlobalHandlesObserver,
    SweepingOnMutatorThreadForGlobalHandlesObserver_vtable, UnifiedHeapMarker, UnifiedHeapMarker_vtable,
};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::{
    UnifiedHeapVerificationVisitor, UnifiedHeapVerificationVisitor_vtable,
};
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, ConcurrentUnifiedHeapMarkingVisitor_vtable,
};
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::finalization_registry_cleanup_task::{
    FinalizationRegistryCleanupTask, FinalizationRegistryCleanupTask_vtable,
};
use crate::src::heap::free_list::{FreeList, FreeList_SmallBlocksMode};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    ActivateMemoryReducerTask, ActivateMemoryReducerTask_vtable, EmbedderStackStateOrigin, EmbedderStackStateScope,
    HeapObjectsFilter, HeapObjectsFilter_vtable, Heap_AllocationTrackerForDebugging,
    Heap_AllocationTrackerForDebugging_vtable, MemoryPressureInterruptTask, MemoryPressureInterruptTask_vtable,
    StressConcurrentAllocationTask, StressConcurrentAllocationTask_vtable, TaskOnContextDispose,
    TaskOnContextDispose_vtable, UnreachableObjectsFilter, UnreachableObjectsFilter_vtable,
};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::incremental_marking_job::{
    IncrementalMarkingJob, IncrementalMarkingJob_Task, IncrementalMarkingJob_Task_vtable,
};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, CodeLargeObjectSpace_vtable, NewLargeObjectSpace, NewLargeObjectSpace_vtable,
    OldLargeObjectSpace, OldLargeObjectSpace_vtable, SharedLargeObjectSpace, SharedLargeObjectSpace_vtable,
    SharedTrustedLargeObjectSpace, SharedTrustedLargeObjectSpace_vtable, TrustedLargeObjectSpace,
    TrustedLargeObjectSpace_vtable,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{
    AllocatorPolicy, AllocatorPolicy_vtable, PagedSpaceAllocatorPolicy, PagedSpaceAllocatorPolicy_vtable,
};
use crate::src::heap::mark_compact::{
    Evacuator, MainMarkingVisitor, MainMarkingVisitor_vtable, MarkCompactCollector, PageEvacuationJob,
    PageEvacuationJob_vtable, ParallelClearingJob, ParallelClearingJob_vtable, ParallelItem, PointersUpdatingJob,
    PointersUpdatingJob_vtable, RememberedSetUpdatingItem, RememberedSetUpdatingItem_vtable, UpdatingItem,
    UpdatingItem_vtable,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_balancer::{HeartbeatTask, HeartbeatTask_vtable, MemoryBalancer};
use crate::src::heap::memory_measurement::MemoryMeasurement;
use crate::src::heap::memory_pool::{
    MemoryPool, MemoryPool_Config, MemoryPool_ReleasePooledChunksTask, MemoryPool_ReleasePooledChunksTask_vtable,
};
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, LimitBasedMemoryReducer_TimerTask, LimitBasedMemoryReducer_TimerTask_vtable,
    LimitBasedMemoryReducer_vtable, MemoryReducer, MemoryReducerBase, MemoryReducerBase_vtable,
    MemoryReducer_TimerTask, MemoryReducer_TimerTask_vtable, MemoryReducer_vtable,
};
use crate::src::heap::minor_gc_job::{MinorGCJob, MinorGCJob_Task, MinorGCJob_Task_vtable};
use crate::src::heap::minor_mark_sweep::{MinorMarkSweepCollector, YoungGenerationRememberedSetsMarkingWorklist};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, PagedNewSpace_vtable, SemiSpaceNewSpace, SemiSpaceNewSpace_vtable};
use crate::src::heap::object_stats::ObjectStats;
use crate::src::heap::paged_spaces::{
    CodeSpace, CodeSpace_vtable, OldSpace, OldSpace_vtable, SharedSpace, SharedSpace_vtable, SharedTrustedSpace,
    SharedTrustedSpace_vtable, StickySpace, StickySpace_vtable, TrustedSpace, TrustedSpace_vtable,
};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, SharedReadOnlySpace, SharedReadOnlySpace_vtable};
use crate::src::heap::safepoint::{
    GlobalSafepoint, GlobalSafepointInterruptTask, GlobalSafepointInterruptTask_vtable, IsolateSafepoint,
    SafepointKind, SafepointScope,
};
use crate::src::heap::scavenger::{
    Scavenger, ScavengerCollector, ScavengerCollector_QuarantinedPageSweeper,
    ScavengerCollector_QuarantinedPageSweeper_JobTask, ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable,
    ScavengerJobTask, ScavengerJobTask_vtable, Scavenger_ScavengedObjectListEntry,
};
use crate::src::heap::slot_set::{TypedSlots, TypedSlots_vtable};
use crate::src::heap::spaces::{ObjectIterator, ObjectIterator_vtable, Space, Space_vtable};
use crate::src::heap::sweeper::{
    Sweeper, Sweeper_MajorSweeperJob, Sweeper_MajorSweeperJob_vtable, Sweeper_MinorSweeperJob,
    Sweeper_MinorSweeperJob_vtable,
};
use crate::src::heap::traced_handles_marking_visitor::{
    ConservativeTracedHandlesMarkingVisitor, ConservativeTracedHandlesMarkingVisitor_vtable,
};
use crate::src::heap::weak_object_worklists::{WeakObjects, WeakObjects_Local};
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitor, YoungGenerationMarkingVisitor_vtable,
};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::inspector::injected_script::InjectedScript_ProtocolPromiseHandler;
use crate::src::inspector::inspected_context::{
    InspectedContext, InspectedContext_ContextCollectedCallbacks, InspectedContext_ContextCollectedCallbacks_vtable,
    InspectedContext_WeakCallbackData,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    EmptyStringBuffer, EmptyStringBuffer_vtable, StringBuffer16, StringBuffer16_vtable, StringBuffer8,
    StringBuffer8_vtable,
};
use crate::src::inspector::v8_console::V8Console_CommandLineAPIScope;
use crate::src::inspector::v8_console_agent_impl::{V8ConsoleAgentImpl, V8ConsoleAgentImpl_vtable};
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{V8Debugger, V8Debugger_vtable, WrapOptions};
use crate::src::inspector::v8_debugger_agent_impl::{
    DisassemblyCollectorImpl, V8DebuggerAgentImpl, V8DebuggerAgentImpl_vtable,
};
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    HeapSnapshotProgress, HeapSnapshotProgress_vtable, InspectableHeapObject, InspectableHeapObject_vtable,
    V8HeapProfilerAgentImpl, V8HeapProfilerAgentImpl_AsyncCallbacks, V8HeapProfilerAgentImpl_GCTask,
    V8HeapProfilerAgentImpl_GCTask_vtable, V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions,
    V8HeapProfilerAgentImpl_HeapSnapshotTask, V8HeapProfilerAgentImpl_HeapSnapshotTask_vtable,
    V8HeapProfilerAgentImpl_vtable,
};
use crate::src::inspector::v8_inspector_impl::{
    V8InspectorImpl, V8InspectorImpl_EvaluateScope_CancelToken, V8InspectorImpl_EvaluateScope_TerminateTask,
    V8InspectorImpl_EvaluateScope_TerminateTask_vtable,
};
use crate::src::inspector::v8_inspector_session_impl::{V8InspectorSessionImpl, V8InspectorSessionImpl_vtable};
use crate::src::inspector::v8_profiler_agent_impl::{V8ProfilerAgentImpl, V8ProfilerAgentImpl_vtable};
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_runtime_agent_impl::{V8RuntimeAgentImpl, V8RuntimeAgentImpl_vtable};
use crate::src::inspector::v8_schema_agent_impl::{V8SchemaAgentImpl, V8SchemaAgentImpl_vtable};
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl, V8StackTraceImpl_vtable};
use crate::src::inspector::value_mirror::{
    BigIntMirror, BigIntMirror_vtable, FunctionMirror, FunctionMirror_vtable, LocationMirror, LocationMirror_vtable,
    NumberMirror, NumberMirror_vtable, ObjectMirror, ObjectMirror_vtable, PrimitiveValueMirror,
    PrimitiveValueMirror_vtable, SymbolMirror, SymbolMirror_vtable, ValueMirror, ValueMirror_vtable,
};
use crate::src::interpreter::bytecode_generator::PrototypeAssignments;
use crate::src::interpreter::interpreter::{
    BytecodeHandlerData, InterpreterCompilationJob, InterpreterCompilationJob_vtable,
};
use crate::src::libplatform::default_job::{
    DefaultJobHandle, DefaultJobHandle_vtable, DefaultJobState, DefaultJobWorker, DefaultJobWorker_vtable,
};
use crate::src::libplatform::default_platform::{DefaultPlatform, DefaultPlatform_vtable};
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunner_WorkerThread,
    DefaultWorkerThreadsTaskRunner_WorkerThread_vtable,
};
use crate::src::libsampler::sampler::{Sampler, Sampler_vtable};
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::log::{
    CodeEventLogger_NameBuffer, JitLogger, JitLogger_vtable, LowLevelLogger, LowLevelLogger_vtable, PerfBasicLogger,
    PerfBasicLogger_vtable, Profiler, Profiler_vtable, SamplingThread, SamplingThread_vtable, Ticker, Ticker_vtable,
    V8FileLogger,
};
use crate::src::logging::log_file::{LogFile, LogFile_MessageBuilder};
use crate::src::logging::metrics::{
    Recorder_DelayedEventBase, Recorder_DelayedEventBase_vtable, Recorder_Task, Recorder_Task_vtable,
};
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_concurrent_dispatcher::{
    MaglevCompilationJob, MaglevCompilationJob_vtable, MaglevConcurrentDispatcher_JobTask,
    MaglevConcurrentDispatcher_JobTask_vtable,
};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_printer::MaglevPrintingVisitor;
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspects_Deleter};
use crate::src::maglev::maglev_pipeline_statistics::MaglevPipelineStatistics;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::js_display_names::{DisplayNamesInternal, DisplayNamesInternal_vtable};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_plural_rules_internal::{
    ICU4CPluralRulesBackend, ICU4CPluralRulesBackend_vtable, PluralRulesInternal, PluralRulesInternal_vtable,
};
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::string::String_;
use crate::src::objects::string_forwarding_table::{
    StringForwardingTable, StringForwardingTable_Block, StringForwardingTable_BlockVector,
};
use crate::src::objects::string_table::{StringTable, StringTable_Data};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ConsumedPreparseData_vtable};
use crate::src::parsing::preparse_data_impl::{
    OnHeapConsumedPreparseData, OnHeapConsumedPreparseData_vtable, ZoneConsumedPreparseData,
    ZoneConsumedPreparseData_vtable, ZonePreparseData,
};
use crate::src::parsing::scanner::{Utf16CharacterStream, Utf16CharacterStream_vtable};
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::cpu_profiler::{
    CpuProfiler, ProfilerCodeObserver, ProfilerCodeObserver_vtable, ProfilerEventsProcessor,
    ProfilerEventsProcessor_vtable, ProfilingScope,
};
use crate::src::profiler::heap_profiler::{
    HeapProfiler, HeapProfilerNativeMoveListener, HeapProfilerNativeMoveListener_vtable, HeapProfiler_vtable,
};
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntriesAllocator, HeapEntriesAllocator_vtable, HeapObjectsMap, HeapSnapshot,
};
use crate::src::profiler::profile_generator::{
    CodeEntry_RareData, CpuProfile, CpuProfileMaxSamplesCallbackTask, CpuProfileMaxSamplesCallbackTask_vtable,
    CpuProfilesCollection, InstructionStreamMap, SourcePositionTable,
};
use crate::src::profiler::profiler_listener::{ProfilerListener, ProfilerListener_vtable};
use crate::src::profiler::sampling_heap_profiler::{
    SamplingHeapProfiler, SamplingHeapProfiler_AllocationNode, SamplingHeapProfiler_Sample,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tracing_cpu_profiler::{
    RunInterruptsTask, RunInterruptsTask_vtable, TracingCpuProfilerImpl, TracingCpuProfilerImpl_vtable,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, RegExpMacroAssembler_vtable};
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::snapshot::serializer::{CodeAddressMap, CodeAddressMap_vtable};
use crate::src::tasks::cancelable_task::{
    CancelableIdleTask, CancelableIdleTask_vtable, CancelableTask, CancelableTaskManager, CancelableTask_vtable,
};
use crate::src::tasks::task_utils::{
    CancelableFuncTask, CancelableFuncTask_vtable, CancelableIdleFuncTask, CancelableIdleFuncTask_vtable,
};
use crate::src::tracing::traced_value::{TracedValue, TracedValue_vtable};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::identity_map::{CanonicalHandlesMap_vtable, internal_IdentityMap_77165};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder;
use crate::src::wasm::compilation_environment::{
    CompilationEventCallback, CompilationEventCallback_vtable, CompilationState,
};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::function_compiler::AssumptionsJournal;
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, AsyncCompileJob_CompilationStateCallback, AsyncCompileJob_CompilationStateCallback_vtable,
    AsyncCompileJob_CompileStep, AsyncCompileJob_CompileStep_vtable, AsyncCompileJob_CompileTask,
    AsyncCompileJob_CompileTask_vtable, AsyncStreamingProcessor, AsyncStreamingProcessor_vtable, BackgroundCompileJob,
    BackgroundCompileJob_vtable, CompilationPhase, CompilationUnitBuilder, CompilationUnitQueues_QueueImpl,
    TriggerCodeCachingAfterTimeoutTask, TriggerCodeCachingAfterTimeoutTask_vtable, ValidateFunctionsStreamingJob,
    ValidateFunctionsStreamingJobData_Unit, ValidateFunctionsStreamingJob_vtable,
};
use crate::src::wasm::module_decoder::{DecodedNameSection, ValidateFunctionsTask, ValidateFunctionsTask_vtable};
use crate::src::wasm::module_decoder_impl::{ModuleDecoderImpl, ModuleDecoderImpl_vtable};
use crate::src::wasm::module_instantiate::{WrapperCompilationInfo, WriteOutPGOTask, WriteOutPGOTask_vtable};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::streaming_decoder::{
    CallMoreFunctionsCanBeSerializedCallback, CallMoreFunctionsCanBeSerializedCallback_vtable, StreamingDecoder,
    StreamingDecoder_DecodeFunctionBody, StreamingDecoder_DecodeFunctionBody_vtable,
    StreamingDecoder_DecodeFunctionLength, StreamingDecoder_DecodeFunctionLength_vtable,
    StreamingDecoder_DecodeNumberOfFunctions, StreamingDecoder_DecodeNumberOfFunctions_vtable,
    StreamingDecoder_DecodeSectionID, StreamingDecoder_DecodeSectionID_vtable, StreamingDecoder_DecodeSectionLength,
    StreamingDecoder_DecodeSectionLength_vtable, StreamingDecoder_DecodeSectionPayload,
    StreamingDecoder_DecodeSectionPayload_vtable, StreamingDecoder_DecodingState,
    StreamingDecoder_DecodingState_vtable, StreamingDecoder_SectionBuffer, StreamingDecoder_vtable, StreamingProcessor,
    StreamingProcessor_vtable,
};
use crate::src::wasm::value_type::{CanonicalSig, ValueType};
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfo, DebugInfoImpl, DebugSideTable, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_deopt_data::{LiftoffFrameDescriptionForDeopt, WasmDeoptEntry};
use crate::src::wasm::wasm_disassembler_impl::{OffsetsProvider, OffsetsProvider_vtable};
use crate::src::wasm::wasm_engine::{
    ClearWeakScriptHandleTask, ClearWeakScriptHandleTask_vtable, CompilationResultResolver,
    InstantiationResultResolver, InstantiationResultResolver_vtable, WasmEngine_CurrentGCInfo, WasmEngine_IsolateInfo,
    WasmEngine_LogCodesTask, WasmEngine_LogCodesTask_vtable, WasmEngine_NativeModuleInfo, WasmGCForegroundTask,
    WasmGCForegroundTask_vtable,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncCompilationResolver_vtable, InstantiateBytesResultResolver,
    InstantiateBytesResultResolver_vtable, WasmModuleCompilation_Impl, WasmStreaming_WasmStreamingImpl,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, WasmExport, WasmModule};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_serialization::{
    DeserializationQueue, DeserializeCodeTask, DeserializeCodeTask_vtable, NativeModuleDeserializer,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_379b;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_edcb;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, DomainDispatcher_vtable, Notification,
    Notification_vtable, ProtocolError, ProtocolError_vtable, Response, Response_vtable,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandler_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeferredMessage, DeferredMessage_vtable, IncomingDeferredMessage, IncomingDeferredMessage_vtable,
    OutgoingDeferredMessage, OutgoingDeferredMessage_vtable,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{
    PreSerialized, PreSerialized_vtable, Serializable, Serializable_vtable,
};

impl __Cr_default_delete_b7b17<BasicTimeZone> {
    #[inline]
    pub unsafe fn call_BasicTimeZone_ptr(self, __ptr: *const BasicTimeZone) {
        if !(__ptr as *mut BasicTimeZone).is_null() {
            ((**(__ptr as *const *const BasicTimeZone_vtable)).delete)(__ptr as *mut BasicTimeZone);
        }
    }
}

impl __Cr_default_delete_b7b17<RegisterConfiguration> {
    #[inline]
    pub unsafe fn __Cr_call_RegisterConfiguration_ptr_const_5bbe6(self, __ptr: *const RegisterConfiguration) {
        if !(__ptr as *mut RegisterConfiguration).is_null() {
            ((**(__ptr as *const *const RegisterConfiguration_vtable)).delete)(__ptr as *mut RegisterConfiguration);
        }
    }
}

impl __Cr_default_delete_b7b17<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call_CustomSpaceBase_ptr(self, __ptr: *mut CustomSpaceBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Heap> {
    #[inline]
    pub unsafe fn __Cr_call_Heap_ptr_const_2b9bb(self, __ptr: *mut Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Heap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Visitor> {
    #[inline]
    pub unsafe fn call_Visitor_ptr(self, __ptr: *mut Visitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Visitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call_ConcurrentMarkingTask_ptr(self, __ptr: *mut ConcurrentMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call_ConcurrentSweepTask_ptr(self, __ptr: *mut ConcurrentSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentSweepTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FreeHandlerBase> {
    #[inline]
    pub unsafe fn call_FreeHandlerBase_ptr(self, __ptr: *mut FreeHandlerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FreeHandlerBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<VerificationVisitor> {
    #[inline]
    pub unsafe fn call_VerificationVisitor_ptr(self, __ptr: *mut VerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VerificationVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BaseSpace> {
    #[inline]
    pub unsafe fn call_BaseSpace_ptr(self, __ptr: *mut BaseSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BaseSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ClassNameAsHeapObjectNameScope> {
    #[inline]
    pub unsafe fn call_ClassNameAsHeapObjectNameScope_ptr(self, __ptr: *mut ClassNameAsHeapObjectNameScope) {
        if !__ptr.is_null() {
            ClassNameAsHeapObjectNameScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CompactionWorklists> {
    #[inline]
    pub unsafe fn call_CompactionWorklists_ptr(self, __ptr: *mut CompactionWorklists) {
        if !__ptr.is_null() {
            CompactionWorklists::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call_ConcurrentMarkingVisitor_ptr(self, __ptr: *mut ConcurrentMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GCInvoker_GCInvokerImpl_GCTask> {
    #[inline]
    pub unsafe fn __Cr_call_GCTask_ptr_const_e7444(self, __ptr: *mut GCInvoker_GCInvokerImpl_GCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCInvoker_GCInvokerImpl_GCTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GCInvoker_GCInvokerImpl> {
    #[inline]
    pub unsafe fn call_GCInvokerImpl_ptr(self, __ptr: *mut GCInvoker_GCInvokerImpl) {
        if !__ptr.is_null() {
            GCInvoker_GCInvokerImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::src::heap::cppgc_internal::heap::Heap> {
    #[inline]
    pub unsafe fn __Cr_call_Heap_ptr_const_903a1(self, __ptr: *mut crate::src::heap::cppgc_internal::heap::Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::heap::cppgc_internal::heap::Heap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapGrowing_HeapGrowingImpl> {
    #[inline]
    pub unsafe fn call_HeapGrowingImpl_ptr(self, __ptr: *mut HeapGrowing_HeapGrowingImpl) {
        if !__ptr.is_null() {
            HeapGrowing_HeapGrowingImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LargePageSpace> {
    #[inline]
    pub unsafe fn call_LargePageSpace_ptr(self, __ptr: *mut LargePageSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LargePageSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Marker> {
    #[inline]
    pub unsafe fn call_Marker_ptr(self, __ptr: *mut Marker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Marker_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkerBase_IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call_IncrementalMarkingTask_ptr(self, __ptr: *mut MarkerBase_IncrementalMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkerBase_IncrementalMarkingTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkerBase> {
    #[inline]
    pub unsafe fn call_MarkerBase_ptr(self, __ptr: *mut MarkerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkerBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkingStateBase> {
    #[inline]
    pub unsafe fn call_MarkingStateBase_ptr(self, __ptr: *mut MarkingStateBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkingStateBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MetricRecorder> {
    #[inline]
    pub unsafe fn call_MetricRecorder_ptr(self, __ptr: *mut MetricRecorder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MetricRecorder_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NormalPageSpace> {
    #[inline]
    pub unsafe fn call_NormalPageSpace_ptr(self, __ptr: *mut NormalPageSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NormalPageSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PageBackend> {
    #[inline]
    pub unsafe fn call_PageBackend_ptr(self, __ptr: *mut PageBackend) {
        if !__ptr.is_null() {
            PageBackend::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PageMemoryRegion> {
    #[inline]
    pub unsafe fn call_PageMemoryRegion_ptr(self, __ptr: *mut PageMemoryRegion) {
        if !__ptr.is_null() {
            PageMemoryRegion::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PreFinalizerHandler> {
    #[inline]
    pub unsafe fn call_PreFinalizerHandler_ptr(self, __ptr: *mut PreFinalizerHandler) {
        if !__ptr.is_null() {
            PreFinalizerHandler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StatsCollector> {
    #[inline]
    pub unsafe fn call_StatsCollector_ptr(self, __ptr: *mut StatsCollector) {
        if !__ptr.is_null() {
            StatsCollector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper_SweeperImpl_IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call_IncrementalSweepTask_ptr(self, __ptr: *mut Sweeper_SweeperImpl_IncrementalSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Sweeper_SweeperImpl_IncrementalSweepTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper_SweeperImpl> {
    #[inline]
    pub unsafe fn call_SweeperImpl_ptr(self, __ptr: *mut Sweeper_SweeperImpl) {
        if !__ptr.is_null() {
            Sweeper_SweeperImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper_SweepingOnMutatorThreadObserver> {
    #[inline]
    pub unsafe fn call_SweepingOnMutatorThreadObserver_ptr(self, __ptr: *mut Sweeper_SweepingOnMutatorThreadObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Sweeper_SweepingOnMutatorThreadObserver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call_WeakCallbackJobTask_ptr(self, __ptr: *mut WeakCallbackJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeakCallbackJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Stack> {
    #[inline]
    pub unsafe fn call_Stack_ptr(self, __ptr: *mut Stack) {
        if !__ptr.is_null() {
            Stack::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Local {
    #[inline]
    pub unsafe fn __Cr_call_Local_ptr_const_fd71a(self, __ptr: *mut Worklist_Local<*mut *const rt::c_void, 256>) {
        if !__ptr.is_null() {
            Worklist_Local::<*mut *const rt::c_void, 256>::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BreakIterator> {
    #[inline]
    pub unsafe fn call_BreakIterator_ptr(self, __ptr: *mut BreakIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Calendar> {
    #[inline]
    pub unsafe fn call_Calendar_ptr(self, __ptr: *mut Calendar) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Calendar_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Collator> {
    #[inline]
    pub unsafe fn call_Collator_ptr(self, __ptr: *mut Collator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Collator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DateIntervalFormat> {
    #[inline]
    pub unsafe fn call_DateIntervalFormat_ptr(self, __ptr: *mut DateIntervalFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DateIntervalFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DateTimePatternGenerator> {
    #[inline]
    pub unsafe fn call_DateTimePatternGenerator_ptr(self, __ptr: *mut DateTimePatternGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DateTimePatternGenerator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ListFormatter> {
    #[inline]
    pub unsafe fn call_ListFormatter_ptr(self, __ptr: *mut ListFormatter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListFormatter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Locale> {
    #[inline]
    pub unsafe fn call_Locale_ptr(self, __ptr: *mut Locale) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Locale_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LocaleDisplayNames> {
    #[inline]
    pub unsafe fn call_LocaleDisplayNames_ptr(self, __ptr: *mut LocaleDisplayNames) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocaleDisplayNames_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NumberingSystem> {
    #[inline]
    pub unsafe fn call_NumberingSystem_ptr(self, __ptr: *mut NumberingSystem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NumberingSystem_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PluralRules> {
    #[inline]
    pub unsafe fn call_PluralRules_ptr(self, __ptr: *mut PluralRules) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PluralRules_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SimpleDateFormat> {
    #[inline]
    pub unsafe fn call_SimpleDateFormat_ptr(self, __ptr: *mut SimpleDateFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SimpleDateFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringEnumeration> {
    #[inline]
    pub unsafe fn call_StringEnumeration_ptr(self, __ptr: *mut StringEnumeration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringEnumeration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TimeZone> {
    #[inline]
    pub unsafe fn call_TimeZone_ptr(self, __ptr: *mut TimeZone) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TimeZone_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnicodeString> {
    #[inline]
    pub unsafe fn call_UnicodeString_ptr(self, __ptr: *mut UnicodeString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnicodeString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<__empty_state_i8> {
    #[inline]
    pub unsafe fn call___empty_state_i8_ptr(self, __ptr: *mut __empty_state_i8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const __empty_state_i8_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<__loop_i8> {
    #[inline]
    pub unsafe fn call___loop_i8_ptr(self, __ptr: *mut __loop_i8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const __loop_i8_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<__node_i8> {
    #[inline]
    pub unsafe fn call___node_i8_ptr(self, __ptr: *mut __node_i8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const __node_i8_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<__thread_struct> {
    #[inline]
    pub unsafe fn call___thread_struct_ptr(self, __ptr: *mut __thread_struct) {
        if !__ptr.is_null() {
            __Cr_dtor_2cf9a(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<map_u32_NameMap> {
    #[inline]
    pub unsafe fn call_map_u32_NameMap_ptr(self, __ptr: *mut map_u32_NameMap) {
        if !__ptr.is_null() {
            map_u32_NameMap::__Cr_dtor_c2830(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<map_u32_WireBytesRef> {
    #[inline]
    pub unsafe fn call_map_u32_WireBytesRef_ptr(self, __ptr: *mut map_u32_WireBytesRef) {
        if !__ptr.is_null() {
            map_u32_WireBytesRef::__Cr_dtor_d26fd(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ostream> {
    #[inline]
    pub unsafe fn call_ostream_ptr(self, __ptr: *mut ostream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ostream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<unordered_map_i32_shared_ptr_InspectedContext> {
    #[inline]
    pub unsafe fn call_unordered_map_i32_shared_ptr_InspectedContext_ptr(
        self,
        __ptr: *mut unordered_map_i32_shared_ptr_InspectedContext,
    ) {
        if !__ptr.is_null() {
            unordered_map_i32_shared_ptr_InspectedContext::__Cr_dtor_30203(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<unordered_set_Tagged_HeapObject_Hasher> {
    #[inline]
    pub unsafe fn call_unordered_set_Tagged_HeapObject_Hasher_ptr(
        self,
        __ptr: *mut unordered_set_Tagged_HeapObject_Hasher,
    ) {
        if !__ptr.is_null() {
            unordered_set_Tagged_HeapObject_Hasher::__Cr_dtor_eee2f(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_BreakLocation> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_BreakLocation_ptr(self, __ptr: *mut vector_unique_ptr_BreakLocation) {
        if !__ptr.is_null() {
            vector_unique_ptr_BreakLocation::__Cr_dtor_1e16d(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<__Cr_vector_unique_ptr_CallFrame_38dbf> {
    #[inline]
    pub unsafe fn __Cr_call_vector_unique_ptr_CallFrame_ptr_const_a6cc2(
        self,
        __ptr: *mut __Cr_vector_unique_ptr_CallFrame_38dbf,
    ) {
        if !__ptr.is_null() {
            __Cr_vector_unique_ptr_CallFrame_38dbf::__Cr_dtor_5fd1a(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_DebugSymbols> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_DebugSymbols_ptr(self, __ptr: *mut vector_unique_ptr_DebugSymbols) {
        if !__ptr.is_null() {
            vector_unique_ptr_DebugSymbols::__Cr_dtor_d1207(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_Location> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_Location_ptr(self, __ptr: *mut vector_unique_ptr_Location) {
        if !__ptr.is_null() {
            vector_unique_ptr_Location::__Cr_dtor_0827e(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_LocationRange> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_LocationRange_ptr(self, __ptr: *mut vector_unique_ptr_LocationRange) {
        if !__ptr.is_null() {
            vector_unique_ptr_LocationRange::__Cr_dtor_46231(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_ResolvedBreakpoint_ptr(
        self,
        __ptr: *mut vector_unique_ptr_ResolvedBreakpoint,
    ) {
        if !__ptr.is_null() {
            vector_unique_ptr_ResolvedBreakpoint::__Cr_dtor_ff90c(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_Scope> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_Scope_ptr(self, __ptr: *mut vector_unique_ptr_Scope) {
        if !__ptr.is_null() {
            vector_unique_ptr_Scope::__Cr_dtor_3f2a6(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_ScriptPosition> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_ScriptPosition_ptr(self, __ptr: *mut vector_unique_ptr_ScriptPosition) {
        if !__ptr.is_null() {
            vector_unique_ptr_ScriptPosition::__Cr_dtor_4e535(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<__Cr_vector_unique_ptr_SearchMatch_c7530> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_SearchMatch_ptr(self, __ptr: *mut __Cr_vector_unique_ptr_SearchMatch_c7530) {
        if !__ptr.is_null() {
            __Cr_vector_unique_ptr_SearchMatch_c7530::__Cr_dtor_22b17(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_002f> {
    #[inline]
    pub unsafe fn call_vector_002f_ptr(self, __ptr: *mut vector_002f) {
        if !__ptr.is_null() {
            vector_002f::__Cr_dtor_bc074(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_c41a> {
    #[inline]
    pub unsafe fn call_vector_c41a_ptr(self, __ptr: *mut vector_c41a) {
        if !__ptr.is_null() {
            vector_c41a::__Cr_dtor_9bca6(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_CoverageRange> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_CoverageRange_ptr(self, __ptr: *mut vector_unique_ptr_CoverageRange) {
        if !__ptr.is_null() {
            vector_unique_ptr_CoverageRange::__Cr_dtor_53e9e(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_FunctionCoverage> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_FunctionCoverage_ptr(self, __ptr: *mut vector_unique_ptr_FunctionCoverage) {
        if !__ptr.is_null() {
            vector_unique_ptr_FunctionCoverage::__Cr_dtor_b9a05(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_PositionTickInfo> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_PositionTickInfo_ptr(self, __ptr: *mut vector_unique_ptr_PositionTickInfo) {
        if !__ptr.is_null() {
            vector_unique_ptr_PositionTickInfo::__Cr_dtor_ac488(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_ProfileNode> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_ProfileNode_ptr(self, __ptr: *mut vector_unique_ptr_ProfileNode) {
        if !__ptr.is_null() {
            vector_unique_ptr_ProfileNode::__Cr_dtor_27b18(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_ScriptCoverage> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_ScriptCoverage_ptr(self, __ptr: *mut vector_unique_ptr_ScriptCoverage) {
        if !__ptr.is_null() {
            vector_unique_ptr_ScriptCoverage::__Cr_dtor_7d8fd(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_CallArgument> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_CallArgument_ptr(self, __ptr: *mut vector_unique_ptr_CallArgument) {
        if !__ptr.is_null() {
            vector_unique_ptr_CallArgument::__Cr_dtor_85737(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<__Cr_vector_unique_ptr_CallFrame_bff3d> {
    #[inline]
    pub unsafe fn __Cr_call_vector_unique_ptr_CallFrame_ptr_const_f7dc3(
        self,
        __ptr: *mut __Cr_vector_unique_ptr_CallFrame_bff3d,
    ) {
        if !__ptr.is_null() {
            __Cr_vector_unique_ptr_CallFrame_bff3d::__Cr_dtor_5e5a3(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_EntryPreview> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_EntryPreview_ptr(self, __ptr: *mut vector_unique_ptr_EntryPreview) {
        if !__ptr.is_null() {
            vector_unique_ptr_EntryPreview::__Cr_dtor_1ff82(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_db6f> {
    #[inline]
    pub unsafe fn call_vector_db6f_ptr(self, __ptr: *mut vector_db6f) {
        if !__ptr.is_null() {
            vector_db6f::__Cr_dtor_0948b(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_0004> {
    #[inline]
    pub unsafe fn call_vector_0004_ptr(self, __ptr: *mut vector_0004) {
        if !__ptr.is_null() {
            vector_0004::__Cr_dtor_539ce(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_PropertyDescriptor> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_PropertyDescriptor_ptr(
        self,
        __ptr: *mut vector_unique_ptr_PropertyDescriptor,
    ) {
        if !__ptr.is_null() {
            vector_unique_ptr_PropertyDescriptor::__Cr_dtor_5be8e(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_PropertyPreview> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_PropertyPreview_ptr(self, __ptr: *mut vector_unique_ptr_PropertyPreview) {
        if !__ptr.is_null() {
            vector_unique_ptr_PropertyPreview::__Cr_dtor_22c9c(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_unique_ptr_RemoteObject> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_RemoteObject_ptr(self, __ptr: *mut vector_unique_ptr_RemoteObject) {
        if !__ptr.is_null() {
            vector_unique_ptr_RemoteObject::__Cr_dtor_329a5(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<__Cr_vector_unique_ptr_Domain_d7375> {
    #[inline]
    pub unsafe fn call_vector_unique_ptr_Domain_ptr(self, __ptr: *mut __Cr_vector_unique_ptr_Domain_d7375) {
        if !__ptr.is_null() {
            __Cr_vector_unique_ptr_Domain_d7375::__Cr_dtor_c4c03(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<vector_String16> {
    #[inline]
    pub unsafe fn call_vector_String16_ptr(self, __ptr: *mut vector_String16) {
        if !__ptr.is_null() {
            vector_String16::__Cr_dtor_2ee67(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Duration> {
    #[inline]
    pub unsafe fn call_Duration_ptr(self, __ptr: *mut Duration) {
        if !__ptr.is_null() {
            Duration::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Instant> {
    #[inline]
    pub unsafe fn call_Instant_ptr(self, __ptr: *mut Instant) {
        if !__ptr.is_null() {
            Instant::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ParsedDate> {
    #[inline]
    pub unsafe fn call_ParsedDate_ptr(self, __ptr: *mut ParsedDate) {
        if !__ptr.is_null() {
            ParsedDate::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ParsedDateTime> {
    #[inline]
    pub unsafe fn call_ParsedDateTime_ptr(self, __ptr: *mut ParsedDateTime) {
        if !__ptr.is_null() {
            ParsedDateTime::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ParsedZonedDateTime> {
    #[inline]
    pub unsafe fn call_ParsedZonedDateTime_ptr(self, __ptr: *mut ParsedZonedDateTime) {
        if !__ptr.is_null() {
            ParsedZonedDateTime::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PlainDate> {
    #[inline]
    pub unsafe fn call_PlainDate_ptr(self, __ptr: *mut PlainDate) {
        if !__ptr.is_null() {
            PlainDate::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PlainDateTime> {
    #[inline]
    pub unsafe fn call_PlainDateTime_ptr(self, __ptr: *mut PlainDateTime) {
        if !__ptr.is_null() {
            PlainDateTime::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PlainMonthDay> {
    #[inline]
    pub unsafe fn call_PlainMonthDay_ptr(self, __ptr: *mut PlainMonthDay) {
        if !__ptr.is_null() {
            PlainMonthDay::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PlainTime> {
    #[inline]
    pub unsafe fn call_PlainTime_ptr(self, __ptr: *mut PlainTime) {
        if !__ptr.is_null() {
            PlainTime::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PlainYearMonth> {
    #[inline]
    pub unsafe fn call_PlainYearMonth_ptr(self, __ptr: *mut PlainYearMonth) {
        if !__ptr.is_null() {
            PlainYearMonth::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Provider> {
    #[inline]
    pub unsafe fn call_Provider_ptr(self, __ptr: *mut Provider) {
        if !__ptr.is_null() {
            Provider::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ZonedDateTime> {
    #[inline]
    pub unsafe fn call_ZonedDateTime_ptr(self, __ptr: *mut ZonedDateTime) {
        if !__ptr.is_null() {
            ZonedDateTime::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AllocationProfile> {
    #[inline]
    pub unsafe fn call_AllocationProfile_ptr(self, __ptr: *mut AllocationProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationProfile_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ArrayBuffer_Allocator> {
    #[inline]
    pub unsafe fn call_Allocator_ptr(self, __ptr: *mut ArrayBuffer_Allocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ArrayBuffer_Allocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call_ConvertableToTraceFormat_ptr(self, __ptr: *mut ConvertableToTraceFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConvertableToTraceFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CppHeap> {
    #[inline]
    pub unsafe fn __Cr_call_CppHeap_ptr_const_b7889(self, __ptr: *mut CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppHeap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call_CustomSpaceStatisticsReceiver_ptr(self, __ptr: *mut CustomSpaceStatisticsReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceStatisticsReceiver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call_DiscardedSamplesDelegate_ptr(self, __ptr: *mut DiscardedSamplesDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegate_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EmbedderGraph_Node> {
    #[inline]
    pub unsafe fn call_Node_ptr(self, __ptr: *mut EmbedderGraph_Node) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraph_Node_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Extension> {
    #[inline]
    pub unsafe fn call_Extension_ptr(self, __ptr: *mut Extension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Extension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Global<Script>> {
    #[inline]
    pub unsafe fn call_Global_Script_ptr(self, __ptr: *mut Global<Script>) {
        if !__ptr.is_null() {
            Global::<Script>::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<IdleTask> {
    #[inline]
    pub unsafe fn call_IdleTask_ptr(self, __ptr: *mut IdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdleTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<JobHandle> {
    #[inline]
    pub unsafe fn call_JobHandle_ptr(self, __ptr: *mut JobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobHandle_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<JobTask> {
    #[inline]
    pub unsafe fn __Cr_call_JobTask_ptr_const_a0adf(self, __ptr: *mut JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn __Cr_call_MeasureMemoryDelegate_ptr_const_3ab09(self, __ptr: *mut MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MeasureMemoryDelegate_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PageAllocator> {
    #[inline]
    pub unsafe fn __Cr_call_PageAllocator_ptr_const_cba99(self, __ptr: *mut PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Platform> {
    #[inline]
    pub unsafe fn __Cr_call_Platform_ptr_const_acc9e(self, __ptr: *mut Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Platform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PropertyDescriptor> {
    #[inline]
    pub unsafe fn __Cr_call_PropertyDescriptor_ptr_const_6e225(self, __ptr: *mut PropertyDescriptor) {
        if !__ptr.is_null() {
            PropertyDescriptor::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call_ScopedBlockingCall_ptr(self, __ptr: *mut ScopedBlockingCall) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBlockingCall_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call_ScopedBoostablePriority_ptr(self, __ptr: *mut ScopedBoostablePriority) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBoostablePriority_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCompiler_CachedData> {
    #[inline]
    pub unsafe fn call_CachedData_ptr(self, __ptr: *mut ScriptCompiler_CachedData) {
        if !__ptr.is_null() {
            ScriptCompiler_CachedData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCompiler_ConsumeCodeCacheTask> {
    #[inline]
    pub unsafe fn call_ConsumeCodeCacheTask_ptr(self, __ptr: *mut ScriptCompiler_ConsumeCodeCacheTask) {
        if !__ptr.is_null() {
            ScriptCompiler_ConsumeCodeCacheTask::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCompiler_ExternalSourceStream> {
    #[inline]
    pub unsafe fn call_ExternalSourceStream_ptr(self, __ptr: *mut ScriptCompiler_ExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptCompiler_ExternalSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCompiler_ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call_ExternalSourceStreamBase_ptr(self, __ptr: *mut ScriptCompiler_ExternalSourceStreamBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptCompiler_ExternalSourceStreamBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCompiler_FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call_FlexibleExternalSourceStream_ptr(self, __ptr: *mut ScriptCompiler_FlexibleExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptCompiler_FlexibleExternalSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Task> {
    #[inline]
    pub unsafe fn __Cr_call_Task_ptr_const_59a87(self, __ptr: *mut Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Task_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TracingController> {
    #[inline]
    pub unsafe fn __Cr_call_TracingController_ptr_const_9b54a(self, __ptr: *mut TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingController_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmModuleCompilation_Impl> {
    #[inline]
    pub unsafe fn __Cr_call_Impl_ptr_const_a2158(self, __ptr: *mut WasmModuleCompilation_Impl) {
        if !__ptr.is_null() {
            WasmModuleCompilation_Impl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmStreaming_WasmStreamingImpl> {
    #[inline]
    pub unsafe fn call_WasmStreamingImpl_ptr(self, __ptr: *mut WasmStreaming_WasmStreamingImpl) {
        if !__ptr.is_null() {
            WasmStreaming_WasmStreamingImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call_BoundedPageAllocator_ptr(self, __ptr: *mut BoundedPageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BoundedPageAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call_EmulatedVirtualAddressSubspace_ptr(self, __ptr: *mut EmulatedVirtualAddressSubspace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmulatedVirtualAddressSubspace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Mutex> {
    #[inline]
    pub unsafe fn call_Mutex_ptr(self, __ptr: *mut Mutex) {
        if !__ptr.is_null() {
            Mutex::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<OS_MemoryMappedFile> {
    #[inline]
    pub unsafe fn call_MemoryMappedFile_ptr(self, __ptr: *mut OS_MemoryMappedFile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OS_MemoryMappedFile_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::src::base::page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn __Cr_call_PageAllocator_ptr_const_5d833(
        self,
        __ptr: *mut crate::src::base::page_allocator::PageAllocator,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::base::page_allocator::PageAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RegionAllocator> {
    #[inline]
    pub unsafe fn call_RegionAllocator_ptr(self, __ptr: *mut RegionAllocator) {
        if !__ptr.is_null() {
            RegionAllocator::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call_VirtualAddressSpacePageAllocator_ptr(self, __ptr: *mut VirtualAddressSpacePageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpacePageAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RecursionLevel> {
    #[inline]
    pub unsafe fn call_RecursionLevel_ptr(self, __ptr: *mut RecursionLevel) {
        if !__ptr.is_null() {
            RecursionLevel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::src::bigint::bigint::Platform> {
    #[inline]
    pub unsafe fn __Cr_call_Platform_ptr_const_24b86(self, __ptr: *mut crate::src::bigint::bigint::Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::bigint::bigint::Platform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Storage> {
    #[inline]
    pub unsafe fn call_Storage_ptr(self, __ptr: *mut Storage) {
        if !__ptr.is_null() {
            Storage::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PropertyIterator> {
    #[inline]
    pub unsafe fn call_PropertyIterator_ptr(self, __ptr: *mut PropertyIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScopeIterator> {
    #[inline]
    pub unsafe fn call_ScopeIterator_ptr(self, __ptr: *mut ScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopeIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StackTraceIterator> {
    #[inline]
    pub unsafe fn call_StackTraceIterator_ptr(self, __ptr: *mut StackTraceIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTraceIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn call_AsyncCompilationResolver_ptr(self, __ptr: *mut AsyncCompilationResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompilationResolver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncGC> {
    #[inline]
    pub unsafe fn call_AsyncGC_ptr(self, __ptr: *mut AsyncGC) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncGC_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BackgroundCollectionInterruptTask> {
    #[inline]
    pub unsafe fn call_BackgroundCollectionInterruptTask_ptr(self, __ptr: *mut BackgroundCollectionInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCollectionInterruptTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CancelableFuncTask> {
    #[inline]
    pub unsafe fn call_CancelableFuncTask_ptr(self, __ptr: *mut CancelableFuncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableFuncTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CancelableIdleFuncTask> {
    #[inline]
    pub unsafe fn call_CancelableIdleFuncTask_ptr(self, __ptr: *mut CancelableIdleFuncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableIdleFuncTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call_CollectCustomSpaceStatisticsAtLastGCTask_ptr(
        self,
        __ptr: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectCustomSpaceStatisticsAtLastGCTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugWasmScopeIterator> {
    #[inline]
    pub unsafe fn call_DebugWasmScopeIterator_ptr(self, __ptr: *mut DebugWasmScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugWasmScopeIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DefaultAssemblerBuffer> {
    #[inline]
    pub unsafe fn call_DefaultAssemblerBuffer_ptr(self, __ptr: *mut DefaultAssemblerBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultAssemblerBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternalAssemblerBufferImpl> {
    #[inline]
    pub unsafe fn call_ExternalAssemblerBufferImpl_ptr(self, __ptr: *mut ExternalAssemblerBufferImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalAssemblerBufferImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ICU4CPluralRulesBackend> {
    #[inline]
    pub unsafe fn call_ICU4CPluralRulesBackend_ptr(self, __ptr: *mut ICU4CPluralRulesBackend) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ICU4CPluralRulesBackend_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InstantiateBytesResultResolver> {
    #[inline]
    pub unsafe fn call_InstantiateBytesResultResolver_ptr(self, __ptr: *mut InstantiateBytesResultResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstantiateBytesResultResolver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<JsonTraceValue> {
    #[inline]
    pub unsafe fn call_JsonTraceValue_ptr(self, __ptr: *mut JsonTraceValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JsonTraceValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MoveListenerImpl> {
    #[inline]
    pub unsafe fn call_MoveListenerImpl_ptr(self, __ptr: *mut MoveListenerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MoveListenerImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call_ParallelClearingJob_ptr(self, __ptr: *mut ParallelClearingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelClearingJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ParallelItem> {
    #[inline]
    pub unsafe fn call_ParallelItem_ptr(self, __ptr: *mut ParallelItem) {
        if !__ptr.is_null() {
            ParallelItem::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<RememberedSetUpdatingItem> {
    #[inline]
    pub unsafe fn call_RememberedSetUpdatingItem_ptr(self, __ptr: *mut RememberedSetUpdatingItem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RememberedSetUpdatingItem_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call_RunInterruptsTask_ptr(self, __ptr: *mut RunInterruptsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunInterruptsTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StressBackgroundCompileThread_SourceStream> {
    #[inline]
    pub unsafe fn call_SourceStream_ptr(self, __ptr: *mut StressBackgroundCompileThread_SourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StressBackgroundCompileThread_SourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SweepingOnMutatorThreadForGlobalHandlesObserver> {
    #[inline]
    pub unsafe fn call_SweepingOnMutatorThreadForGlobalHandlesObserver_ptr(
        self,
        __ptr: *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingOnMutatorThreadForGlobalHandlesObserver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call_UnifiedHeapVerificationVisitor_ptr(self, __ptr: *mut UnifiedHeapVerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapVerificationVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ActivateMemoryReducerTask> {
    #[inline]
    pub unsafe fn call_ActivateMemoryReducerTask_ptr(self, __ptr: *mut ActivateMemoryReducerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ActivateMemoryReducerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AlignedCachedData> {
    #[inline]
    pub unsafe fn call_AlignedCachedData_ptr(self, __ptr: *mut AlignedCachedData) {
        if !__ptr.is_null() {
            AlignedCachedData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AllocationObserver> {
    #[inline]
    pub unsafe fn call_AllocationObserver_ptr(self, __ptr: *mut AllocationObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationObserver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AllocationTracker> {
    #[inline]
    pub unsafe fn call_AllocationTracker_ptr(self, __ptr: *mut AllocationTracker) {
        if !__ptr.is_null() {
            AllocationTracker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AllocatorPolicy> {
    #[inline]
    pub unsafe fn call_AllocatorPolicy_ptr(self, __ptr: *mut AllocatorPolicy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocatorPolicy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ArrayBufferSweeper_SweepingState_SweepingJob> {
    #[inline]
    pub unsafe fn call_SweepingJob_ptr(self, __ptr: *mut ArrayBufferSweeper_SweepingState_SweepingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ArrayBufferSweeper_SweepingState_SweepingJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ArrayBufferSweeper_SweepingState> {
    #[inline]
    pub unsafe fn call_SweepingState_ptr(self, __ptr: *mut ArrayBufferSweeper_SweepingState) {
        if !__ptr.is_null() {
            ArrayBufferSweeper_SweepingState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ArrayBufferSweeper> {
    #[inline]
    pub unsafe fn call_ArrayBufferSweeper_ptr(self, __ptr: *mut ArrayBufferSweeper) {
        if !__ptr.is_null() {
            ArrayBufferSweeper::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AssemblerBuffer> {
    #[inline]
    pub unsafe fn call_AssemblerBuffer_ptr(self, __ptr: *mut AssemblerBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssemblerBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AstValueFactory> {
    #[inline]
    pub unsafe fn call_AstValueFactory_ptr(self, __ptr: *mut AstValueFactory) {
        if !__ptr.is_null() {
            AstValueFactory::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncWaiterTimeoutTask> {
    #[inline]
    pub unsafe fn call_AsyncWaiterTimeoutTask_ptr(self, __ptr: *mut AsyncWaiterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncWaiterTimeoutTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BackgroundCompileTask> {
    #[inline]
    pub unsafe fn call_BackgroundCompileTask_ptr(self, __ptr: *mut BackgroundCompileTask) {
        if !__ptr.is_null() {
            BackgroundCompileTask::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BackgroundDeserializeTask> {
    #[inline]
    pub unsafe fn call_BackgroundDeserializeTask_ptr(self, __ptr: *mut BackgroundDeserializeTask) {
        if !__ptr.is_null() {
            BackgroundDeserializeTask::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BackingStore> {
    #[inline]
    pub unsafe fn __Cr_call_BackingStore_ptr_const_6146b(self, __ptr: *mut BackingStore) {
        if !__ptr.is_null() {
            BackingStore::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BasicBlockProfilerData> {
    #[inline]
    pub unsafe fn call_BasicBlockProfilerData_ptr(self, __ptr: *mut BasicBlockProfilerData) {
        if !__ptr.is_null() {
            BasicBlockProfilerData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CancelableIdleTask> {
    #[inline]
    pub unsafe fn call_CancelableIdleTask_ptr(self, __ptr: *mut CancelableIdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableIdleTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CancelableTask> {
    #[inline]
    pub unsafe fn call_CancelableTask_ptr(self, __ptr: *mut CancelableTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CancelableTaskManager> {
    #[inline]
    pub unsafe fn call_CancelableTaskManager_ptr(self, __ptr: *mut CancelableTaskManager) {
        if !__ptr.is_null() {
            CancelableTaskManager::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeAddressMap> {
    #[inline]
    pub unsafe fn call_CodeAddressMap_ptr(self, __ptr: *mut CodeAddressMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAddressMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeEntry_RareData> {
    #[inline]
    pub unsafe fn call_RareData_ptr(self, __ptr: *mut CodeEntry_RareData) {
        if !__ptr.is_null() {
            CodeEntry_RareData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_CodeLargeObjectSpace_ptr(self, __ptr: *mut CodeLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeRange> {
    #[inline]
    pub unsafe fn call_CodeRange_ptr(self, __ptr: *mut CodeRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeRange_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeSpace> {
    #[inline]
    pub unsafe fn call_CodeSpace_ptr(self, __ptr: *mut CodeSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeTracer> {
    #[inline]
    pub unsafe fn call_CodeTracer_ptr(self, __ptr: *mut CodeTracer) {
        if !__ptr.is_null() {
            CodeTracer::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CollectionBarrier> {
    #[inline]
    pub unsafe fn call_CollectionBarrier_ptr(self, __ptr: *mut CollectionBarrier) {
        if !__ptr.is_null() {
            CollectionBarrier::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CompilationStatistics> {
    #[inline]
    pub unsafe fn call_CompilationStatistics_ptr(self, __ptr: *mut CompilationStatistics) {
        if !__ptr.is_null() {
            CompilationStatistics::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarking_JobTaskMajor> {
    #[inline]
    pub unsafe fn call_JobTaskMajor_ptr(self, __ptr: *mut ConcurrentMarking_JobTaskMajor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarking_JobTaskMajor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarking_JobTaskMinor> {
    #[inline]
    pub unsafe fn call_JobTaskMinor_ptr(self, __ptr: *mut ConcurrentMarking_JobTaskMinor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarking_JobTaskMinor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarking_TaskState> {
    #[inline]
    pub unsafe fn call_TaskState_ptr(self, __ptr: *mut ConcurrentMarking_TaskState) {
        if !__ptr.is_null() {
            ConcurrentMarking_TaskState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentMarking> {
    #[inline]
    pub unsafe fn call_ConcurrentMarking_ptr(self, __ptr: *mut ConcurrentMarking) {
        if !__ptr.is_null() {
            ConcurrentMarking::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call_ConcurrentUnifiedHeapMarkingVisitor_ptr(self, __ptr: *mut ConcurrentUnifiedHeapMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentUnifiedHeapMarkingVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConservativeTracedHandlesMarkingVisitor> {
    #[inline]
    pub unsafe fn call_ConservativeTracedHandlesMarkingVisitor_ptr(
        self,
        __ptr: *mut ConservativeTracedHandlesMarkingVisitor,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConservativeTracedHandlesMarkingVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_ConsumedPreparseData_ptr(self, __ptr: *mut ConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConsumedPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Coverage> {
    #[inline]
    pub unsafe fn call_Coverage_ptr(self, __ptr: *mut Coverage) {
        if !__ptr.is_null() {
            Coverage::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CppHeap_MetricRecorderAdapter> {
    #[inline]
    pub unsafe fn call_MetricRecorderAdapter_ptr(self, __ptr: *mut CppHeap_MetricRecorderAdapter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppHeap_MetricRecorderAdapter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::src::heap::cppgc_js::cpp_heap::CppHeap> {
    #[inline]
    pub unsafe fn __Cr_call_CppHeap_ptr_const_d2aa5(self, __ptr: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::heap::cppgc_js::cpp_heap::CppHeap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CppMarkingState> {
    #[inline]
    pub unsafe fn call_CppMarkingState_ptr(self, __ptr: *mut CppMarkingState) {
        if !__ptr.is_null() {
            CppMarkingState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CpuProfile> {
    #[inline]
    pub unsafe fn call_CpuProfile_ptr(self, __ptr: *mut CpuProfile) {
        if !__ptr.is_null() {
            CpuProfile::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call_CpuProfileMaxSamplesCallbackTask_ptr(self, __ptr: *mut CpuProfileMaxSamplesCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuProfileMaxSamplesCallbackTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CpuProfiler> {
    #[inline]
    pub unsafe fn call_CpuProfiler_ptr(self, __ptr: *mut CpuProfiler) {
        if !__ptr.is_null() {
            CpuProfiler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CpuProfilesCollection> {
    #[inline]
    pub unsafe fn call_CpuProfilesCollection_ptr(self, __ptr: *mut CpuProfilesCollection) {
        if !__ptr.is_null() {
            CpuProfilesCollection::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call_CpuTraceMarkExtension_ptr(self, __ptr: *mut CpuTraceMarkExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuTraceMarkExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Debug_TemporaryObjectsTracker> {
    #[inline]
    pub unsafe fn call_TemporaryObjectsTracker_ptr(self, __ptr: *mut Debug_TemporaryObjectsTracker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Debug_TemporaryObjectsTracker_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugPropertyIterator> {
    #[inline]
    pub unsafe fn call_DebugPropertyIterator_ptr(self, __ptr: *mut DebugPropertyIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugPropertyIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugScopeIterator> {
    #[inline]
    pub unsafe fn call_DebugScopeIterator_ptr(self, __ptr: *mut DebugScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugScopeIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DeoptimizedFrameInfo> {
    #[inline]
    pub unsafe fn call_DeoptimizedFrameInfo_ptr(self, __ptr: *mut DeoptimizedFrameInfo) {
        if !__ptr.is_null() {
            DeoptimizedFrameInfo::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DisableBreak> {
    #[inline]
    pub unsafe fn call_DisableBreak_ptr(self, __ptr: *mut DisableBreak) {
        if !__ptr.is_null() {
            DisableBreak::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DisplayNamesInternal> {
    #[inline]
    pub unsafe fn call_DisplayNamesInternal_ptr(self, __ptr: *mut DisplayNamesInternal) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DisplayNamesInternal_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EmbedderStackStateScope> {
    #[inline]
    pub unsafe fn call_EmbedderStackStateScope_ptr(self, __ptr: *mut EmbedderStackStateScope) {
        if !__ptr.is_null() {
            EmbedderStackStateScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<EmbedderState> {
    #[inline]
    pub unsafe fn call_EmbedderState_ptr(self, __ptr: *mut EmbedderState) {
        if !__ptr.is_null() {
            EmbedderState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<EphemeronRememberedSet> {
    #[inline]
    pub unsafe fn call_EphemeronRememberedSet_ptr(self, __ptr: *mut EphemeronRememberedSet) {
        if !__ptr.is_null() {
            EphemeronRememberedSet::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Evacuator> {
    #[inline]
    pub unsafe fn call_Evacuator_ptr(self, __ptr: *mut Evacuator) {
        if !__ptr.is_null() {
            Evacuator::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call_ExternalizeStringExtension_ptr(self, __ptr: *mut ExternalizeStringExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalizeStringExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FinalizationRegistryCleanupTask> {
    #[inline]
    pub unsafe fn call_FinalizationRegistryCleanupTask_ptr(self, __ptr: *mut FinalizationRegistryCleanupTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FinalizationRegistryCleanupTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FrameInspector> {
    #[inline]
    pub unsafe fn call_FrameInspector_ptr(self, __ptr: *mut FrameInspector) {
        if !__ptr.is_null() {
            FrameInspector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<FutexWaitListNode_AsyncState> {
    #[inline]
    pub unsafe fn call_AsyncState_ptr(self, __ptr: *mut FutexWaitListNode_AsyncState) {
        if !__ptr.is_null() {
            FutexWaitListNode_AsyncState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<GCExtension> {
    #[inline]
    pub unsafe fn call_GCExtension_ptr(self, __ptr: *mut GCExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GCTracer> {
    #[inline]
    pub unsafe fn call_GCTracer_ptr(self, __ptr: *mut GCTracer) {
        if !__ptr.is_null() {
            GCTracer::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<GlobalHandles_NodeSpace_Node> {
    #[inline]
    pub unsafe fn call_NodeSpace_Node_ptr(self, __ptr: *mut GlobalHandles_NodeSpace_Node) {
        if !__ptr.is_null() {
            GlobalHandles_NodeSpace_Node::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<GlobalSafepoint> {
    #[inline]
    pub unsafe fn call_GlobalSafepoint_ptr(self, __ptr: *mut GlobalSafepoint) {
        if !__ptr.is_null() {
            GlobalSafepoint::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<GlobalSafepointInterruptTask> {
    #[inline]
    pub unsafe fn call_GlobalSafepointInterruptTask_ptr(self, __ptr: *mut GlobalSafepointInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GlobalSafepointInterruptTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Heap_AllocationTrackerForDebugging> {
    #[inline]
    pub unsafe fn call_AllocationTrackerForDebugging_ptr(self, __ptr: *mut Heap_AllocationTrackerForDebugging) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Heap_AllocationTrackerForDebugging_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapEntriesAllocator> {
    #[inline]
    pub unsafe fn call_HeapEntriesAllocator_ptr(self, __ptr: *mut HeapEntriesAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapEntriesAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapObjectsFilter> {
    #[inline]
    pub unsafe fn call_HeapObjectsFilter_ptr(self, __ptr: *mut HeapObjectsFilter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapObjectsFilter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapObjectsMap> {
    #[inline]
    pub unsafe fn call_HeapObjectsMap_ptr(self, __ptr: *mut HeapObjectsMap) {
        if !__ptr.is_null() {
            HeapObjectsMap::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapProfiler> {
    #[inline]
    pub unsafe fn call_HeapProfiler_ptr(self, __ptr: *mut HeapProfiler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapProfiler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapProfilerNativeMoveListener> {
    #[inline]
    pub unsafe fn call_HeapProfilerNativeMoveListener_ptr(self, __ptr: *mut HeapProfilerNativeMoveListener) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapProfilerNativeMoveListener_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapSnapshot> {
    #[inline]
    pub unsafe fn call_HeapSnapshot_ptr(self, __ptr: *mut HeapSnapshot) {
        if !__ptr.is_null() {
            HeapSnapshot::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<HeartbeatTask> {
    #[inline]
    pub unsafe fn call_HeartbeatTask_ptr(self, __ptr: *mut HeartbeatTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeartbeatTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<internal_IdentityMap_77165<*mut usize>> {
    #[inline]
    pub unsafe fn call_CanonicalHandlesMap_ptr(self, __ptr: *mut internal_IdentityMap_77165<*mut usize>) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CanonicalHandlesMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IncrementalMarking> {
    #[inline]
    pub unsafe fn call_IncrementalMarking_ptr(self, __ptr: *mut IncrementalMarking) {
        if !__ptr.is_null() {
            IncrementalMarking::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<IncrementalMarkingJob_Task> {
    #[inline]
    pub unsafe fn __Cr_call_Task_ptr_const_1313e(self, __ptr: *mut IncrementalMarkingJob_Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalMarkingJob_Task_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IncrementalMarkingJob> {
    #[inline]
    pub unsafe fn call_IncrementalMarkingJob_ptr(self, __ptr: *mut IncrementalMarkingJob) {
        if !__ptr.is_null() {
            IncrementalMarkingJob::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<IsolateSafepoint> {
    #[inline]
    pub unsafe fn call_IsolateSafepoint_ptr(self, __ptr: *mut IsolateSafepoint) {
        if !__ptr.is_null() {
            IsolateSafepoint::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<JitLogger> {
    #[inline]
    pub unsafe fn call_JitLogger_ptr(self, __ptr: *mut JitLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JitLogger_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<JumpOptimizationInfo> {
    #[inline]
    pub unsafe fn call_JumpOptimizationInfo_ptr(self, __ptr: *mut JumpOptimizationInfo) {
        if !__ptr.is_null() {
            JumpOptimizationInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LazyCompileDispatcher_JobTask> {
    #[inline]
    pub unsafe fn __Cr_call_JobTask_ptr_const_64ff5(self, __ptr: *mut LazyCompileDispatcher_JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LazyCompileDispatcher_JobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LazyCompileDispatcher> {
    #[inline]
    pub unsafe fn call_LazyCompileDispatcher_ptr(self, __ptr: *mut LazyCompileDispatcher) {
        if !__ptr.is_null() {
            LazyCompileDispatcher::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LimitBasedMemoryReducer_TimerTask> {
    #[inline]
    pub unsafe fn __Cr_call_TimerTask_ptr_const_b2554(self, __ptr: *mut LimitBasedMemoryReducer_TimerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LimitBasedMemoryReducer_TimerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LimitBasedMemoryReducer> {
    #[inline]
    pub unsafe fn call_LimitBasedMemoryReducer_ptr(self, __ptr: *mut LimitBasedMemoryReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LimitBasedMemoryReducer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LocalHandles> {
    #[inline]
    pub unsafe fn call_LocalHandles_ptr(self, __ptr: *mut LocalHandles) {
        if !__ptr.is_null() {
            LocalHandles::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LocalIsolate> {
    #[inline]
    pub unsafe fn call_LocalIsolate_ptr(self, __ptr: *mut LocalIsolate) {
        if !__ptr.is_null() {
            LocalIsolate::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LogFile_MessageBuilder> {
    #[inline]
    pub unsafe fn call_MessageBuilder_ptr(self, __ptr: *mut LogFile_MessageBuilder) {
        if !__ptr.is_null() {
            LogFile_MessageBuilder::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LogFile> {
    #[inline]
    pub unsafe fn call_LogFile_ptr(self, __ptr: *mut LogFile) {
        if !__ptr.is_null() {
            LogFile::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<LowLevelLogger> {
    #[inline]
    pub unsafe fn call_LowLevelLogger_ptr(self, __ptr: *mut LowLevelLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LowLevelLogger_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn call_MainMarkingVisitor_ptr(self, __ptr: *mut MainMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MainMarkingVisitor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkCompactCollector> {
    #[inline]
    pub unsafe fn call_MarkCompactCollector_ptr(self, __ptr: *mut MarkCompactCollector) {
        if !__ptr.is_null() {
            MarkCompactCollector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkingBarrier> {
    #[inline]
    pub unsafe fn call_MarkingBarrier_ptr(self, __ptr: *mut MarkingBarrier) {
        if !__ptr.is_null() {
            MarkingBarrier::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkingWorklists_Local> {
    #[inline]
    pub unsafe fn __Cr_call_Local_ptr_const_63671(self, __ptr: *mut MarkingWorklists_Local) {
        if !__ptr.is_null() {
            MarkingWorklists_Local::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MarkingWorklists> {
    #[inline]
    pub unsafe fn call_MarkingWorklists_ptr(self, __ptr: *mut MarkingWorklists) {
        if !__ptr.is_null() {
            MarkingWorklists::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::src::heap::memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn __Cr_call_MeasureMemoryDelegate_ptr_const_fdde7(
        self,
        __ptr: *mut crate::src::heap::memory_measurement::MeasureMemoryDelegate,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::heap::memory_measurement::MeasureMemoryDelegate_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryAllocator> {
    #[inline]
    pub unsafe fn call_MemoryAllocator_ptr(self, __ptr: *mut MemoryAllocator) {
        if !__ptr.is_null() {
            MemoryAllocator::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryMeasurement> {
    #[inline]
    pub unsafe fn call_MemoryMeasurement_ptr(self, __ptr: *mut MemoryMeasurement) {
        if !__ptr.is_null() {
            MemoryMeasurement::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryPool_ReleasePooledChunksTask> {
    #[inline]
    pub unsafe fn call_ReleasePooledChunksTask_ptr(self, __ptr: *mut MemoryPool_ReleasePooledChunksTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryPool_ReleasePooledChunksTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryPool> {
    #[inline]
    pub unsafe fn call_MemoryPool_ptr(self, __ptr: *mut MemoryPool) {
        if !__ptr.is_null() {
            MemoryPool::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryPressureInterruptTask> {
    #[inline]
    pub unsafe fn call_MemoryPressureInterruptTask_ptr(self, __ptr: *mut MemoryPressureInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryPressureInterruptTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryReducer_TimerTask> {
    #[inline]
    pub unsafe fn __Cr_call_TimerTask_ptr_const_362f5(self, __ptr: *mut MemoryReducer_TimerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducer_TimerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryReducer> {
    #[inline]
    pub unsafe fn call_MemoryReducer_ptr(self, __ptr: *mut MemoryReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MemoryReducerBase> {
    #[inline]
    pub unsafe fn call_MemoryReducerBase_ptr(self, __ptr: *mut MemoryReducerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducerBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MinorGCHeapGrowing> {
    #[inline]
    pub unsafe fn call_MinorGCHeapGrowing_ptr(self, __ptr: *mut MinorGCHeapGrowing) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorGCHeapGrowing_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MinorGCJob_Task> {
    #[inline]
    pub unsafe fn __Cr_call_Task_ptr_const_061ef(self, __ptr: *mut MinorGCJob_Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorGCJob_Task_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MinorGCJob> {
    #[inline]
    pub unsafe fn call_MinorGCJob_ptr(self, __ptr: *mut MinorGCJob) {
        if !__ptr.is_null() {
            MinorGCJob::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MinorMarkSweepCollector> {
    #[inline]
    pub unsafe fn call_MinorMarkSweepCollector_ptr(self, __ptr: *mut MinorMarkSweepCollector) {
        if !__ptr.is_null() {
            MinorMarkSweepCollector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<NewLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_NewLargeObjectSpace_ptr(self, __ptr: *mut NewLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NewLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ObjectIterator> {
    #[inline]
    pub unsafe fn call_ObjectIterator_ptr(self, __ptr: *mut ObjectIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ObjectStats> {
    #[inline]
    pub unsafe fn call_ObjectStats_ptr(self, __ptr: *mut ObjectStats) {
        if !__ptr.is_null() {
            ObjectStats::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<OldLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_OldLargeObjectSpace_ptr(self, __ptr: *mut OldLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OldLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OldSpace> {
    #[inline]
    pub unsafe fn call_OldSpace_ptr(self, __ptr: *mut OldSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OldSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OnHeapConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_OnHeapConsumedPreparseData_ptr(self, __ptr: *mut OnHeapConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OnHeapConsumedPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call_OptimizedCompilationJob_ptr(self, __ptr: *mut OptimizedCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizedCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OptimizingCompileTaskExecutor_CompileTask> {
    #[inline]
    pub unsafe fn __Cr_call_CompileTask_ptr_const_3419a(self, __ptr: *mut OptimizingCompileTaskExecutor_CompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizingCompileTaskExecutor_CompileTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OptimizingCompileTaskExecutor> {
    #[inline]
    pub unsafe fn call_OptimizingCompileTaskExecutor_ptr(self, __ptr: *mut OptimizingCompileTaskExecutor) {
        if !__ptr.is_null() {
            OptimizingCompileTaskExecutor::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call_PageEvacuationJob_ptr(self, __ptr: *mut PageEvacuationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageEvacuationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PagedNewSpace> {
    #[inline]
    pub unsafe fn call_PagedNewSpace_ptr(self, __ptr: *mut PagedNewSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PagedNewSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PagedSpaceAllocatorPolicy> {
    #[inline]
    pub unsafe fn call_PagedSpaceAllocatorPolicy_ptr(self, __ptr: *mut PagedSpaceAllocatorPolicy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PagedSpaceAllocatorPolicy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PerfBasicLogger> {
    #[inline]
    pub unsafe fn call_PerfBasicLogger_ptr(self, __ptr: *mut PerfBasicLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PerfBasicLogger_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PerfJitLogger> {
    #[inline]
    pub unsafe fn call_PerfJitLogger_ptr(self, __ptr: *mut PerfJitLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PerfJitLogger_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PersistentHandles> {
    #[inline]
    pub unsafe fn call_PersistentHandles_ptr(self, __ptr: *mut PersistentHandles) {
        if !__ptr.is_null() {
            PersistentHandles::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PersistentHandlesList> {
    #[inline]
    pub unsafe fn call_PersistentHandlesList_ptr(self, __ptr: *mut PersistentHandlesList) {
        if !__ptr.is_null() {
            PersistentHandlesList::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PluralRulesInternal> {
    #[inline]
    pub unsafe fn call_PluralRulesInternal_ptr(self, __ptr: *mut PluralRulesInternal) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PluralRulesInternal_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call_PointersUpdatingJob_ptr(self, __ptr: *mut PointersUpdatingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PointersUpdatingJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PostponeInterruptsScope> {
    #[inline]
    pub unsafe fn call_PostponeInterruptsScope_ptr(self, __ptr: *mut PostponeInterruptsScope) {
        if !__ptr.is_null() {
            PostponeInterruptsScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Profiler> {
    #[inline]
    pub unsafe fn call_Profiler_ptr(self, __ptr: *mut Profiler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Profiler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfilerCodeObserver> {
    #[inline]
    pub unsafe fn call_ProfilerCodeObserver_ptr(self, __ptr: *mut ProfilerCodeObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerCodeObserver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfilerEventsProcessor> {
    #[inline]
    pub unsafe fn call_ProfilerEventsProcessor_ptr(self, __ptr: *mut ProfilerEventsProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerEventsProcessor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfilerListener> {
    #[inline]
    pub unsafe fn call_ProfilerListener_ptr(self, __ptr: *mut ProfilerListener) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerListener_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfilingScope> {
    #[inline]
    pub unsafe fn call_ProfilingScope_ptr(self, __ptr: *mut ProfilingScope) {
        if !__ptr.is_null() {
            ProfilingScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ReadOnlyArtifacts> {
    #[inline]
    pub unsafe fn call_ReadOnlyArtifacts_ptr(self, __ptr: *mut ReadOnlyArtifacts) {
        if !__ptr.is_null() {
            ReadOnlyArtifacts::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ReadOnlyHeap> {
    #[inline]
    pub unsafe fn call_ReadOnlyHeap_ptr(self, __ptr: *mut ReadOnlyHeap) {
        if !__ptr.is_null() {
            ReadOnlyHeap::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ResolveAsyncWaiterPromisesTask> {
    #[inline]
    pub unsafe fn call_ResolveAsyncWaiterPromisesTask_ptr(self, __ptr: *mut ResolveAsyncWaiterPromisesTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ResolveAsyncWaiterPromisesTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SafepointScope> {
    #[inline]
    pub unsafe fn call_SafepointScope_ptr(self, __ptr: *mut SafepointScope) {
        if !__ptr.is_null() {
            SafepointScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfiler_AllocationNode> {
    #[inline]
    pub unsafe fn call_AllocationNode_ptr(self, __ptr: *mut SamplingHeapProfiler_AllocationNode) {
        if !__ptr.is_null() {
            SamplingHeapProfiler_AllocationNode::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfiler_Sample> {
    #[inline]
    pub unsafe fn call_Sample_ptr(self, __ptr: *mut SamplingHeapProfiler_Sample) {
        if !__ptr.is_null() {
            SamplingHeapProfiler_Sample::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfiler> {
    #[inline]
    pub unsafe fn call_SamplingHeapProfiler_ptr(self, __ptr: *mut SamplingHeapProfiler) {
        if !__ptr.is_null() {
            SamplingHeapProfiler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingThread> {
    #[inline]
    pub unsafe fn call_SamplingThread_ptr(self, __ptr: *mut SamplingThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingThread_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Scavenger> {
    #[inline]
    pub unsafe fn call_Scavenger_ptr(self, __ptr: *mut Scavenger) {
        if !__ptr.is_null() {
            Scavenger::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScavengerCollector_QuarantinedPageSweeper_JobTask> {
    #[inline]
    pub unsafe fn __Cr_call_JobTask_ptr_const_60b4c(
        self,
        __ptr: *mut ScavengerCollector_QuarantinedPageSweeper_JobTask,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScavengerCollector_QuarantinedPageSweeper> {
    #[inline]
    pub unsafe fn call_QuarantinedPageSweeper_ptr(self, __ptr: *mut ScavengerCollector_QuarantinedPageSweeper) {
        if !__ptr.is_null() {
            ScavengerCollector_QuarantinedPageSweeper::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScavengerCollector> {
    #[inline]
    pub unsafe fn call_ScavengerCollector_ptr(self, __ptr: *mut ScavengerCollector) {
        if !__ptr.is_null() {
            ScavengerCollector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call_ScavengerJobTask_ptr(self, __ptr: *mut ScavengerJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScavengerJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptStreamingData> {
    #[inline]
    pub unsafe fn call_ScriptStreamingData_ptr(self, __ptr: *mut ScriptStreamingData) {
        if !__ptr.is_null() {
            ScriptStreamingData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SemiSpaceNewSpace> {
    #[inline]
    pub unsafe fn call_SemiSpaceNewSpace_ptr(self, __ptr: *mut SemiSpaceNewSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SemiSpaceNewSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_SharedLargeObjectSpace_ptr(self, __ptr: *mut SharedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedObjectConveyorHandles> {
    #[inline]
    pub unsafe fn call_SharedObjectConveyorHandles_ptr(self, __ptr: *mut SharedObjectConveyorHandles) {
        if !__ptr.is_null() {
            SharedObjectConveyorHandles::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedReadOnlySpace> {
    #[inline]
    pub unsafe fn call_SharedReadOnlySpace_ptr(self, __ptr: *mut SharedReadOnlySpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedReadOnlySpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedSpace> {
    #[inline]
    pub unsafe fn call_SharedSpace_ptr(self, __ptr: *mut SharedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedTrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_SharedTrustedLargeObjectSpace_ptr(self, __ptr: *mut SharedTrustedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedTrustedLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SharedTrustedSpace> {
    #[inline]
    pub unsafe fn call_SharedTrustedSpace_ptr(self, __ptr: *mut SharedTrustedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedTrustedSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SourcePositionTable> {
    #[inline]
    pub unsafe fn call_SourcePositionTable_ptr(self, __ptr: *mut SourcePositionTable) {
        if !__ptr.is_null() {
            SourcePositionTable::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Space> {
    #[inline]
    pub unsafe fn call_Space_ptr(self, __ptr: *mut Space) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Space_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StatisticsExtension> {
    #[inline]
    pub unsafe fn call_StatisticsExtension_ptr(self, __ptr: *mut StatisticsExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatisticsExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StickySpace> {
    #[inline]
    pub unsafe fn call_StickySpace_ptr(self, __ptr: *mut StickySpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StickySpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StressConcurrentAllocationTask> {
    #[inline]
    pub unsafe fn call_StressConcurrentAllocationTask_ptr(self, __ptr: *mut StressConcurrentAllocationTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StressConcurrentAllocationTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringForwardingTable_Block> {
    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_const_49aff(self, __ptr: *mut StringForwardingTable_Block) {
        if !__ptr.is_null() {
            StringForwardingTable_Block::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringForwardingTable_BlockVector> {
    #[inline]
    pub unsafe fn call_BlockVector_ptr(self, __ptr: *mut StringForwardingTable_BlockVector) {
        if !__ptr.is_null() {
            StringForwardingTable_BlockVector::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringForwardingTable> {
    #[inline]
    pub unsafe fn call_StringForwardingTable_ptr(self, __ptr: *mut StringForwardingTable) {
        if !__ptr.is_null() {
            StringForwardingTable::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringTable_Data> {
    #[inline]
    pub unsafe fn __Cr_call_Data_ptr_const_78a69(self, __ptr: *mut StringTable_Data) {
        if !__ptr.is_null() {
            StringTable_Data::dtor(__ptr);
            StringTable_Data::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringTable> {
    #[inline]
    pub unsafe fn call_StringTable_ptr(self, __ptr: *mut StringTable) {
        if !__ptr.is_null() {
            StringTable::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringsStorage> {
    #[inline]
    pub unsafe fn call_StringsStorage_ptr(self, __ptr: *mut StringsStorage) {
        if !__ptr.is_null() {
            StringsStorage::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper_MajorSweeperJob> {
    #[inline]
    pub unsafe fn call_MajorSweeperJob_ptr(self, __ptr: *mut Sweeper_MajorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Sweeper_MajorSweeperJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper_MinorSweeperJob> {
    #[inline]
    pub unsafe fn call_MinorSweeperJob_ptr(self, __ptr: *mut Sweeper_MinorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Sweeper_MinorSweeperJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Sweeper> {
    #[inline]
    pub unsafe fn call_Sweeper_ptr(self, __ptr: *mut Sweeper) {
        if !__ptr.is_null() {
            Sweeper::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TaskOnContextDispose> {
    #[inline]
    pub unsafe fn call_TaskOnContextDispose_ptr(self, __ptr: *mut TaskOnContextDispose) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskOnContextDispose_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Ticker> {
    #[inline]
    pub unsafe fn call_Ticker_ptr(self, __ptr: *mut Ticker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Ticker_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call_TracingCpuProfilerImpl_ptr(self, __ptr: *mut TracingCpuProfilerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingCpuProfilerImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call_TriggerFailureExtension_ptr(self, __ptr: *mut TriggerFailureExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerFailureExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_TrustedLargeObjectSpace_ptr(self, __ptr: *mut TrustedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TrustedLargeObjectSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TrustedSpace> {
    #[inline]
    pub unsafe fn call_TrustedSpace_ptr(self, __ptr: *mut TrustedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TrustedSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TurbofanCompilationJob> {
    #[inline]
    pub unsafe fn call_TurbofanCompilationJob_ptr(self, __ptr: *mut TurbofanCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurbofanCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TypedSlots> {
    #[inline]
    pub unsafe fn call_TypedSlots_ptr(self, __ptr: *mut TypedSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypedSlots_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnifiedHeapMarker> {
    #[inline]
    pub unsafe fn call_UnifiedHeapMarker_ptr(self, __ptr: *mut UnifiedHeapMarker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapMarker_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnoptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call_UnoptimizedCompilationJob_ptr(self, __ptr: *mut UnoptimizedCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnoptimizedCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnreachableObjectsFilter> {
    #[inline]
    pub unsafe fn call_UnreachableObjectsFilter_ptr(self, __ptr: *mut UnreachableObjectsFilter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnreachableObjectsFilter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UpdatingItem> {
    #[inline]
    pub unsafe fn call_UpdatingItem_ptr(self, __ptr: *mut UpdatingItem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UpdatingItem_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Utf16CharacterStream> {
    #[inline]
    pub unsafe fn call_Utf16CharacterStream_ptr(self, __ptr: *mut Utf16CharacterStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Utf16CharacterStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WeakObjects_Local> {
    #[inline]
    pub unsafe fn __Cr_call_Local_ptr_const_5ae1e(self, __ptr: *mut WeakObjects_Local) {
        if !__ptr.is_null() {
            WeakObjects_Local::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<YoungGenerationMarkingVisitor<0>> {
    #[inline]
    pub unsafe fn call_YoungGenerationMarkingVisitor_0_ptr(self, __ptr: *mut YoungGenerationMarkingVisitor<0>) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const YoungGenerationMarkingVisitor_vtable<0>)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<YoungGenerationRememberedSetsMarkingWorklist> {
    #[inline]
    pub unsafe fn call_YoungGenerationRememberedSetsMarkingWorklist_ptr(
        self,
        __ptr: *mut YoungGenerationRememberedSetsMarkingWorklist,
    ) {
        if !__ptr.is_null() {
            YoungGenerationRememberedSetsMarkingWorklist::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<YoungPendingAllocations> {
    #[inline]
    pub unsafe fn call_YoungPendingAllocations_ptr(self, __ptr: *mut YoungPendingAllocations) {
        if !__ptr.is_null() {
            YoungPendingAllocations::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Zone> {
    #[inline]
    pub unsafe fn call_Zone_ptr(self, __ptr: *mut Zone) {
        if !__ptr.is_null() {
            Zone::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ZoneConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_ZoneConsumedPreparseData_ptr(self, __ptr: *mut ZoneConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ZoneConsumedPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn call_BaselineBatchCompilerJob_ptr(self, __ptr: *mut BaselineBatchCompilerJob) {
        if !__ptr.is_null() {
            BaselineBatchCompilerJob::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BytecodeOffsetIterator> {
    #[inline]
    pub unsafe fn call_BytecodeOffsetIterator_ptr(self, __ptr: *mut BytecodeOffsetIterator) {
        if !__ptr.is_null() {
            BytecodeOffsetIterator::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentBaselineCompiler_JobDispatcher> {
    #[inline]
    pub unsafe fn call_JobDispatcher_ptr(self, __ptr: *mut ConcurrentBaselineCompiler_JobDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentBaselineCompiler_JobDispatcher_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConcurrentBaselineCompiler> {
    #[inline]
    pub unsafe fn call_ConcurrentBaselineCompiler_ptr(self, __ptr: *mut ConcurrentBaselineCompiler) {
        if !__ptr.is_null() {
            ConcurrentBaselineCompiler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeAssemblerExceptionHandlerLabel> {
    #[inline]
    pub unsafe fn call_CodeAssemblerExceptionHandlerLabel_ptr(self, __ptr: *mut CodeAssemblerExceptionHandlerLabel) {
        if !__ptr.is_null() {
            CodeAssemblerExceptionHandlerLabel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeAssemblerTurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call_CodeAssemblerTurboshaftCompilationJob_ptr(
        self,
        __ptr: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAssemblerTurboshaftCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeGenerator> {
    #[inline]
    pub unsafe fn call_CodeGenerator_ptr(self, __ptr: *mut CodeGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeGenerator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<JSHeapBroker> {
    #[inline]
    pub unsafe fn call_JSHeapBroker_ptr(self, __ptr: *mut JSHeapBroker) {
        if !__ptr.is_null() {
            JSHeapBroker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PipelineCompilationJob> {
    #[inline]
    pub unsafe fn call_PipelineCompilationJob_ptr(self, __ptr: *mut PipelineCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PipelineCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TurbofanPipelineStatistics> {
    #[inline]
    pub unsafe fn call_TurbofanPipelineStatistics_ptr(self, __ptr: *mut TurbofanPipelineStatistics) {
        if !__ptr.is_null() {
            TurbofanPipelineStatistics::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TurboshaftAssemblerBuiltinCompilationJob> {
    #[inline]
    pub unsafe fn call_TurboshaftAssemblerBuiltinCompilationJob_ptr(
        self,
        __ptr: *mut TurboshaftAssemblerBuiltinCompilationJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurboshaftAssemblerBuiltinCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmTurboshaftWrapperCompilationJob> {
    #[inline]
    pub unsafe fn call_WasmTurboshaftWrapperCompilationJob_ptr(self, __ptr: *mut WasmTurboshaftWrapperCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmTurboshaftWrapperCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ZoneStats_StatsScope> {
    #[inline]
    pub unsafe fn call_StatsScope_ptr(self, __ptr: *mut ZoneStats_StatsScope) {
        if !__ptr.is_null() {
            ZoneStats_StatsScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PipelineData> {
    #[inline]
    pub unsafe fn call_PipelineData_ptr(self, __ptr: *mut PipelineData) {
        if !__ptr.is_null() {
            PipelineData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call_TurboshaftCompilationJob_ptr(self, __ptr: *mut TurboshaftCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurboshaftCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InterpreterCompilationJob> {
    #[inline]
    pub unsafe fn call_InterpreterCompilationJob_ptr(self, __ptr: *mut InterpreterCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InterpreterCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PrototypeAssignments> {
    #[inline]
    pub unsafe fn call_PrototypeAssignments_ptr(self, __ptr: *mut PrototypeAssignments) {
        if !__ptr.is_null() {
            PrototypeAssignments::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevCodeGenerator> {
    #[inline]
    pub unsafe fn call_MaglevCodeGenerator_ptr(self, __ptr: *mut MaglevCodeGenerator) {
        if !__ptr.is_null() {
            MaglevCodeGenerator::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevCompilationInfo> {
    #[inline]
    pub unsafe fn call_MaglevCompilationInfo_ptr(self, __ptr: *mut MaglevCompilationInfo) {
        if !__ptr.is_null() {
            MaglevCompilationInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevCompilationJob> {
    #[inline]
    pub unsafe fn call_MaglevCompilationJob_ptr(self, __ptr: *mut MaglevCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevConcurrentDispatcher_JobTask> {
    #[inline]
    pub unsafe fn __Cr_call_JobTask_ptr_const_26423(self, __ptr: *mut MaglevConcurrentDispatcher_JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevConcurrentDispatcher_JobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevGraphLabeller> {
    #[inline]
    pub unsafe fn call_MaglevGraphLabeller_ptr(self, __ptr: *mut MaglevGraphLabeller) {
        if !__ptr.is_null() {
            MaglevGraphLabeller::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevPipelineStatistics> {
    #[inline]
    pub unsafe fn call_MaglevPipelineStatistics_ptr(self, __ptr: *mut MaglevPipelineStatistics) {
        if !__ptr.is_null() {
            MaglevPipelineStatistics::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MaglevPrintingVisitor> {
    #[inline]
    pub unsafe fn call_MaglevPrintingVisitor_ptr(self, __ptr: *mut MaglevPrintingVisitor) {
        if !__ptr.is_null() {
            MaglevPrintingVisitor::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Recorder_DelayedEventBase> {
    #[inline]
    pub unsafe fn call_DelayedEventBase_ptr(self, __ptr: *mut Recorder_DelayedEventBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Recorder_DelayedEventBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Recorder_Task> {
    #[inline]
    pub unsafe fn __Cr_call_Task_ptr_const_a7887(self, __ptr: *mut Recorder_Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Recorder_Task_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BytecodeSequenceNode> {
    #[inline]
    pub unsafe fn call_BytecodeSequenceNode_ptr(self, __ptr: *mut BytecodeSequenceNode) {
        if !__ptr.is_null() {
            BytecodeSequenceNode::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<RegExpMacroAssembler> {
    #[inline]
    pub unsafe fn call_RegExpMacroAssembler_ptr(self, __ptr: *mut RegExpMacroAssembler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RegExpMacroAssembler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call_BackgroundCompileJob_ptr(self, __ptr: *mut BackgroundCompileJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCompileJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CallMoreFunctionsCanBeSerializedCallback> {
    #[inline]
    pub unsafe fn call_CallMoreFunctionsCanBeSerializedCallback_ptr(
        self,
        __ptr: *mut CallMoreFunctionsCanBeSerializedCallback,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMoreFunctionsCanBeSerializedCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ClearWeakScriptHandleTask> {
    #[inline]
    pub unsafe fn call_ClearWeakScriptHandleTask_ptr(self, __ptr: *mut ClearWeakScriptHandleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClearWeakScriptHandleTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CompilationUnitBuilder> {
    #[inline]
    pub unsafe fn call_CompilationUnitBuilder_ptr(self, __ptr: *mut CompilationUnitBuilder) {
        if !__ptr.is_null() {
            CompilationUnitBuilder::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CompilationUnitQueues_QueueImpl> {
    #[inline]
    pub unsafe fn call_QueueImpl_ptr(self, __ptr: *mut CompilationUnitQueues_QueueImpl) {
        if !__ptr.is_null() {
            CompilationUnitQueues_QueueImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugSideTableBuilder> {
    #[inline]
    pub unsafe fn call_DebugSideTableBuilder_ptr(self, __ptr: *mut DebugSideTableBuilder) {
        if !__ptr.is_null() {
            DebugSideTableBuilder::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call_TriggerCodeCachingAfterTimeoutTask_ptr(self, __ptr: *mut TriggerCodeCachingAfterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerCodeCachingAfterTimeoutTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call_ValidateFunctionsTask_ptr(self, __ptr: *mut ValidateFunctionsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmGCForegroundTask> {
    #[inline]
    pub unsafe fn call_WasmGCForegroundTask_ptr(self, __ptr: *mut WasmGCForegroundTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmGCForegroundTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call_WriteOutPGOTask_ptr(self, __ptr: *mut WriteOutPGOTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WriteOutPGOTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AssumptionsJournal> {
    #[inline]
    pub unsafe fn call_AssumptionsJournal_ptr(self, __ptr: *mut AssumptionsJournal) {
        if !__ptr.is_null() {
            AssumptionsJournal::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncCompileJob_CompilationStateCallback> {
    #[inline]
    pub unsafe fn call_CompilationStateCallback_ptr(self, __ptr: *mut AsyncCompileJob_CompilationStateCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompileJob_CompilationStateCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncCompileJob_CompileStep> {
    #[inline]
    pub unsafe fn call_CompileStep_ptr(self, __ptr: *mut AsyncCompileJob_CompileStep) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompileJob_CompileStep_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncCompileJob_CompileTask> {
    #[inline]
    pub unsafe fn __Cr_call_CompileTask_ptr_const_8905b(self, __ptr: *mut AsyncCompileJob_CompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompileJob_CompileTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncCompileJob> {
    #[inline]
    pub unsafe fn call_AsyncCompileJob_ptr(self, __ptr: *mut AsyncCompileJob) {
        if !__ptr.is_null() {
            AsyncCompileJob::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncStreamingProcessor> {
    #[inline]
    pub unsafe fn call_AsyncStreamingProcessor_ptr(self, __ptr: *mut AsyncStreamingProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncStreamingProcessor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CompilationEventCallback> {
    #[inline]
    pub unsafe fn call_CompilationEventCallback_ptr(self, __ptr: *mut CompilationEventCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompilationEventCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CompilationState> {
    #[inline]
    pub unsafe fn call_CompilationState_ptr(self, __ptr: *mut CompilationState) {
        if !__ptr.is_null() {
            CompilationState::dtor(__ptr);
            CompilationState::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugInfo> {
    #[inline]
    pub unsafe fn call_DebugInfo_ptr(self, __ptr: *mut DebugInfo) {
        if !__ptr.is_null() {
            DebugInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugInfoImpl> {
    #[inline]
    pub unsafe fn call_DebugInfoImpl_ptr(self, __ptr: *mut DebugInfoImpl) {
        if !__ptr.is_null() {
            DebugInfoImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugSideTable> {
    #[inline]
    pub unsafe fn call_DebugSideTable_ptr(self, __ptr: *mut DebugSideTable) {
        if !__ptr.is_null() {
            DebugSideTable::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DecodedNameSection> {
    #[inline]
    pub unsafe fn call_DecodedNameSection_ptr(self, __ptr: *mut DecodedNameSection) {
        if !__ptr.is_null() {
            DecodedNameSection::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call_DeserializeCodeTask_ptr(self, __ptr: *mut DeserializeCodeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeserializeCodeTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InstantiationResultResolver> {
    #[inline]
    pub unsafe fn call_InstantiationResultResolver_ptr(self, __ptr: *mut InstantiationResultResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstantiationResultResolver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LiftoffFrameDescriptionForDeopt> {
    #[inline]
    pub unsafe fn call_LiftoffFrameDescriptionForDeopt_ptr(self, __ptr: *mut LiftoffFrameDescriptionForDeopt) {
        if !__ptr.is_null() {
            LiftoffFrameDescriptionForDeopt::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ModuleDecoderImpl> {
    #[inline]
    pub unsafe fn call_ModuleDecoderImpl_ptr(self, __ptr: *mut ModuleDecoderImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ModuleDecoderImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NamesProvider> {
    #[inline]
    pub unsafe fn call_NamesProvider_ptr(self, __ptr: *mut NamesProvider) {
        if !__ptr.is_null() {
            NamesProvider::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<NativeModule> {
    #[inline]
    pub unsafe fn call_NativeModule_ptr(self, __ptr: *mut NativeModule) {
        if !__ptr.is_null() {
            NativeModule::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<OffsetsProvider> {
    #[inline]
    pub unsafe fn call_OffsetsProvider_ptr(self, __ptr: *mut OffsetsProvider) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OffsetsProvider_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfileInformation> {
    #[inline]
    pub unsafe fn call_ProfileInformation_ptr(self, __ptr: *mut ProfileInformation) {
        if !__ptr.is_null() {
            ProfileInformation::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StackMemory> {
    #[inline]
    pub unsafe fn call_StackMemory_ptr(self, __ptr: *mut StackMemory) {
        if !__ptr.is_null() {
            StackMemory::dtor(__ptr);
            Malloced::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeFunctionBody> {
    #[inline]
    pub unsafe fn call_DecodeFunctionBody_ptr(self, __ptr: *mut StreamingDecoder_DecodeFunctionBody) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeFunctionBody_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeFunctionLength> {
    #[inline]
    pub unsafe fn call_DecodeFunctionLength_ptr(self, __ptr: *mut StreamingDecoder_DecodeFunctionLength) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeFunctionLength_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeNumberOfFunctions> {
    #[inline]
    pub unsafe fn call_DecodeNumberOfFunctions_ptr(self, __ptr: *mut StreamingDecoder_DecodeNumberOfFunctions) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeNumberOfFunctions_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeSectionID> {
    #[inline]
    pub unsafe fn call_DecodeSectionID_ptr(self, __ptr: *mut StreamingDecoder_DecodeSectionID) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeSectionID_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeSectionLength> {
    #[inline]
    pub unsafe fn call_DecodeSectionLength_ptr(self, __ptr: *mut StreamingDecoder_DecodeSectionLength) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeSectionLength_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodeSectionPayload> {
    #[inline]
    pub unsafe fn call_DecodeSectionPayload_ptr(self, __ptr: *mut StreamingDecoder_DecodeSectionPayload) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodeSectionPayload_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder_DecodingState> {
    #[inline]
    pub unsafe fn call_DecodingState_ptr(self, __ptr: *mut StreamingDecoder_DecodingState) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_DecodingState_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingDecoder> {
    #[inline]
    pub unsafe fn call_StreamingDecoder_ptr(self, __ptr: *mut StreamingDecoder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoder_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingProcessor> {
    #[inline]
    pub unsafe fn call_StreamingProcessor_ptr(self, __ptr: *mut StreamingProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingProcessor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_ValidateFunctionsStreamingJob_ptr(self, __ptr: *mut ValidateFunctionsStreamingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsStreamingJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmCode> {
    #[inline]
    pub unsafe fn call_WasmCode_ptr(self, __ptr: *mut WasmCode) {
        if !__ptr.is_null() {
            WasmCode::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmEngine_CurrentGCInfo> {
    #[inline]
    pub unsafe fn call_CurrentGCInfo_ptr(self, __ptr: *mut WasmEngine_CurrentGCInfo) {
        if !__ptr.is_null() {
            WasmEngine_CurrentGCInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmEngine_IsolateInfo> {
    #[inline]
    pub unsafe fn call_IsolateInfo_ptr(self, __ptr: *mut WasmEngine_IsolateInfo) {
        if !__ptr.is_null() {
            WasmEngine_IsolateInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmEngine_LogCodesTask> {
    #[inline]
    pub unsafe fn call_LogCodesTask_ptr(self, __ptr: *mut WasmEngine_LogCodesTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmEngine_LogCodesTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmEngine_NativeModuleInfo> {
    #[inline]
    pub unsafe fn call_NativeModuleInfo_ptr(self, __ptr: *mut WasmEngine_NativeModuleInfo) {
        if !__ptr.is_null() {
            WasmEngine_NativeModuleInfo::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmFunctionCoverageData> {
    #[inline]
    pub unsafe fn call_WasmFunctionCoverageData_ptr(self, __ptr: *mut WasmFunctionCoverageData) {
        if !__ptr.is_null() {
            WasmFunctionCoverageData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmModuleSourceMap> {
    #[inline]
    pub unsafe fn call_WasmModuleSourceMap_ptr(self, __ptr: *mut WasmModuleSourceMap) {
        if !__ptr.is_null() {
            WasmModuleSourceMap::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_DefaultJobHandle_ptr(self, __ptr: *mut DefaultJobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobHandle_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_DefaultJobWorker_ptr(self, __ptr: *mut DefaultJobWorker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobWorker_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DefaultPlatform> {
    #[inline]
    pub unsafe fn call_DefaultPlatform_ptr(self, __ptr: *mut DefaultPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DefaultWorkerThreadsTaskRunner_WorkerThread> {
    #[inline]
    pub unsafe fn call_WorkerThread_ptr(self, __ptr: *mut DefaultWorkerThreadsTaskRunner_WorkerThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultWorkerThreadsTaskRunner_WorkerThread_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TraceBuffer> {
    #[inline]
    pub unsafe fn call_TraceBuffer_ptr(self, __ptr: *mut TraceBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TraceBufferChunk> {
    #[inline]
    pub unsafe fn call_TraceBufferChunk_ptr(self, __ptr: *mut TraceBufferChunk) {
        if !__ptr.is_null() {
            TraceBufferChunk::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TraceConfig> {
    #[inline]
    pub unsafe fn call_TraceConfig_ptr(self, __ptr: *mut TraceConfig) {
        if !__ptr.is_null() {
            TraceConfig::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TraceWriter> {
    #[inline]
    pub unsafe fn call_TraceWriter_ptr(self, __ptr: *mut TraceWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceWriter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::include::libplatform::v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn __Cr_call_TracingController_ptr_const_6fc07(
        self,
        __ptr: *mut crate::include::libplatform::v8_tracing::TracingController,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::include::libplatform::v8_tracing::TracingController_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl __Cr_default_delete_b7b17<Sampler> {
    #[inline]
    pub unsafe fn call_Sampler_ptr(self, __ptr: *mut Sampler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Sampler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TracedValue> {
    #[inline]
    pub unsafe fn call_TracedValue_ptr(self, __ptr: *mut TracedValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracedValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Notification> {
    #[inline]
    pub unsafe fn call_Notification_ptr(self, __ptr: *mut Notification) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Notification_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PreSerialized> {
    #[inline]
    pub unsafe fn call_PreSerialized_ptr(self, __ptr: *mut PreSerialized) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PreSerialized_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProtocolError> {
    #[inline]
    pub unsafe fn call_ProtocolError_ptr(self, __ptr: *mut ProtocolError) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProtocolError_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Response> {
    #[inline]
    pub unsafe fn call_Response_ptr(self, __ptr: *mut Response) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Response_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DeferredMessage> {
    #[inline]
    pub unsafe fn call_DeferredMessage_ptr(self, __ptr: *mut DeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeferredMessage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DomainDispatcher_WeakPtr> {
    #[inline]
    pub unsafe fn call_WeakPtr_ptr(self, __ptr: *mut DomainDispatcher_WeakPtr) {
        if !__ptr.is_null() {
            DomainDispatcher_WeakPtr::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DomainDispatcher> {
    #[inline]
    pub unsafe fn call_DomainDispatcher_ptr(self, __ptr: *mut DomainDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainDispatcher_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IncomingDeferredMessage> {
    #[inline]
    pub unsafe fn call_IncomingDeferredMessage_ptr(self, __ptr: *mut IncomingDeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncomingDeferredMessage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OutgoingDeferredMessage> {
    #[inline]
    pub unsafe fn call_OutgoingDeferredMessage_ptr(self, __ptr: *mut OutgoingDeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OutgoingDeferredMessage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ParserHandler> {
    #[inline]
    pub unsafe fn call_ParserHandler_ptr(self, __ptr: *mut ParserHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParserHandler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Serializable> {
    #[inline]
    pub unsafe fn call_Serializable_ptr(self, __ptr: *mut Serializable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Serializable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BigIntMirror> {
    #[inline]
    pub unsafe fn call_BigIntMirror_ptr(self, __ptr: *mut BigIntMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BigIntMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_EmptyStringBuffer_ptr(self, __ptr: *mut EmptyStringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmptyStringBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FunctionMirror> {
    #[inline]
    pub unsafe fn call_FunctionMirror_ptr(self, __ptr: *mut FunctionMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_HeapSnapshotProgress_ptr(self, __ptr: *mut HeapSnapshotProgress) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotProgress_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_InspectableHeapObject_ptr(self, __ptr: *mut InspectableHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectableHeapObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LocationMirror> {
    #[inline]
    pub unsafe fn call_LocationMirror_ptr(self, __ptr: *mut LocationMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocationMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NumberMirror> {
    #[inline]
    pub unsafe fn call_NumberMirror_ptr(self, __ptr: *mut NumberMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NumberMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ObjectMirror> {
    #[inline]
    pub unsafe fn call_ObjectMirror_ptr(self, __ptr: *mut ObjectMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PrimitiveValueMirror> {
    #[inline]
    pub unsafe fn call_PrimitiveValueMirror_ptr(self, __ptr: *mut PrimitiveValueMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrimitiveValueMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringBuffer16> {
    #[inline]
    pub unsafe fn call_StringBuffer16_ptr(self, __ptr: *mut StringBuffer16) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer16_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringBuffer8> {
    #[inline]
    pub unsafe fn call_StringBuffer8_ptr(self, __ptr: *mut StringBuffer8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer8_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SymbolMirror> {
    #[inline]
    pub unsafe fn call_SymbolMirror_ptr(self, __ptr: *mut SymbolMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SymbolMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AsyncStackTrace> {
    #[inline]
    pub unsafe fn call_AsyncStackTrace_ptr(self, __ptr: *mut AsyncStackTrace) {
        if !__ptr.is_null() {
            AsyncStackTrace::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DeepSerializationResult> {
    #[inline]
    pub unsafe fn call_DeepSerializationResult_ptr(self, __ptr: *mut DeepSerializationResult) {
        if !__ptr.is_null() {
            DeepSerializationResult::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DeepSerializedValue> {
    #[inline]
    pub unsafe fn __Cr_call_DeepSerializedValue_ptr_const_81b43(self, __ptr: *mut DeepSerializedValue) {
        if !__ptr.is_null() {
            DeepSerializedValue::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DisassemblyCollectorImpl> {
    #[inline]
    pub unsafe fn call_DisassemblyCollectorImpl_ptr(self, __ptr: *mut DisassemblyCollectorImpl) {
        if !__ptr.is_null() {
            DisassemblyCollectorImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<InjectedScript_ProtocolPromiseHandler> {
    #[inline]
    pub unsafe fn call_ProtocolPromiseHandler_ptr(self, __ptr: *mut InjectedScript_ProtocolPromiseHandler) {
        if !__ptr.is_null() {
            InjectedScript_ProtocolPromiseHandler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<InspectedContext_ContextCollectedCallbacks> {
    #[inline]
    pub unsafe fn call_ContextCollectedCallbacks_ptr(self, __ptr: *mut InspectedContext_ContextCollectedCallbacks) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectedContext_ContextCollectedCallbacks_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InspectedContext> {
    #[inline]
    pub unsafe fn call_InspectedContext_ptr(self, __ptr: *mut InspectedContext) {
        if !__ptr.is_null() {
            InspectedContext::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StringBuffer> {
    #[inline]
    pub unsafe fn call_StringBuffer_ptr(self, __ptr: *mut StringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8Console_CommandLineAPIScope> {
    #[inline]
    pub unsafe fn call_CommandLineAPIScope_ptr(self, __ptr: *mut V8Console_CommandLineAPIScope) {
        if !__ptr.is_null() {
            V8Console_CommandLineAPIScope::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8ConsoleAgentImpl> {
    #[inline]
    pub unsafe fn call_V8ConsoleAgentImpl_ptr(self, __ptr: *mut V8ConsoleAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8ConsoleAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8ConsoleMessage> {
    #[inline]
    pub unsafe fn call_V8ConsoleMessage_ptr(self, __ptr: *mut V8ConsoleMessage) {
        if !__ptr.is_null() {
            V8ConsoleMessage::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8ConsoleMessageStorage> {
    #[inline]
    pub unsafe fn call_V8ConsoleMessageStorage_ptr(self, __ptr: *mut V8ConsoleMessageStorage) {
        if !__ptr.is_null() {
            V8ConsoleMessageStorage::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8Debugger> {
    #[inline]
    pub unsafe fn call_V8Debugger_ptr(self, __ptr: *mut V8Debugger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8Debugger_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8DebuggerAgentImpl> {
    #[inline]
    pub unsafe fn call_V8DebuggerAgentImpl_ptr(self, __ptr: *mut V8DebuggerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8DebuggerAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8DebuggerScript> {
    #[inline]
    pub unsafe fn call_V8DebuggerScript_ptr(self, __ptr: *mut V8DebuggerScript) {
        if !__ptr.is_null() {
            V8DebuggerScript::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8HeapProfilerAgentImpl_GCTask> {
    #[inline]
    pub unsafe fn __Cr_call_GCTask_ptr_const_b422f(self, __ptr: *mut V8HeapProfilerAgentImpl_GCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImpl_GCTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8HeapProfilerAgentImpl_HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_HeapSnapshotTask_ptr(self, __ptr: *mut V8HeapProfilerAgentImpl_HeapSnapshotTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImpl_HeapSnapshotTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8HeapProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_V8HeapProfilerAgentImpl_ptr(self, __ptr: *mut V8HeapProfilerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8Inspector> {
    #[inline]
    pub unsafe fn call_V8Inspector_ptr(self, __ptr: *mut V8Inspector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8Inspector_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8InspectorImpl_EvaluateScope_CancelToken> {
    #[inline]
    pub unsafe fn call_CancelToken_ptr(self, __ptr: *mut V8InspectorImpl_EvaluateScope_CancelToken) {
        if !__ptr.is_null() {
            V8InspectorImpl_EvaluateScope_CancelToken::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8InspectorImpl_EvaluateScope_TerminateTask> {
    #[inline]
    pub unsafe fn call_TerminateTask_ptr(self, __ptr: *mut V8InspectorImpl_EvaluateScope_TerminateTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorImpl_EvaluateScope_TerminateTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8InspectorSession_Inspectable> {
    #[inline]
    pub unsafe fn __Cr_call_Inspectable_ptr_const_02d05(self, __ptr: *mut V8InspectorSession_Inspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSession_Inspectable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_V8InspectorSession_ptr(self, __ptr: *mut V8InspectorSession) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSession_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_V8InspectorSessionImpl_ptr(self, __ptr: *mut V8InspectorSessionImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8ProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_V8ProfilerAgentImpl_ptr(self, __ptr: *mut V8ProfilerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8ProfilerAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8Regex> {
    #[inline]
    pub unsafe fn call_V8Regex_ptr(self, __ptr: *mut V8Regex) {
        if !__ptr.is_null() {
            V8Regex::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<V8RuntimeAgentImpl> {
    #[inline]
    pub unsafe fn call_V8RuntimeAgentImpl_ptr(self, __ptr: *mut V8RuntimeAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8RuntimeAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8SchemaAgentImpl> {
    #[inline]
    pub unsafe fn call_V8SchemaAgentImpl_ptr(self, __ptr: *mut V8SchemaAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8SchemaAgentImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8StackTrace> {
    #[inline]
    pub unsafe fn call_V8StackTrace_ptr(self, __ptr: *mut V8StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTrace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_V8StackTraceImpl_ptr(self, __ptr: *mut V8StackTraceImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ValueMirror> {
    #[inline]
    pub unsafe fn call_ValueMirror_ptr(self, __ptr: *mut ValueMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValueMirror_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WrapOptions> {
    #[inline]
    pub unsafe fn call_WrapOptions_ptr(self, __ptr: *mut WrapOptions) {
        if !__ptr.is_null() {
            WrapOptions::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BinaryValue> {
    #[inline]
    pub unsafe fn call_BinaryValue_ptr(self, __ptr: *mut BinaryValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BinaryValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConsoleMessage> {
    #[inline]
    pub unsafe fn call_ConsoleMessage_ptr(self, __ptr: *mut ConsoleMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConsoleMessage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_9f4a0(self, __ptr: *mut DomainDispatcherImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainDispatcherImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SearchMatch> {
    #[inline]
    pub unsafe fn __Cr_call_SearchMatch_ptr_const_bfbce(self, __ptr: *mut SearchMatch) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SearchMatch_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BreakLocation> {
    #[inline]
    pub unsafe fn call_BreakLocation_ptr(self, __ptr: *mut BreakLocation) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakLocation_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CallFrame> {
    #[inline]
    pub unsafe fn __Cr_call_CallFrame_ptr_const_88e1f(self, __ptr: *mut CallFrame) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallFrame_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugSymbols> {
    #[inline]
    pub unsafe fn call_DebugSymbols_ptr(self, __ptr: *mut DebugSymbols) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugSymbols_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_61a55(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl_vtable))
                .delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Location> {
    #[inline]
    pub unsafe fn call_Location_ptr(self, __ptr: *mut Location) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Location_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LocationRange> {
    #[inline]
    pub unsafe fn call_LocationRange_ptr(self, __ptr: *mut LocationRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocationRange_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn call_ResolvedBreakpoint_ptr(self, __ptr: *mut ResolvedBreakpoint) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ResolvedBreakpoint_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Scope> {
    #[inline]
    pub unsafe fn call_Scope_ptr(self, __ptr: *mut Scope) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Scope_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptPosition> {
    #[inline]
    pub unsafe fn call_ScriptPosition_ptr(self, __ptr: *mut ScriptPosition) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptPosition_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Debugger::SearchMatch> {
    #[inline]
    pub unsafe fn __Cr_call_SearchMatch_ptr_const_b4304(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Debugger::SearchMatch,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Debugger::SearchMatch_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl __Cr_default_delete_b7b17<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn call_WasmDisassemblyChunk_ptr(self, __ptr: *mut WasmDisassemblyChunk) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmDisassemblyChunk_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DictionaryValue> {
    #[inline]
    pub unsafe fn call_DictionaryValue_ptr(self, __ptr: *mut DictionaryValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DictionaryValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FundamentalValue> {
    #[inline]
    pub unsafe fn call_FundamentalValue_ptr(self, __ptr: *mut FundamentalValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FundamentalValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_CollectGarbageCallback> {
    #[inline]
    pub unsafe fn call_CollectGarbageCallback_ptr(self, __ptr: *mut Backend_CollectGarbageCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_CollectGarbageCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_TakeHeapSnapshotCallback> {
    #[inline]
    pub unsafe fn call_TakeHeapSnapshotCallback_ptr(self, __ptr: *mut Backend_TakeHeapSnapshotCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_TakeHeapSnapshotCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CollectGarbageCallbackImpl> {
    #[inline]
    pub unsafe fn call_CollectGarbageCallbackImpl_ptr(self, __ptr: *mut CollectGarbageCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectGarbageCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_6bd92(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr
                as *const *const crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl_vtable))
                .delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn call_SamplingHeapProfile_ptr(self, __ptr: *mut SamplingHeapProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfile_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn call_SamplingHeapProfileNode_ptr(self, __ptr: *mut SamplingHeapProfileNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfileNode_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn call_SamplingHeapProfileSample_ptr(self, __ptr: *mut SamplingHeapProfileSample) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfileSample_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TakeHeapSnapshotCallbackImpl> {
    #[inline]
    pub unsafe fn call_TakeHeapSnapshotCallbackImpl_ptr(self, __ptr: *mut TakeHeapSnapshotCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TakeHeapSnapshotCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ListValue> {
    #[inline]
    pub unsafe fn call_ListValue_ptr(self, __ptr: *mut ListValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Object> {
    #[inline]
    pub unsafe fn call_Object_ptr(self, __ptr: *mut Object) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Object_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CoverageRange> {
    #[inline]
    pub unsafe fn call_CoverageRange_ptr(self, __ptr: *mut CoverageRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CoverageRange_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_9c118(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl_vtable))
                .delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FunctionCoverage> {
    #[inline]
    pub unsafe fn call_FunctionCoverage_ptr(self, __ptr: *mut FunctionCoverage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionCoverage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PositionTickInfo> {
    #[inline]
    pub unsafe fn call_PositionTickInfo_ptr(self, __ptr: *mut PositionTickInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PositionTickInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Profile> {
    #[inline]
    pub unsafe fn call_Profile_ptr(self, __ptr: *mut Profile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Profile_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfileNode> {
    #[inline]
    pub unsafe fn call_ProfileNode_ptr(self, __ptr: *mut ProfileNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfileNode_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptCoverage> {
    #[inline]
    pub unsafe fn call_ScriptCoverage_ptr(self, __ptr: *mut ScriptCoverage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptCoverage_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AwaitPromiseCallbackImpl> {
    #[inline]
    pub unsafe fn call_AwaitPromiseCallbackImpl_ptr(self, __ptr: *mut AwaitPromiseCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AwaitPromiseCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_AwaitPromiseCallback> {
    #[inline]
    pub unsafe fn call_AwaitPromiseCallback_ptr(self, __ptr: *mut Backend_AwaitPromiseCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_AwaitPromiseCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_CallFunctionOnCallback> {
    #[inline]
    pub unsafe fn call_CallFunctionOnCallback_ptr(self, __ptr: *mut Backend_CallFunctionOnCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_CallFunctionOnCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_EvaluateCallback> {
    #[inline]
    pub unsafe fn call_EvaluateCallback_ptr(self, __ptr: *mut Backend_EvaluateCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_EvaluateCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_RunScriptCallback> {
    #[inline]
    pub unsafe fn call_RunScriptCallback_ptr(self, __ptr: *mut Backend_RunScriptCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_RunScriptCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Backend_TerminateExecutionCallback> {
    #[inline]
    pub unsafe fn call_TerminateExecutionCallback_ptr(self, __ptr: *mut Backend_TerminateExecutionCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Backend_TerminateExecutionCallback_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CallArgument> {
    #[inline]
    pub unsafe fn call_CallArgument_ptr(self, __ptr: *mut CallArgument) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallArgument_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Runtime::CallFrame> {
    #[inline]
    pub unsafe fn __Cr_call_CallFrame_ptr_const_47b58(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Runtime::CallFrame,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Runtime::CallFrame_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl __Cr_default_delete_b7b17<CallFunctionOnCallbackImpl> {
    #[inline]
    pub unsafe fn call_CallFunctionOnCallbackImpl_ptr(self, __ptr: *mut CallFunctionOnCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallFunctionOnCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CustomPreview> {
    #[inline]
    pub unsafe fn call_CustomPreview_ptr(self, __ptr: *mut CustomPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomPreview_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Runtime::DeepSerializedValue> {
    #[inline]
    pub unsafe fn __Cr_call_DeepSerializedValue_ptr_const_79927(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Runtime::DeepSerializedValue,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeepSerializedValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_12495(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl_vtable))
                .delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EntryPreview> {
    #[inline]
    pub unsafe fn call_EntryPreview_ptr(self, __ptr: *mut EntryPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EntryPreview_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EvaluateCallbackImpl> {
    #[inline]
    pub unsafe fn call_EvaluateCallbackImpl_ptr(self, __ptr: *mut EvaluateCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EvaluateCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExceptionDetails> {
    #[inline]
    pub unsafe fn call_ExceptionDetails_ptr(self, __ptr: *mut ExceptionDetails) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExceptionDetails_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn call_ExecutionContextDescription_ptr(self, __ptr: *mut ExecutionContextDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecutionContextDescription_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn call_InternalPropertyDescriptor_ptr(self, __ptr: *mut InternalPropertyDescriptor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InternalPropertyDescriptor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ObjectPreview> {
    #[inline]
    pub unsafe fn call_ObjectPreview_ptr(self, __ptr: *mut ObjectPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectPreview_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn call_PrivatePropertyDescriptor_ptr(self, __ptr: *mut PrivatePropertyDescriptor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrivatePropertyDescriptor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Runtime::PropertyDescriptor> {
    #[inline]
    pub unsafe fn __Cr_call_PropertyDescriptor_ptr_const_ef003(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Runtime::PropertyDescriptor,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyDescriptor_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PropertyPreview> {
    #[inline]
    pub unsafe fn call_PropertyPreview_ptr(self, __ptr: *mut PropertyPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyPreview_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RemoteObject> {
    #[inline]
    pub unsafe fn __Cr_call_RemoteObject_ptr_const_eca90(self, __ptr: *mut RemoteObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RemoteObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RunScriptCallbackImpl> {
    #[inline]
    pub unsafe fn call_RunScriptCallbackImpl_ptr(self, __ptr: *mut RunScriptCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunScriptCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SerializationOptions> {
    #[inline]
    pub unsafe fn call_SerializationOptions_ptr(self, __ptr: *mut SerializationOptions) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SerializationOptions_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StackTrace> {
    #[inline]
    pub unsafe fn call_StackTrace_ptr(self, __ptr: *mut StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTrace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StackTraceId> {
    #[inline]
    pub unsafe fn call_StackTraceId_ptr(self, __ptr: *mut StackTraceId) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTraceId_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TerminateExecutionCallbackImpl> {
    #[inline]
    pub unsafe fn call_TerminateExecutionCallbackImpl_ptr(self, __ptr: *mut TerminateExecutionCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TerminateExecutionCallbackImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Domain> {
    #[inline]
    pub unsafe fn __Cr_call_Domain_ptr_const_25079(self, __ptr: *mut Domain) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Domain_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Schema::Domain> {
    #[inline]
    pub unsafe fn __Cr_call_Domain_ptr_const_5ca49(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Schema::Domain,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Schema::Domain_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn __Cr_call_DomainDispatcherImpl_ptr_const_5939e(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl_vtable))
                .delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringValue> {
    #[inline]
    pub unsafe fn call_StringValue_ptr(self, __ptr: *mut StringValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringValue_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Value> {
    #[inline]
    pub unsafe fn call_Value_ptr(self, __ptr: *mut Value) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Value_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_c09b7<[u8; 0]> {
    #[inline]
    pub unsafe fn new_u8_0(p1: __Cr_default_delete_c09b7<[u8; 0]>) -> Self {
        Self { _empty: 0, _of: std::marker::PhantomData }
    }
}

impl __Cr_default_delete_c09b7<[OptimizingCompileTaskState; 0]> {
    #[inline]
    pub unsafe fn call_OptimizingCompileTaskState_0(self, __ptr: *mut OptimizingCompileTaskState) {
        if !__ptr.is_null() {
            rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for unique_ptr_State_ptr_382b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_State_ptr_382b) { unique_ptr_State_ptr_382b::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b9cf3<BasicTimeZone> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b9cf3<BasicTimeZone>) {
        __Cr_unique_ptr_b9cf3::<BasicTimeZone>::__Cr_dtor_e6d62(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_b9cf3<RegisterConfiguration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b9cf3<RegisterConfiguration>) {
        __Cr_unique_ptr_b9cf3::<RegisterConfiguration>::__Cr_dtor_5b4ed(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Heap_f7447 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Heap_f7447) { __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(this) }
}

impl rt::Destroy for unique_ptr_Visitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Visitor) { unique_ptr_Visitor::__Cr_dtor_20e83(this) }
}

impl rt::Destroy for unique_ptr_ConcurrentMarkingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConcurrentMarkingTask) {
        unique_ptr_ConcurrentMarkingTask::__Cr_dtor_80adc(this)
    }
}

impl rt::Destroy for unique_ptr_ConcurrentSweepTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConcurrentSweepTask) {
        unique_ptr_ConcurrentSweepTask::__Cr_dtor_5a996(this)
    }
}

impl rt::Destroy for unique_ptr_FreeHandlerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FreeHandlerBase) { unique_ptr_FreeHandlerBase::__Cr_dtor_05feb(this) }
}

impl rt::Destroy for unique_ptr_VerificationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_VerificationVisitor) {
        unique_ptr_VerificationVisitor::__Cr_dtor_59477(this)
    }
}

impl rt::Destroy for unique_ptr_BaseSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BaseSpace) { unique_ptr_BaseSpace::__Cr_dtor_f4c7a(this) }
}

impl rt::Destroy for unique_ptr_CompactionWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompactionWorklists) {
        unique_ptr_CompactionWorklists::__Cr_dtor_a69c5(this)
    }
}

impl rt::Destroy for unique_ptr_ConcurrentMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConcurrentMarkingVisitor) {
        unique_ptr_ConcurrentMarkingVisitor::__Cr_dtor_0aa74(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_GCTask_c9275 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_GCTask_c9275) { __Cr_unique_ptr_GCTask_c9275::__Cr_dtor_00a96(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Heap_aa969 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Heap_aa969) { __Cr_unique_ptr_Heap_aa969::__Cr_dtor_d3e37(this) }
}

impl rt::Destroy for unique_ptr_LargePageSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LargePageSpace) { unique_ptr_LargePageSpace::__Cr_dtor_16bc1(this) }
}

impl rt::Destroy for unique_ptr_Marker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Marker) { unique_ptr_Marker::__Cr_dtor_11564(this) }
}

impl rt::Destroy for unique_ptr_IncrementalMarkingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncrementalMarkingTask) {
        unique_ptr_IncrementalMarkingTask::__Cr_dtor_41cc9(this)
    }
}

impl rt::Destroy for unique_ptr_MarkingStateBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MarkingStateBase) { unique_ptr_MarkingStateBase::__Cr_dtor_aaf88(this) }
}

impl rt::Destroy for unique_ptr_MetricRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MetricRecorder) { unique_ptr_MetricRecorder::__Cr_dtor_730cc(this) }
}

impl rt::Destroy for unique_ptr_NormalPageSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NormalPageSpace) { unique_ptr_NormalPageSpace::__Cr_dtor_1330b(this) }
}

impl rt::Destroy for unique_ptr_PageMemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PageMemoryRegion) { unique_ptr_PageMemoryRegion::__Cr_dtor_2e208(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<SlotSet, BasePage_SlotSetDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<SlotSet, BasePage_SlotSetDeleter>) {
        <__Cr_unique_ptr_b539b<SlotSet, BasePage_SlotSetDeleter>>::__Cr_dtor_72191(this)
    }
}

impl rt::Destroy for unique_ptr_IncrementalSweepTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncrementalSweepTask) {
        unique_ptr_IncrementalSweepTask::__Cr_dtor_66e61(this)
    }
}

impl rt::Destroy for unique_ptr_WeakCallbackJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeakCallbackJobTask) {
        unique_ptr_WeakCallbackJobTask::__Cr_dtor_453ca(this)
    }
}

impl rt::Destroy for unique_ptr_ActiveSystemPages {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ActiveSystemPages) { unique_ptr_ActiveSystemPages::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_IncrementalMarkingSchedule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncrementalMarkingSchedule) {
        unique_ptr_IncrementalMarkingSchedule::__Cr_dtor_e449d(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Local_73533 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Local_73533) { __Cr_unique_ptr_Local_73533::__Cr_dtor_c2d37(this) }
}

impl rt::Destroy for unique_ptr_8dff {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8dff) { unique_ptr_8dff::__Cr_dtor_c1ecd(this) }
}

impl rt::Destroy for unique_ptr_BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BreakIterator) { unique_ptr_BreakIterator::__Cr_dtor_8a89f(this) }
}

impl rt::Destroy for unique_ptr_Calendar {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Calendar) { unique_ptr_Calendar::__Cr_dtor_0a303(this) }
}

impl rt::Destroy for unique_ptr_Collator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Collator) { unique_ptr_Collator::__Cr_dtor_2bcc4(this) }
}

impl rt::Destroy for unique_ptr_DateIntervalFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DateIntervalFormat) { unique_ptr_DateIntervalFormat::__Cr_dtor_1735e(this) }
}

impl rt::Destroy for unique_ptr_DateTimePatternGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DateTimePatternGenerator) {
        unique_ptr_DateTimePatternGenerator::__Cr_dtor_bd626(this)
    }
}

impl rt::Destroy for unique_ptr_ListFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ListFormatter) { unique_ptr_ListFormatter::__Cr_dtor_28f3e(this) }
}

impl rt::Destroy for unique_ptr_Locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Locale) { unique_ptr_Locale::__Cr_dtor_2ae43(this) }
}

impl rt::Destroy for unique_ptr_NumberingSystem {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NumberingSystem) { unique_ptr_NumberingSystem::__Cr_dtor_c6501(this) }
}

impl rt::Destroy for unique_ptr_PluralRules {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PluralRules) { unique_ptr_PluralRules::__Cr_dtor_09e5f(this) }
}

impl rt::Destroy for unique_ptr_SimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SimpleDateFormat) { unique_ptr_SimpleDateFormat::__Cr_dtor_0fcda(this) }
}

impl rt::Destroy for unique_ptr_StringEnumeration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringEnumeration) { unique_ptr_StringEnumeration::__Cr_dtor_702af(this) }
}

impl rt::Destroy for unique_ptr_TimeZone {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TimeZone) { unique_ptr_TimeZone::__Cr_dtor_a705e(this) }
}

impl rt::Destroy for unique_ptr_i32_ptr_37ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i32_ptr_37ba) { unique_ptr_i32_ptr_37ba::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_i32_ptr_9071 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i32_ptr_9071) { unique_ptr_i32_ptr_9071::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr___empty_state_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr___empty_state_i8) { unique_ptr___empty_state_i8::__Cr_dtor_91afa(this) }
}

impl rt::Destroy for unique_ptr_56e7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_56e7) { unique_ptr_56e7::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4ed7_04ed7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4ed7_04ed7) { __Cr_unique_ptr_4ed7_04ed7::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8323_98323 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8323_98323) { __Cr_unique_ptr_8323_98323::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d8fc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d8fc) { unique_ptr_d8fc::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_2343_02343 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_2343_02343) { __Cr_unique_ptr_2343_02343::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_65c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_65c0) { unique_ptr_65c0::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_5a5c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5a5c) { unique_ptr_5a5c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_e485 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e485) { unique_ptr_e485::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_566b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_566b) { unique_ptr_566b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_0189 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0189) { unique_ptr_0189::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d1e6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d1e6) { unique_ptr_d1e6::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_eb5a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_eb5a) { unique_ptr_eb5a::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_15a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_15a5) { unique_ptr_15a5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_fd45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fd45) { unique_ptr_fd45::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_fccb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fccb) { unique_ptr_fccb::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_0ac8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0ac8) { unique_ptr_0ac8::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for __Cr_unique_ptr_66d9_766d9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_66d9_766d9) { __Cr_unique_ptr_66d9_766d9::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_bec8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bec8) { unique_ptr_bec8::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_d2a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d2a7) { unique_ptr_d2a7::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_c12b_0c12b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_c12b_0c12b) { __Cr_unique_ptr_c12b_0c12b::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_776d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_776d) { unique_ptr_776d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_522f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_522f) { unique_ptr_522f::__Cr_dtor_0c0b6(this) }
}

impl rt::Destroy for unique_ptr_4fc3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4fc3) { unique_ptr_4fc3::__Cr_dtor_d81ce(this) }
}

impl rt::Destroy for unique_ptr_77ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_77ae) { unique_ptr_77ae::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_1bac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1bac) { unique_ptr_1bac::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_f396 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f396) { unique_ptr_f396::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_18b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_18b4) { unique_ptr_18b4::__Cr_dtor_3dc94(this) }
}

impl rt::Destroy for unique_ptr_b30e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b30e) { unique_ptr_b30e::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_bb24_fbb24 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_bb24_fbb24) { __Cr_unique_ptr_bb24_fbb24::__Cr_dtor_9b114(this) }
}

impl rt::Destroy for unique_ptr_4897 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4897) { unique_ptr_4897::__Cr_dtor_2389c(this) }
}

impl rt::Destroy for unique_ptr_f7c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f7c5) { unique_ptr_f7c5::__Cr_dtor_dd411(this) }
}

impl rt::Destroy for unique_ptr_06b5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_06b5) { unique_ptr_06b5::__Cr_dtor_dd411(this) }
}

impl rt::Destroy for unique_ptr_99d5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_99d5) { unique_ptr_99d5::__Cr_dtor_dd411(this) }
}

impl rt::Destroy for unique_ptr_1996 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1996) { unique_ptr_1996::__Cr_dtor_5a5fb(this) }
}

impl rt::Destroy for unique_ptr_0ee4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0ee4) { unique_ptr_0ee4::__Cr_dtor_1d0da(this) }
}

impl rt::Destroy for unique_ptr_77d9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_77d9) { unique_ptr_77d9::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_d675 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d675) { unique_ptr_d675::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_78c7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_78c7) { unique_ptr_78c7::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_0aaa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0aaa) { unique_ptr_0aaa::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_899c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_899c) { unique_ptr_899c::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_225d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_225d) { unique_ptr_225d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4763_94763 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4763_94763) { __Cr_unique_ptr_4763_94763::__Cr_dtor_55139(this) }
}

impl rt::Destroy for unique_ptr_d8f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d8f8) { unique_ptr_d8f8::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b348 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b348) { unique_ptr_b348::__Cr_dtor_bea72(this) }
}

impl rt::Destroy for unique_ptr_8c99 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8c99) { unique_ptr_8c99::__Cr_dtor_95001(this) }
}

impl rt::Destroy for __Cr_unique_ptr_997c_f997c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_997c_f997c) { __Cr_unique_ptr_997c_f997c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_7d93_a7d93 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_7d93_a7d93) { __Cr_unique_ptr_7d93_a7d93::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_54b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_54b9) { unique_ptr_54b9::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_4ab5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4ab5) { unique_ptr_4ab5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b541 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b541) { unique_ptr_b541::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_5676 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5676) { unique_ptr_5676::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_71ee_771ee {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_71ee_771ee) { __Cr_unique_ptr_71ee_771ee::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_50f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_50f4) { unique_ptr_50f4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_cc8b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cc8b) { unique_ptr_cc8b::__Cr_dtor_a9595(this) }
}

impl rt::Destroy for unique_ptr_c6e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c6e8) { unique_ptr_c6e8::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_43da {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_43da) { unique_ptr_43da::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_51e6_851e6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_51e6_851e6) { __Cr_unique_ptr_51e6_851e6::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c40c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c40c) { unique_ptr_c40c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_41e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_41e5) { unique_ptr_41e5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_6316 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6316) { unique_ptr_6316::__Cr_dtor_b6919(this) }
}

impl rt::Destroy for unique_ptr_b081 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b081) { unique_ptr_b081::__Cr_dtor_1a8d2(this) }
}

impl rt::Destroy for unique_ptr_a459 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a459) { unique_ptr_a459::__Cr_dtor_b6919(this) }
}

impl rt::Destroy for unique_ptr_946e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_946e) { unique_ptr_946e::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_597c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_597c) { unique_ptr_597c::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_968b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_968b) { unique_ptr_968b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_8e08 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8e08) { unique_ptr_8e08::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_aadf {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_aadf) { unique_ptr_aadf::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_516c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_516c) { unique_ptr_516c::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_1e5d_51e5d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_1e5d_51e5d) { __Cr_unique_ptr_1e5d_51e5d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_4a08 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4a08) { unique_ptr_4a08::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_581d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_581d) { unique_ptr_581d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_6590 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6590) { unique_ptr_6590::__Cr_dtor_9742d(this) }
}

impl rt::Destroy for unique_ptr_3ffe {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3ffe) { unique_ptr_3ffe::__Cr_dtor_6aaac(this) }
}

impl rt::Destroy for unique_ptr_6f2d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6f2d) { unique_ptr_6f2d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_c12f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c12f) { unique_ptr_c12f::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_cc48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cc48) { unique_ptr_cc48::__Cr_dtor_5d634(this) }
}

impl rt::Destroy for unique_ptr_e462 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e462) { unique_ptr_e462::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_e59c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e59c) { unique_ptr_e59c::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_c59f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c59f) { unique_ptr_c59f::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_b065 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b065) { unique_ptr_b065::__Cr_dtor_55139(this) }
}

impl rt::Destroy for __Cr_unique_ptr_e8c8_7e8c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_e8c8_7e8c8) { __Cr_unique_ptr_e8c8_7e8c8::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_3910 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3910) { unique_ptr_3910::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_e94c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e94c) { unique_ptr_e94c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_cb6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cb6c) { unique_ptr_cb6c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_3bf1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3bf1) { unique_ptr_3bf1::__Cr_dtor_500f5(this) }
}

impl rt::Destroy for unique_ptr_5884 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5884) { unique_ptr_5884::__Cr_dtor_d38b8(this) }
}

impl rt::Destroy for unique_ptr_09f2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_09f2) { unique_ptr_09f2::__Cr_dtor_43128(this) }
}

impl rt::Destroy for unique_ptr_6359 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6359) { unique_ptr_6359::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_f618 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f618) { unique_ptr_f618::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_ce7e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ce7e) { unique_ptr_ce7e::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_b7b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b7b0) { unique_ptr_b7b0::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_8ecb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8ecb) { unique_ptr_8ecb::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_1240 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1240) { unique_ptr_1240::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_9c46 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9c46) { unique_ptr_9c46::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_f025 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f025) { unique_ptr_f025::__Cr_dtor_83ae8(this) }
}

impl rt::Destroy for unique_ptr_676a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_676a) { unique_ptr_676a::__Cr_dtor_7b5d6(this) }
}

impl rt::Destroy for unique_ptr_7715 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7715) { unique_ptr_7715::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_bc70 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bc70) { unique_ptr_bc70::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_43ca {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_43ca) { unique_ptr_43ca::__Cr_dtor_fe20c(this) }
}

impl rt::Destroy for unique_ptr_7f9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7f9d) { unique_ptr_7f9d::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_763f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_763f) { unique_ptr_763f::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_0af6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0af6) { unique_ptr_0af6::__Cr_dtor_1451f(this) }
}

impl rt::Destroy for unique_ptr_9847 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9847) { unique_ptr_9847::__Cr_dtor_641b0(this) }
}

impl rt::Destroy for unique_ptr_e32c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e32c) { unique_ptr_e32c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_609d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_609d) { unique_ptr_609d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c024 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c024) { unique_ptr_c024::__Cr_dtor_abd26(this) }
}

impl rt::Destroy for __Cr_unique_ptr_e8c8_fe8c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_e8c8_fe8c8) { __Cr_unique_ptr_e8c8_fe8c8::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_43f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_43f6) { unique_ptr_43f6::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_182b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_182b) { unique_ptr_182b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_c76d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c76d) { unique_ptr_c76d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8618_28618 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8618_28618) { __Cr_unique_ptr_8618_28618::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_9534 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9534) { unique_ptr_9534::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_1f56 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1f56) { unique_ptr_1f56::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_81a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_81a5) { unique_ptr_81a5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_6bb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6bb9) { unique_ptr_6bb9::__Cr_dtor_96b0f(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6fe7_d6fe7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6fe7_d6fe7) { __Cr_unique_ptr_6fe7_d6fe7::__Cr_dtor_96b0f(this) }
}

impl rt::Destroy for unique_ptr_2284 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2284) { unique_ptr_2284::__Cr_dtor_96b0f(this) }
}

impl rt::Destroy for unique_ptr_5fbc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5fbc) { unique_ptr_5fbc::__Cr_dtor_96b0f(this) }
}

impl rt::Destroy for unique_ptr_4ef3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4ef3) { unique_ptr_4ef3::__Cr_dtor_96b0f(this) }
}

impl rt::Destroy for unique_ptr_2a27 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2a27) { unique_ptr_2a27::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c470 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c470) { unique_ptr_c470::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_c792_2c792 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_c792_2c792) { __Cr_unique_ptr_c792_2c792::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_f4b7_5f4b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_f4b7_5f4b7) { __Cr_unique_ptr_f4b7_5f4b7::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_098d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_098d) { unique_ptr_098d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c0d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c0d7) { unique_ptr_c0d7::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_9774 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9774) { unique_ptr_9774::__Cr_dtor_14e9e(this) }
}

impl rt::Destroy for unique_ptr_65db {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_65db) { unique_ptr_65db::__Cr_dtor_3f9c0(this) }
}

impl rt::Destroy for unique_ptr_c243 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c243) { unique_ptr_c243::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_5729 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5729) { unique_ptr_5729::__Cr_dtor_1b66b(this) }
}

impl rt::Destroy for unique_ptr_585b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_585b) { unique_ptr_585b::__Cr_dtor_1b0ea(this) }
}

impl rt::Destroy for unique_ptr_1496 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1496) { unique_ptr_1496::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_abbd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_abbd) { unique_ptr_abbd::__Cr_dtor_382d1(this) }
}

impl rt::Destroy for unique_ptr_86e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_86e3) { unique_ptr_86e3::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_ebb4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ebb4) { unique_ptr_ebb4::__Cr_dtor_60e0d(this) }
}

impl rt::Destroy for unique_ptr_083d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_083d) { unique_ptr_083d::__Cr_dtor_c9317(this) }
}

impl rt::Destroy for unique_ptr_91b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_91b0) { unique_ptr_91b0::__Cr_dtor_1326a(this) }
}

impl rt::Destroy for unique_ptr_fcf1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fcf1) { unique_ptr_fcf1::__Cr_dtor_cc427(this) }
}

impl rt::Destroy for unique_ptr_f20b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f20b) { unique_ptr_f20b::__Cr_dtor_b808d(this) }
}

impl rt::Destroy for unique_ptr_2b6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2b6c) { unique_ptr_2b6c::__Cr_dtor_b808d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_9154_09154 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_9154_09154) { __Cr_unique_ptr_9154_09154::__Cr_dtor_494c7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_cc2b_1cc2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_cc2b_1cc2b) { __Cr_unique_ptr_cc2b_1cc2b::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_c293 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c293) { unique_ptr_c293::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_3555_b991b97f56513555 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3555_b991b97f56513555) {
        __Cr_unique_ptr_3555_b991b97f56513555::__Cr_dtor_2c3a9(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_c12b_1c12b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_c12b_1c12b) { __Cr_unique_ptr_c12b_1c12b::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_2f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2f64) { unique_ptr_2f64::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_5b10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5b10) { unique_ptr_5b10::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_038d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_038d) { unique_ptr_038d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_a416 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a416) { unique_ptr_a416::__Cr_dtor_c5ae3(this) }
}

impl rt::Destroy for unique_ptr_f2c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f2c8) { unique_ptr_f2c8::__Cr_dtor_c5ae3(this) }
}

impl rt::Destroy for unique_ptr_2781 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2781) { unique_ptr_2781::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_2d4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2d4b) { unique_ptr_2d4b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_c2b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c2b7) { unique_ptr_c2b7::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_5944 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5944) { unique_ptr_5944::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_81ab_a81ab {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_81ab_a81ab) { __Cr_unique_ptr_81ab_a81ab::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_a811 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a811) { unique_ptr_a811::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_f73d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f73d) { unique_ptr_f73d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_27b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_27b9) { unique_ptr_27b9::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_178b_4178b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_178b_4178b) { __Cr_unique_ptr_178b_4178b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_6f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6f32) { unique_ptr_6f32::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_9f0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9f0a) { unique_ptr_9f0a::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_67e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_67e3) { unique_ptr_67e3::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_c88d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c88d) { unique_ptr_c88d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_759c_e759c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_759c_e759c) { __Cr_unique_ptr_759c_e759c::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_fe83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fe83) { unique_ptr_fe83::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b617_2b617 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b617_2b617) { __Cr_unique_ptr_b617_2b617::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_9f2c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9f2c) { unique_ptr_9f2c::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_0abd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0abd) { unique_ptr_0abd::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_f93d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f93d) { unique_ptr_f93d::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_d86b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d86b) { unique_ptr_d86b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_fbee {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fbee) { unique_ptr_fbee::__Cr_dtor_0c90f(this) }
}

impl rt::Destroy for unique_ptr_1719 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1719) { unique_ptr_1719::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr___loop_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr___loop_i8) { unique_ptr___loop_i8::__Cr_dtor_10f26(this) }
}

impl rt::Destroy for unique_ptr___node_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr___node_i8) { unique_ptr___node_i8::__Cr_dtor_aaa13(this) }
}

impl rt::Destroy for unique_ptr___state_i8_ptr_3d8a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr___state_i8_ptr_3d8a) {
        unique_ptr___state_i8_ptr_3d8a::__Cr_dtor_492bf(this)
    }
}

impl rt::Destroy for unique_ptr___thread_struct {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr___thread_struct) { unique_ptr___thread_struct::__Cr_dtor_aaf71(this) }
}

impl rt::Destroy for unique_ptr_2a29 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2a29) { unique_ptr_2a29::__Cr_dtor_64c97(this) }
}

impl rt::Destroy for unique_ptr_bdbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bdbe) { unique_ptr_bdbe::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_d35e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d35e) { unique_ptr_d35e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_9d21 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9d21) { unique_ptr_9d21::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_c0e9_8c0e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_c0e9_8c0e9) { __Cr_unique_ptr_c0e9_8c0e9::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for unique_ptr_c2de {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c2de) { unique_ptr_c2de::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_4d60 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4d60) { unique_ptr_4d60::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_19c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_19c8) { unique_ptr_19c8::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_8cd4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8cd4) { unique_ptr_8cd4::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_d598 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d598) { unique_ptr_d598::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_82cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_82cb) { unique_ptr_82cb::__Cr_dtor_0527b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8b37_18b37 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8b37_18b37) { __Cr_unique_ptr_8b37_18b37::__Cr_dtor_f5a81(this) }
}

impl rt::Destroy for unique_ptr_f057 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f057) { unique_ptr_f057::__Cr_dtor_f9d68(this) }
}

impl rt::Destroy for unique_ptr_ddfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ddfa) { unique_ptr_ddfa::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_03cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_03cb) { unique_ptr_03cb::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_295d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_295d) { unique_ptr_295d::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_28d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_28d4) { unique_ptr_28d4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_500e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_500e) { unique_ptr_500e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_34a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_34a6) { unique_ptr_34a6::__Cr_dtor_a0b87(this) }
}

impl rt::Destroy for unique_ptr_5b85 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5b85) { unique_ptr_5b85::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_017f_9017f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_017f_9017f) { __Cr_unique_ptr_017f_9017f::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_a31d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a31d) { unique_ptr_a31d::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_cba8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cba8) { unique_ptr_cba8::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_1328 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1328) { unique_ptr_1328::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_1a91 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1a91) { unique_ptr_1a91::__Cr_dtor_779df(this) }
}

impl rt::Destroy for unique_ptr_6925 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6925) { unique_ptr_6925::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_375e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_375e) { unique_ptr_375e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_4346 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4346) { unique_ptr_4346::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8429_28429 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8429_28429) { __Cr_unique_ptr_8429_28429::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_342a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_342a) { unique_ptr_342a::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_4812 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4812) { unique_ptr_4812::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b609 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b609) { unique_ptr_b609::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_7d60 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7d60) { unique_ptr_7d60::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6888_a6888 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6888_a6888) { __Cr_unique_ptr_6888_a6888::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_7dab {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7dab) { unique_ptr_7dab::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c33c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c33c) { unique_ptr_c33c::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_2874 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2874) { unique_ptr_2874::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_3ac5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3ac5) { unique_ptr_3ac5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6eb9_f6eb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6eb9_f6eb9) { __Cr_unique_ptr_6eb9_f6eb9::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_cd43 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd43) { unique_ptr_cd43::__Cr_dtor_9a2b4(this) }
}

impl rt::Destroy for unique_ptr_f336 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f336) { unique_ptr_f336::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_0e3c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0e3c) { unique_ptr_0e3c::__Cr_dtor_e3e9d(this) }
}

impl rt::Destroy for unique_ptr_3936 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3936) { unique_ptr_3936::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_f795 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f795) { unique_ptr_f795::__Cr_dtor_f0059(this) }
}

impl rt::Destroy for __Cr_unique_ptr_905f_f905f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_905f_f905f) { __Cr_unique_ptr_905f_f905f::__Cr_dtor_f0059(this) }
}

impl rt::Destroy for unique_ptr_5eac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5eac) { unique_ptr_5eac::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_047b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_047b) { unique_ptr_047b::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_8457 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8457) { unique_ptr_8457::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4061_b7728be979bb4061 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4061_b7728be979bb4061) {
        __Cr_unique_ptr_4061_b7728be979bb4061::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_73f7_c73f7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_73f7_c73f7) { __Cr_unique_ptr_73f7_c73f7::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for unique_ptr_0274 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0274) { unique_ptr_0274::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_0eaf {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0eaf) { unique_ptr_0eaf::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_426b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_426b) { unique_ptr_426b::__Cr_dtor_c1fd1(this) }
}

impl rt::Destroy for unique_ptr_c716 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c716) { unique_ptr_c716::__Cr_dtor_4a93f(this) }
}

impl rt::Destroy for unique_ptr_c5dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c5dc) { unique_ptr_c5dc::__Cr_dtor_fdd57(this) }
}

impl rt::Destroy for unique_ptr_a515 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a515) { unique_ptr_a515::__Cr_dtor_3fba9(this) }
}

impl rt::Destroy for unique_ptr_73d9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_73d9) { unique_ptr_73d9::__Cr_dtor_c7009(this) }
}

impl rt::Destroy for unique_ptr_111b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_111b) { unique_ptr_111b::__Cr_dtor_74952(this) }
}

impl rt::Destroy for unique_ptr_6601 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6601) { unique_ptr_6601::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_e32e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e32e) { unique_ptr_e32e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_4861 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4861) { unique_ptr_4861::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_a777 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a777) { unique_ptr_a777::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_7662 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7662) { unique_ptr_7662::__Cr_dtor_21ec5(this) }
}

impl rt::Destroy for unique_ptr_6526 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6526) { unique_ptr_6526::__Cr_dtor_7c88f(this) }
}

impl rt::Destroy for unique_ptr_a821 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a821) { unique_ptr_a821::__Cr_dtor_54c26(this) }
}

impl rt::Destroy for unique_ptr_477b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_477b) { unique_ptr_477b::__Cr_dtor_e83f1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8323_18323 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8323_18323) { __Cr_unique_ptr_8323_18323::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_7944 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7944) { unique_ptr_7944::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c3a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c3a5) { unique_ptr_c3a5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d16c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d16c) { unique_ptr_d16c::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for unique_ptr_6581 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6581) { unique_ptr_6581::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b471 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b471) { unique_ptr_b471::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_bd73 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bd73) { unique_ptr_bd73::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b46c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b46c) { unique_ptr_b46c::__Cr_dtor_5bfce(this) }
}

impl rt::Destroy for unique_ptr_7f6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7f6c) { unique_ptr_7f6c::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_7544 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7544) { unique_ptr_7544::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_50b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_50b2) { unique_ptr_50b2::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_d73f_6d73f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_d73f_6d73f) { __Cr_unique_ptr_d73f_6d73f::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_1365 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1365) { unique_ptr_1365::__Cr_dtor_a7ce1(this) }
}

impl rt::Destroy for unique_ptr_aae5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_aae5) { unique_ptr_aae5::__Cr_dtor_10feb(this) }
}

impl rt::Destroy for unique_ptr_778c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_778c) { unique_ptr_778c::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_9ae0_79ae0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_9ae0_79ae0) { __Cr_unique_ptr_9ae0_79ae0::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_b3ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b3ae) { unique_ptr_b3ae::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_3472 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3472) { unique_ptr_3472::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_85d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_85d2) { unique_ptr_85d2::__Cr_dtor_ba349(this) }
}

impl rt::Destroy for unique_ptr_969b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_969b) { unique_ptr_969b::__Cr_dtor_ba349(this) }
}

impl rt::Destroy for unique_ptr_25a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_25a2) { unique_ptr_25a2::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_a639 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a639) { unique_ptr_a639::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_1007 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1007) { unique_ptr_1007::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_0e62 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0e62) { unique_ptr_0e62::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_e57e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e57e) { unique_ptr_e57e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_33c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_33c8) { unique_ptr_33c8::__Cr_dtor_fcb96(this) }
}

impl rt::Destroy for unique_ptr_9537 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9537) { unique_ptr_9537::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a04f_ba04f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a04f_ba04f) { __Cr_unique_ptr_a04f_ba04f::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_e8d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e8d0) { unique_ptr_e8d0::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_5875 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5875) { unique_ptr_5875::__Cr_dtor_7c88f(this) }
}

impl rt::Destroy for unique_ptr_0a24 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0a24) { unique_ptr_0a24::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d0c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d0c5) { unique_ptr_d0c5::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_34c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_34c8) { unique_ptr_34c8::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_5794 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5794) { unique_ptr_5794::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_3180 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3180) { unique_ptr_3180::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_759b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_759b) { unique_ptr_759b::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_3498 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3498) { unique_ptr_3498::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_fae6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fae6) { unique_ptr_fae6::__Cr_dtor_7c88f(this) }
}

impl rt::Destroy for unique_ptr_f3ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f3ae) { unique_ptr_f3ae::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_e003 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e003) { unique_ptr_e003::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_de10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_de10) { unique_ptr_de10::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_5f38 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5f38) { unique_ptr_5f38::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_6e9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6e9b) { unique_ptr_6e9b::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_1716 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1716) { unique_ptr_1716::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_b35b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b35b) { unique_ptr_b35b::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_863b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_863b) { unique_ptr_863b::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for unique_ptr_9452 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9452) { unique_ptr_9452::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_ea6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ea6c) { unique_ptr_ea6c::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<__tree_node_00c2, __tree_b651___tree_deleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<__tree_node_00c2, __tree_b651___tree_deleter>) {
        <__Cr_unique_ptr_b539b<__tree_node_00c2, __tree_b651___tree_deleter>>::__Cr_dtor_954a1(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_fea1_5fea1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_fea1_5fea1) { __Cr_unique_ptr_fea1_5fea1::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<__tree_node_f711, __tree_52ea___tree_deleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<__tree_node_f711, __tree_52ea___tree_deleter>) {
        <__Cr_unique_ptr_b539b<__tree_node_f711, __tree_52ea___tree_deleter>>::__Cr_dtor_954a1(this)
    }
}

impl rt::Destroy for unique_ptr_faec {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_faec) { unique_ptr_faec::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_c17f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c17f) { unique_ptr_c17f::__Cr_dtor_954a1(this) }
}

impl rt::Destroy for unique_ptr_b5a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b5a4) { unique_ptr_b5a4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<__tree_node_47d6, __tree_1115___tree_deleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<__tree_node_47d6, __tree_1115___tree_deleter>) {
        <__Cr_unique_ptr_b539b<__tree_node_47d6, __tree_1115___tree_deleter>>::__Cr_dtor_954a1(this)
    }
}

impl rt::Destroy for unique_ptr_bef6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bef6) { unique_ptr_bef6::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4b0b_34b0b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4b0b_34b0b) { __Cr_unique_ptr_4b0b_34b0b::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_afa1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_afa1) { unique_ptr_afa1::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_f043 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f043) { unique_ptr_f043::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d557 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d557) { unique_ptr_d557::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_89d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_89d4) { unique_ptr_89d4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6213_26213 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6213_26213) { __Cr_unique_ptr_6213_26213::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<__tree_node_1af7, __tree_af6c___tree_deleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<__tree_node_1af7, __tree_af6c___tree_deleter>) {
        <__Cr_unique_ptr_b539b<__tree_node_1af7, __tree_af6c___tree_deleter>>::__Cr_dtor_954a1(this)
    }
}

impl rt::Destroy for unique_ptr_44a9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_44a9) { unique_ptr_44a9::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_cd51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd51) { unique_ptr_cd51::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_794c_e794c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_794c_e794c) { __Cr_unique_ptr_794c_e794c::__Cr_dtor_18f2c(this) }
}

impl rt::Destroy for unique_ptr_f40c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f40c) { unique_ptr_f40c::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_d6de {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d6de) { unique_ptr_d6de::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_3e55 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3e55) { unique_ptr_3e55::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_5f82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5f82) { unique_ptr_5f82::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_2b1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2b1c) { unique_ptr_2b1c::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_67c2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_67c2) { unique_ptr_67c2::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_0dca {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0dca) { unique_ptr_0dca::__Cr_dtor_958bd(this) }
}

impl rt::Destroy for unique_ptr_67ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_67ac) { unique_ptr_67ac::__Cr_dtor_fe955(this) }
}

impl rt::Destroy for unique_ptr_2497 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2497) { unique_ptr_2497::__Cr_dtor_c137e(this) }
}

impl rt::Destroy for unique_ptr_b0cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b0cd) { unique_ptr_b0cd::__Cr_dtor_ba39d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_51e6_151e6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_51e6_151e6) { __Cr_unique_ptr_51e6_151e6::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_be3d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_be3d) { unique_ptr_be3d::__Cr_dtor_f9d8b(this) }
}

impl rt::Destroy for unique_ptr_717e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_717e) { unique_ptr_717e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_2770 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2770) { unique_ptr_2770::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_9a34 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9a34) { unique_ptr_9a34::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_7285 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7285) { unique_ptr_7285::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_0c3a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0c3a) { unique_ptr_0c3a::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_9896 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9896) { unique_ptr_9896::__Cr_dtor_24669(this) }
}

impl rt::Destroy for unique_ptr_242f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_242f) { unique_ptr_242f::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_dc55 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dc55) { unique_ptr_dc55::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_62dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_62dd) { unique_ptr_62dd::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_a57f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a57f) { unique_ptr_a57f::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_156b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_156b) { unique_ptr_156b::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_e4f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e4f0) { unique_ptr_e4f0::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_bb90 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bb90) { unique_ptr_bb90::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_f54d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f54d) { unique_ptr_f54d::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_9839 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9839) { unique_ptr_9839::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_f7b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f7b4) { unique_ptr_f7b4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_d5b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d5b1) { unique_ptr_d5b1::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_e039 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e039) { unique_ptr_e039::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a96e_7a96e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a96e_7a96e) { __Cr_unique_ptr_a96e_7a96e::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_ebe8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ebe8) { unique_ptr_ebe8::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_fca2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fca2) { unique_ptr_fca2::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_6bcb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6bcb) { unique_ptr_6bcb::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_7f10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7f10) { unique_ptr_7f10::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_7df9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7df9) { unique_ptr_7df9::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_7e73 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7e73) { unique_ptr_7e73::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_a127 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a127) { unique_ptr_a127::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_da18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_da18) { unique_ptr_da18::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_e764 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e764) { unique_ptr_e764::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_e533_5e533 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_e533_5e533) { __Cr_unique_ptr_e533_5e533::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_0150 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0150) { unique_ptr_0150::__Cr_dtor_5f9e1(this) }
}

impl rt::Destroy for unique_ptr_8cde {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8cde) { unique_ptr_8cde::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_array_PersistentNode_256 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_array_PersistentNode_256) {
        unique_ptr_array_PersistentNode_256::__Cr_dtor_e449d(this)
    }
}

impl rt::Destroy for unique_ptr_ostream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ostream) { unique_ptr_ostream::__Cr_dtor_efbd6(this) }
}

impl rt::Destroy for unique_ptr_74b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_74b1) { unique_ptr_74b1::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_cee4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cee4) { unique_ptr_cee4::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_557f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_557f) { unique_ptr_557f::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_6c9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6c9e) { unique_ptr_6c9e::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<pair_span_const_u8_span_const_u8, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<pair_span_const_u8_span_const_u8, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<pair_span_const_u8_span_const_u8, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_7d83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7d83) { unique_ptr_7d83::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<pair_span_const_u8_f2cd, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<pair_span_const_u8_f2cd, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<pair_span_const_u8_f2cd, *mut __destruct_n>>::__Cr_dtor_77964(this)
    }
}

impl rt::Destroy for unique_ptr_ccbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ccbe) { unique_ptr_ccbe::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_0868 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0868) { unique_ptr_0868::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_b137 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b137) { unique_ptr_b137::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_ea35 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ea35) { unique_ptr_ea35::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_5217 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5217) { unique_ptr_5217::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_39d8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_39d8) { unique_ptr_39d8::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_a120 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a120) { unique_ptr_a120::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for __Cr_unique_ptr_65b5_365b5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_65b5_365b5) { __Cr_unique_ptr_65b5_365b5::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_58c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_58c3) { unique_ptr_58c3::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_86e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_86e5) { unique_ptr_86e5::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_b4f2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b4f2) { unique_ptr_b4f2::__Cr_dtor_f5b5f(this) }
}

impl rt::Destroy for unique_ptr_4834 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4834) { unique_ptr_4834::__Cr_dtor_e7576(this) }
}

impl rt::Destroy for unique_ptr_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_i32) { unique_ptr_vector_i32::__Cr_dtor_deea1(this) }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_BreakLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_BreakLocation) {
        unique_ptr_vector_unique_ptr_BreakLocation::__Cr_dtor_13f66(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100) {
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::__Cr_dtor_88fc4(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_DebugSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_DebugSymbols) {
        unique_ptr_vector_unique_ptr_DebugSymbols::__Cr_dtor_e3084(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_Location {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_Location) {
        unique_ptr_vector_unique_ptr_Location::__Cr_dtor_80eff(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_LocationRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_LocationRange) {
        unique_ptr_vector_unique_ptr_LocationRange::__Cr_dtor_defb0(this)
    }
}

impl rt::Destroy for unique_ptr_4769 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4769) { unique_ptr_4769::__Cr_dtor_12b82(this) }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_Scope) {
        unique_ptr_vector_unique_ptr_Scope::__Cr_dtor_e3375(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_ScriptPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_ScriptPosition) {
        unique_ptr_vector_unique_ptr_ScriptPosition::__Cr_dtor_93eac(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_SearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_SearchMatch) {
        unique_ptr_vector_unique_ptr_SearchMatch::__Cr_dtor_c5c2d(this)
    }
}

impl rt::Destroy for unique_ptr_13db {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_13db) { unique_ptr_13db::__Cr_dtor_4e8e6(this) }
}

impl rt::Destroy for unique_ptr_c51f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c51f) { unique_ptr_c51f::__Cr_dtor_9a6a9(this) }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_CoverageRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_CoverageRange) {
        unique_ptr_vector_unique_ptr_CoverageRange::__Cr_dtor_706a5(this)
    }
}

impl rt::Destroy for unique_ptr_d8fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d8fe) { unique_ptr_d8fe::__Cr_dtor_d52ec(this) }
}

impl rt::Destroy for unique_ptr_61b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_61b4) { unique_ptr_61b4::__Cr_dtor_6f595(this) }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_ProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_ProfileNode) {
        unique_ptr_vector_unique_ptr_ProfileNode::__Cr_dtor_bcbb6(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_ScriptCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_ScriptCoverage) {
        unique_ptr_vector_unique_ptr_ScriptCoverage::__Cr_dtor_6a166(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_CallArgument {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_CallArgument) {
        unique_ptr_vector_unique_ptr_CallArgument::__Cr_dtor_562d7(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78) {
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::__Cr_dtor_37ad4(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_EntryPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_EntryPreview) {
        unique_ptr_vector_unique_ptr_EntryPreview::__Cr_dtor_1a527(this)
    }
}

impl rt::Destroy for unique_ptr_f3a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f3a3) { unique_ptr_f3a3::__Cr_dtor_8c69f(this) }
}

impl rt::Destroy for __Cr_unique_ptr_51e9_751e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_51e9_751e9) { __Cr_unique_ptr_51e9_751e9::__Cr_dtor_617b1(this) }
}

impl rt::Destroy for unique_ptr_37ce {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_37ce) { unique_ptr_37ce::__Cr_dtor_4f07c(this) }
}

impl rt::Destroy for unique_ptr_1129 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1129) { unique_ptr_1129::__Cr_dtor_f7f9a(this) }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_RemoteObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_RemoteObject) {
        unique_ptr_vector_unique_ptr_RemoteObject::__Cr_dtor_e413e(this)
    }
}

impl rt::Destroy for unique_ptr_vector_unique_ptr_Domain {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_unique_ptr_Domain) {
        unique_ptr_vector_unique_ptr_Domain::__Cr_dtor_f44c9(this)
    }
}

impl rt::Destroy for unique_ptr_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_u8) { unique_ptr_vector_u8::__Cr_dtor_deea1(this) }
}

impl rt::Destroy for unique_ptr_vector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_usize) { unique_ptr_vector_usize::__Cr_dtor_deea1(this) }
}

impl rt::Destroy for unique_ptr_e522 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e522) { unique_ptr_e522::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_vector_String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_String16) { unique_ptr_vector_String16::__Cr_dtor_2cedd(this) }
}

impl rt::Destroy for unique_ptr_Duration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Duration) { unique_ptr_Duration::__Cr_dtor_d227d(this) }
}

impl rt::Destroy for unique_ptr_Instant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Instant) { unique_ptr_Instant::__Cr_dtor_afd37(this) }
}

impl rt::Destroy for unique_ptr_ParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParsedDate) { unique_ptr_ParsedDate::__Cr_dtor_ab7f1(this) }
}

impl rt::Destroy for unique_ptr_ParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParsedDateTime) { unique_ptr_ParsedDateTime::__Cr_dtor_844be(this) }
}

impl rt::Destroy for unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParsedZonedDateTime) {
        unique_ptr_ParsedZonedDateTime::__Cr_dtor_70203(this)
    }
}

impl rt::Destroy for unique_ptr_PlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlainDate) { unique_ptr_PlainDate::__Cr_dtor_ce774(this) }
}

impl rt::Destroy for unique_ptr_PlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlainDateTime) { unique_ptr_PlainDateTime::__Cr_dtor_90109(this) }
}

impl rt::Destroy for unique_ptr_PlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlainMonthDay) { unique_ptr_PlainMonthDay::__Cr_dtor_fb504(this) }
}

impl rt::Destroy for unique_ptr_PlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlainTime) { unique_ptr_PlainTime::__Cr_dtor_298e4(this) }
}

impl rt::Destroy for unique_ptr_PlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlainYearMonth) { unique_ptr_PlainYearMonth::__Cr_dtor_00c2f(this) }
}

impl rt::Destroy for unique_ptr_Provider {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Provider) { unique_ptr_Provider::__Cr_dtor_48de0(this) }
}

impl rt::Destroy for unique_ptr_ZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ZonedDateTime) { unique_ptr_ZonedDateTime::__Cr_dtor_b449e(this) }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter>) {
        __Cr_unique_ptr_3dab3::<u8, SandboxFreeDeleter>::__Cr_dtor_90d56(this)
    }
}

impl rt::Destroy for unique_ptr_usize_ptr_3965 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_usize_ptr_3965) { unique_ptr_usize_ptr_3965::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_usize_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_usize_ptr) { unique_ptr_usize_ptr::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_AllocationProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AllocationProfile) { unique_ptr_AllocationProfile::__Cr_dtor_451b2(this) }
}

impl rt::Destroy for unique_ptr_Node_ptr_6461 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node_ptr_6461) { unique_ptr_Node_ptr_6461::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Allocator) { unique_ptr_Allocator::__Cr_dtor_9c596(this) }
}

impl rt::Destroy for unique_ptr_CalleeSavedRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CalleeSavedRegisters) {
        unique_ptr_CalleeSavedRegisters::__Cr_dtor_e449d(this)
    }
}

impl rt::Destroy for unique_ptr_ConvertableToTraceFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConvertableToTraceFormat) {
        unique_ptr_ConvertableToTraceFormat::__Cr_dtor_6ee9c(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_CppHeap_ec652 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CppHeap_ec652) { __Cr_unique_ptr_CppHeap_ec652::__Cr_dtor_5c68f(this) }
}

impl rt::Destroy for unique_ptr_CustomSpaceStatisticsReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CustomSpaceStatisticsReceiver) {
        unique_ptr_CustomSpaceStatisticsReceiver::__Cr_dtor_3b2b0(this)
    }
}

impl rt::Destroy for unique_ptr_DiscardedSamplesDelegate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DiscardedSamplesDelegate) {
        unique_ptr_DiscardedSamplesDelegate::__Cr_dtor_397d2(this)
    }
}

impl rt::Destroy for unique_ptr_Node {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node) { unique_ptr_Node::__Cr_dtor_af978(this) }
}

impl rt::Destroy for unique_ptr_Extension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Extension) { unique_ptr_Extension::__Cr_dtor_d877f(this) }
}

impl rt::Destroy for unique_ptr_Global_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Global_Script) { unique_ptr_Global_Script::__Cr_dtor_7ad3d(this) }
}

impl rt::Destroy for unique_ptr_IdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IdleTask) { unique_ptr_IdleTask::__Cr_dtor_29736(this) }
}

impl rt::Destroy for unique_ptr_wasm_source_info_t {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_source_info_t) { unique_ptr_wasm_source_info_t::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_JobHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JobHandle) { unique_ptr_JobHandle::__Cr_dtor_1a1d1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_JobTask_1a2db {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_JobTask_1a2db) { __Cr_unique_ptr_JobTask_1a2db::__Cr_dtor_de31a(this) }
}

impl rt::Destroy for __Cr_unique_ptr_MeasureMemoryDelegate_1f441 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MeasureMemoryDelegate_1f441) {
        __Cr_unique_ptr_MeasureMemoryDelegate_1f441::__Cr_dtor_bd4ce(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Platform_41566 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Platform_41566) {
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_PropertyDescriptor_e0e2f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_PropertyDescriptor_e0e2f) {
        __Cr_unique_ptr_PropertyDescriptor_e0e2f::__Cr_dtor_0b0f4(this)
    }
}

impl rt::Destroy for unique_ptr_ScopedBlockingCall {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScopedBlockingCall) { unique_ptr_ScopedBlockingCall::__Cr_dtor_925d5(this) }
}

impl rt::Destroy for unique_ptr_ScopedBoostablePriority {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScopedBoostablePriority) {
        unique_ptr_ScopedBoostablePriority::__Cr_dtor_87555(this)
    }
}

impl rt::Destroy for unique_ptr_CachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CachedData) { unique_ptr_CachedData::__Cr_dtor_32ff3(this) }
}

impl rt::Destroy for unique_ptr_ExternalSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalSourceStream) {
        unique_ptr_ExternalSourceStream::__Cr_dtor_8fd8c(this)
    }
}

impl rt::Destroy for unique_ptr_ExternalSourceStreamBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalSourceStreamBase) {
        unique_ptr_ExternalSourceStreamBase::__Cr_dtor_c65b1(this)
    }
}

impl rt::Destroy for unique_ptr_FlexibleExternalSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FlexibleExternalSourceStream) {
        unique_ptr_FlexibleExternalSourceStream::__Cr_dtor_dab80(this)
    }
}

impl rt::Destroy for unique_ptr_ScriptStreamingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScriptStreamingTask) {
        unique_ptr_ScriptStreamingTask::__Cr_dtor_e449d(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Task_abff1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Task_abff1) { __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(this) }
}

impl rt::Destroy for __Cr_unique_ptr_TracingController_f7ec3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_TracingController_f7ec3) {
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_dtor_d35c7(this)
    }
}

impl rt::Destroy for unique_ptr_WasmStreamingImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmStreamingImpl) { unique_ptr_WasmStreamingImpl::__Cr_dtor_54072(this) }
}

impl rt::Destroy for unique_ptr_BoundedPageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BoundedPageAllocator) {
        unique_ptr_BoundedPageAllocator::__Cr_dtor_258c0(this)
    }
}

impl rt::Destroy for unique_ptr_EmulatedVirtualAddressSubspace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EmulatedVirtualAddressSubspace) {
        unique_ptr_EmulatedVirtualAddressSubspace::__Cr_dtor_af593(this)
    }
}

impl rt::Destroy for unique_ptr_MemoryMappedFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryMappedFile) { unique_ptr_MemoryMappedFile::__Cr_dtor_5ac86(this) }
}

impl rt::Destroy for __Cr_unique_ptr_PageAllocator_59bc4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_PageAllocator_59bc4) {
        __Cr_unique_ptr_PageAllocator_59bc4::__Cr_dtor_d7459(this)
    }
}

impl rt::Destroy for unique_ptr_RegionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RegionAllocator) { unique_ptr_RegionAllocator::__Cr_dtor_752c7(this) }
}

impl rt::Destroy for unique_ptr_VirtualAddressSpacePageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_VirtualAddressSpacePageAllocator) {
        unique_ptr_VirtualAddressSpacePageAllocator::__Cr_dtor_22542(this)
    }
}

impl rt::Destroy for unique_ptr_RecursionLevel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RecursionLevel) { unique_ptr_RecursionLevel::__Cr_dtor_fca85(this) }
}

impl rt::Destroy for unique_ptr_PropertyIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PropertyIterator) { unique_ptr_PropertyIterator::__Cr_dtor_e0e57(this) }
}

impl rt::Destroy for unique_ptr_ScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScopeIterator) { unique_ptr_ScopeIterator::__Cr_dtor_725cd(this) }
}

impl rt::Destroy for unique_ptr_StackTraceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StackTraceIterator) { unique_ptr_StackTraceIterator::__Cr_dtor_0453e(this) }
}

impl rt::Destroy for unique_ptr_AsyncCompilationResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncCompilationResolver) {
        unique_ptr_AsyncCompilationResolver::__Cr_dtor_d67ea(this)
    }
}

impl rt::Destroy for unique_ptr_AsyncGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncGC) { unique_ptr_AsyncGC::__Cr_dtor_902b4(this) }
}

impl rt::Destroy for unique_ptr_7cfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7cfa) { unique_ptr_7cfa::__Cr_dtor_ed39c(this) }
}

impl rt::Destroy for unique_ptr_CancelableFuncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CancelableFuncTask) { unique_ptr_CancelableFuncTask::__Cr_dtor_99798(this) }
}

impl rt::Destroy for unique_ptr_CancelableIdleFuncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CancelableIdleFuncTask) {
        unique_ptr_CancelableIdleFuncTask::__Cr_dtor_fbcc2(this)
    }
}

impl rt::Destroy for unique_ptr_7f59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7f59) { unique_ptr_7f59::__Cr_dtor_cfff6(this) }
}

impl rt::Destroy for unique_ptr_DebugWasmScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugWasmScopeIterator) {
        unique_ptr_DebugWasmScopeIterator::__Cr_dtor_2b71c(this)
    }
}

impl rt::Destroy for unique_ptr_DefaultAssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DefaultAssemblerBuffer) {
        unique_ptr_DefaultAssemblerBuffer::__Cr_dtor_3dd8f(this)
    }
}

impl rt::Destroy for unique_ptr_ExternalAssemblerBufferImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalAssemblerBufferImpl) {
        unique_ptr_ExternalAssemblerBufferImpl::__Cr_dtor_20215(this)
    }
}

impl rt::Destroy for unique_ptr_ICU4CPluralRulesBackend {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ICU4CPluralRulesBackend) {
        unique_ptr_ICU4CPluralRulesBackend::__Cr_dtor_e2c11(this)
    }
}

impl rt::Destroy for unique_ptr_InstantiateBytesResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstantiateBytesResultResolver) {
        unique_ptr_InstantiateBytesResultResolver::__Cr_dtor_d804e(this)
    }
}

impl rt::Destroy for unique_ptr_JsonTraceValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JsonTraceValue) { unique_ptr_JsonTraceValue::__Cr_dtor_4be43(this) }
}

impl rt::Destroy for unique_ptr_MoveListenerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MoveListenerImpl) { unique_ptr_MoveListenerImpl::__Cr_dtor_8a67a(this) }
}

impl rt::Destroy for unique_ptr_ParallelClearingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParallelClearingJob) {
        unique_ptr_ParallelClearingJob::__Cr_dtor_1c881(this)
    }
}

impl rt::Destroy for unique_ptr_ParallelItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParallelItem) { unique_ptr_ParallelItem::__Cr_dtor_c67f6(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Job_f7b25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Job_f7b25) { __Cr_unique_ptr_Job_f7b25::__Cr_dtor_6fd0b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Job_65847 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Job_65847) { __Cr_unique_ptr_Job_65847::__Cr_dtor_6fd0b(this) }
}

impl rt::Destroy for unique_ptr_RememberedSetUpdatingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RememberedSetUpdatingItem) {
        unique_ptr_RememberedSetUpdatingItem::__Cr_dtor_96abe(this)
    }
}

impl rt::Destroy for unique_ptr_RunInterruptsTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RunInterruptsTask) { unique_ptr_RunInterruptsTask::__Cr_dtor_71802(this) }
}

impl rt::Destroy for unique_ptr_SourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SourceStream) { unique_ptr_SourceStream::__Cr_dtor_8a5f1(this) }
}

impl rt::Destroy for unique_ptr_14e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_14e5) { unique_ptr_14e5::__Cr_dtor_fcb6e(this) }
}

impl rt::Destroy for unique_ptr_UnifiedHeapVerificationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnifiedHeapVerificationVisitor) {
        unique_ptr_UnifiedHeapVerificationVisitor::__Cr_dtor_27d1a(this)
    }
}

impl rt::Destroy for unique_ptr_ActivateMemoryReducerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ActivateMemoryReducerTask) {
        unique_ptr_ActivateMemoryReducerTask::__Cr_dtor_2df17(this)
    }
}

impl rt::Destroy for unique_ptr_AlignedCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AlignedCachedData) { unique_ptr_AlignedCachedData::__Cr_dtor_ee798(this) }
}

impl rt::Destroy for unique_ptr_SweepingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SweepingState) { unique_ptr_SweepingState::__Cr_dtor_faf11(this) }
}

impl rt::Destroy for unique_ptr_SweepingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SweepingJob) { unique_ptr_SweepingJob::__Cr_dtor_cca1b(this) }
}

impl rt::Destroy for unique_ptr_AssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssemblerBuffer) { unique_ptr_AssemblerBuffer::__Cr_dtor_7168a(this) }
}

impl rt::Destroy for unique_ptr_AsyncWaiterTimeoutTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncWaiterTimeoutTask) {
        unique_ptr_AsyncWaiterTimeoutTask::__Cr_dtor_959a0(this)
    }
}

impl rt::Destroy for unique_ptr_BackgroundCompileTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BackgroundCompileTask) {
        unique_ptr_BackgroundCompileTask::__Cr_dtor_e5319(this)
    }
}

impl rt::Destroy for unique_ptr_BackgroundDeserializeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BackgroundDeserializeTask) {
        unique_ptr_BackgroundDeserializeTask::__Cr_dtor_905f8(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_BackingStore_43bf7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_BackingStore_43bf7) {
        __Cr_unique_ptr_BackingStore_43bf7::__Cr_dtor_e07b9(this)
    }
}

impl rt::Destroy for unique_ptr_BackingStoreBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BackingStoreBase) { unique_ptr_BackingStoreBase::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_BasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BasicBlockProfilerData) {
        unique_ptr_BasicBlockProfilerData::__Cr_dtor_d8a0d(this)
    }
}

impl rt::Destroy for unique_ptr_CancelableIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CancelableIdleTask) { unique_ptr_CancelableIdleTask::__Cr_dtor_f7563(this) }
}

impl rt::Destroy for unique_ptr_CancelableTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CancelableTask) { unique_ptr_CancelableTask::__Cr_dtor_e3bfd(this) }
}

impl rt::Destroy for unique_ptr_CodeAddressMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeAddressMap) { unique_ptr_CodeAddressMap::__Cr_dtor_afa60(this) }
}

impl rt::Destroy for unique_ptr_CodeLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeLargeObjectSpace) {
        unique_ptr_CodeLargeObjectSpace::__Cr_dtor_16cfc(this)
    }
}

impl rt::Destroy for unique_ptr_CodeSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeSpace) { unique_ptr_CodeSpace::__Cr_dtor_61d23(this) }
}

impl rt::Destroy for unique_ptr_CompilationStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompilationStatistics) {
        unique_ptr_CompilationStatistics::__Cr_dtor_0062f(this)
    }
}

impl rt::Destroy for unique_ptr_JobTaskMajor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JobTaskMajor) { unique_ptr_JobTaskMajor::__Cr_dtor_2c9f8(this) }
}

impl rt::Destroy for unique_ptr_JobTaskMinor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JobTaskMinor) { unique_ptr_JobTaskMinor::__Cr_dtor_b2a2c(this) }
}

impl rt::Destroy for unique_ptr_MinorMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MinorMarkingState) { unique_ptr_MinorMarkingState::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_TaskState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TaskState) { unique_ptr_TaskState::__Cr_dtor_e158d(this) }
}

impl rt::Destroy for unique_ptr_52c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_52c8) { unique_ptr_52c8::__Cr_dtor_93201(this) }
}

impl rt::Destroy for unique_ptr_7166 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7166) { unique_ptr_7166::__Cr_dtor_f9610(this) }
}

impl rt::Destroy for unique_ptr_ConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConsumedPreparseData) {
        unique_ptr_ConsumedPreparseData::__Cr_dtor_b43ad(this)
    }
}

impl rt::Destroy for unique_ptr_Coverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Coverage) { unique_ptr_Coverage::__Cr_dtor_bf192(this) }
}

impl rt::Destroy for __Cr_unique_ptr_CppHeap_84e1f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CppHeap_84e1f) { __Cr_unique_ptr_CppHeap_84e1f::__Cr_dtor_89a94(this) }
}

impl rt::Destroy for unique_ptr_MetricRecorderAdapter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MetricRecorderAdapter) {
        unique_ptr_MetricRecorderAdapter::__Cr_dtor_a6e6d(this)
    }
}

impl rt::Destroy for unique_ptr_CppMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CppMarkingState) { unique_ptr_CppMarkingState::__Cr_dtor_0a9bb(this) }
}

impl rt::Destroy for unique_ptr_SampleInfo_ptr_1e6a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SampleInfo_ptr_1e6a) {
        unique_ptr_SampleInfo_ptr_1e6a::__Cr_dtor_492bf(this)
    }
}

impl rt::Destroy for unique_ptr_CpuProfileMaxSamplesCallbackTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CpuProfileMaxSamplesCallbackTask) {
        unique_ptr_CpuProfileMaxSamplesCallbackTask::__Cr_dtor_e73b4(this)
    }
}

impl rt::Destroy for unique_ptr_CpuTraceMarkExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CpuTraceMarkExtension) {
        unique_ptr_CpuTraceMarkExtension::__Cr_dtor_26e92(this)
    }
}

impl rt::Destroy for unique_ptr_DebugPropertyIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugPropertyIterator) {
        unique_ptr_DebugPropertyIterator::__Cr_dtor_23c9a(this)
    }
}

impl rt::Destroy for unique_ptr_DebugScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugScopeIterator) { unique_ptr_DebugScopeIterator::__Cr_dtor_39fcb(this) }
}

impl rt::Destroy for unique_ptr_cd53 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd53) { unique_ptr_cd53::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_DisplayNamesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DisplayNamesInternal) {
        unique_ptr_DisplayNamesInternal::__Cr_dtor_e9fe0(this)
    }
}

impl rt::Destroy for unique_ptr_EmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EmbedderStackStateScope) {
        unique_ptr_EmbedderStackStateScope::__Cr_dtor_2361f(this)
    }
}

impl rt::Destroy for unique_ptr_Evacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Evacuator) { unique_ptr_Evacuator::__Cr_dtor_c6134(this) }
}

impl rt::Destroy for unique_ptr_ExternalizeStringExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalizeStringExtension) {
        unique_ptr_ExternalizeStringExtension::__Cr_dtor_0cf9f(this)
    }
}

impl rt::Destroy for unique_ptr_FinalizationRegistryCleanupTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FinalizationRegistryCleanupTask) {
        unique_ptr_FinalizationRegistryCleanupTask::__Cr_dtor_9d41f(this)
    }
}

impl rt::Destroy for unique_ptr_FreeList {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FreeList) { unique_ptr_FreeList::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_GCExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GCExtension) { unique_ptr_GCExtension::__Cr_dtor_27842(this) }
}

impl rt::Destroy for unique_ptr_GlobalSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GlobalSafepoint) { unique_ptr_GlobalSafepoint::__Cr_dtor_1f442(this) }
}

impl rt::Destroy for unique_ptr_GlobalSafepointInterruptTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GlobalSafepointInterruptTask) {
        unique_ptr_GlobalSafepointInterruptTask::__Cr_dtor_21921(this)
    }
}

impl rt::Destroy for unique_ptr_a184 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a184) { unique_ptr_a184::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_dc4a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dc4a) { unique_ptr_dc4a::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_AllocationTrackerForDebugging {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AllocationTrackerForDebugging) {
        unique_ptr_AllocationTrackerForDebugging::__Cr_dtor_cf295(this)
    }
}

impl rt::Destroy for unique_ptr_HeapEntry_ptr_b086 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapEntry_ptr_b086) { unique_ptr_HeapEntry_ptr_b086::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for __Cr_unique_ptr_017f_4017f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_017f_4017f) { __Cr_unique_ptr_017f_4017f::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_HeapProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapProfiler) { unique_ptr_HeapProfiler::__Cr_dtor_b7c8d(this) }
}

impl rt::Destroy for unique_ptr_HeapProfilerNativeMoveListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapProfilerNativeMoveListener) {
        unique_ptr_HeapProfilerNativeMoveListener::__Cr_dtor_3bfe7(this)
    }
}

impl rt::Destroy for unique_ptr_HeapSnapshot {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapSnapshot) { unique_ptr_HeapSnapshot::__Cr_dtor_a6faa(this) }
}

impl rt::Destroy for unique_ptr_HeartbeatTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeartbeatTask) { unique_ptr_HeartbeatTask::__Cr_dtor_70537(this) }
}

impl rt::Destroy for unique_ptr_CanonicalHandlesMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CanonicalHandlesMap) {
        unique_ptr_CanonicalHandlesMap::__Cr_dtor_6edbe(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Task_e9f22 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Task_e9f22) { __Cr_unique_ptr_Task_e9f22::__Cr_dtor_036a4(this) }
}

impl rt::Destroy for unique_ptr_JitLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JitLogger) { unique_ptr_JitLogger::__Cr_dtor_d77a7(this) }
}

impl rt::Destroy for unique_ptr_LazyCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LazyCompileDispatcher) {
        unique_ptr_LazyCompileDispatcher::__Cr_dtor_c4178(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_JobTask_2c182 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_JobTask_2c182) { __Cr_unique_ptr_JobTask_2c182::__Cr_dtor_d0328(this) }
}

impl rt::Destroy for unique_ptr_LimitBasedMemoryReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LimitBasedMemoryReducer) {
        unique_ptr_LimitBasedMemoryReducer::__Cr_dtor_09dc6(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_TimerTask_95446 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_TimerTask_95446) {
        __Cr_unique_ptr_TimerTask_95446::__Cr_dtor_81817(this)
    }
}

impl rt::Destroy for unique_ptr_LogFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogFile) { unique_ptr_LogFile::__Cr_dtor_2df4e(this) }
}

impl rt::Destroy for unique_ptr_MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MessageBuilder) { unique_ptr_MessageBuilder::__Cr_dtor_d5ce7(this) }
}

impl rt::Destroy for unique_ptr_LowLevelLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LowLevelLogger) { unique_ptr_LowLevelLogger::__Cr_dtor_bd7ca(this) }
}

impl rt::Destroy for unique_ptr_MainMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MainMarkingVisitor) { unique_ptr_MainMarkingVisitor::__Cr_dtor_6268d(this) }
}

impl rt::Destroy for unique_ptr_MarkingBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MarkingBarrier) { unique_ptr_MarkingBarrier::__Cr_dtor_61800(this) }
}

impl rt::Destroy for unique_ptr_MarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MarkingWorklists) { unique_ptr_MarkingWorklists::__Cr_dtor_168cd(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Local_3566e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Local_3566e) { __Cr_unique_ptr_Local_3566e::__Cr_dtor_12a3c(this) }
}

impl rt::Destroy for __Cr_unique_ptr_MeasureMemoryDelegate_67388 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MeasureMemoryDelegate_67388) {
        __Cr_unique_ptr_MeasureMemoryDelegate_67388::__Cr_dtor_94d0a(this)
    }
}

impl rt::Destroy for unique_ptr_MemoryPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryPool) { unique_ptr_MemoryPool::__Cr_dtor_c734a(this) }
}

impl rt::Destroy for unique_ptr_ReleasePooledChunksTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReleasePooledChunksTask) {
        unique_ptr_ReleasePooledChunksTask::__Cr_dtor_84d36(this)
    }
}

impl rt::Destroy for unique_ptr_MemoryPressureInterruptTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryPressureInterruptTask) {
        unique_ptr_MemoryPressureInterruptTask::__Cr_dtor_f5835(this)
    }
}

impl rt::Destroy for unique_ptr_MemoryReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryReducer) { unique_ptr_MemoryReducer::__Cr_dtor_5941b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_TimerTask_38cf4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_TimerTask_38cf4) {
        __Cr_unique_ptr_TimerTask_38cf4::__Cr_dtor_1ebb3(this)
    }
}

impl rt::Destroy for unique_ptr_MemoryReducerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryReducerBase) { unique_ptr_MemoryReducerBase::__Cr_dtor_9e1ee(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Task_a41a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Task_a41a4) { __Cr_unique_ptr_Task_a41a4::__Cr_dtor_6808c(this) }
}

impl rt::Destroy for unique_ptr_NewLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NewLargeObjectSpace) {
        unique_ptr_NewLargeObjectSpace::__Cr_dtor_83203(this)
    }
}

impl rt::Destroy for unique_ptr_ObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectIterator) { unique_ptr_ObjectIterator::__Cr_dtor_ef13e(this) }
}

impl rt::Destroy for unique_ptr_OldLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OldLargeObjectSpace) {
        unique_ptr_OldLargeObjectSpace::__Cr_dtor_f423e(this)
    }
}

impl rt::Destroy for unique_ptr_OldSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OldSpace) { unique_ptr_OldSpace::__Cr_dtor_ed453(this) }
}

impl rt::Destroy for unique_ptr_OnHeapConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OnHeapConsumedPreparseData) {
        unique_ptr_OnHeapConsumedPreparseData::__Cr_dtor_a99de(this)
    }
}

impl rt::Destroy for unique_ptr_OptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OptimizingCompileTaskExecutor) {
        unique_ptr_OptimizingCompileTaskExecutor::__Cr_dtor_e67d9(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_CompileTask_6d514 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CompileTask_6d514) {
        __Cr_unique_ptr_CompileTask_6d514::__Cr_dtor_68ba3(this)
    }
}

impl rt::Destroy for unique_ptr_PageEvacuationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PageEvacuationJob) { unique_ptr_PageEvacuationJob::__Cr_dtor_994de(this) }
}

impl rt::Destroy for unique_ptr_PagedNewSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PagedNewSpace) { unique_ptr_PagedNewSpace::__Cr_dtor_94a81(this) }
}

impl rt::Destroy for __Cr_unique_ptr_BlockState_15746 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_BlockState_15746) {
        __Cr_unique_ptr_BlockState_15746::__Cr_dtor_a6917(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_BlockState_bf09d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_BlockState_bf09d) {
        __Cr_unique_ptr_BlockState_bf09d::__Cr_dtor_a6917(this)
    }
}

impl rt::Destroy for unique_ptr_PerfBasicLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PerfBasicLogger) { unique_ptr_PerfBasicLogger::__Cr_dtor_a91d3(this) }
}

impl rt::Destroy for unique_ptr_PerfJitLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PerfJitLogger) { unique_ptr_PerfJitLogger::__Cr_dtor_69fd2(this) }
}

impl rt::Destroy for unique_ptr_PersistentHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PersistentHandles) { unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(this) }
}

impl rt::Destroy for unique_ptr_PluralRulesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PluralRulesInternal) {
        unique_ptr_PluralRulesInternal::__Cr_dtor_1f0e5(this)
    }
}

impl rt::Destroy for unique_ptr_PointersUpdatingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PointersUpdatingJob) {
        unique_ptr_PointersUpdatingJob::__Cr_dtor_5bccb(this)
    }
}

impl rt::Destroy for unique_ptr_Profiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Profiler) { unique_ptr_Profiler::__Cr_dtor_f968a(this) }
}

impl rt::Destroy for unique_ptr_ReadOnlyArtifacts {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReadOnlyArtifacts) { unique_ptr_ReadOnlyArtifacts::__Cr_dtor_06044(this) }
}

impl rt::Destroy for unique_ptr_ReadOnlyHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReadOnlyHeap) { unique_ptr_ReadOnlyHeap::__Cr_dtor_a41a0(this) }
}

impl rt::Destroy for unique_ptr_ResolveAsyncWaiterPromisesTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ResolveAsyncWaiterPromisesTask) {
        unique_ptr_ResolveAsyncWaiterPromisesTask::__Cr_dtor_32716(this)
    }
}

impl rt::Destroy for unique_ptr_6335 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6335) { unique_ptr_6335::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_AllocationNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AllocationNode) { unique_ptr_AllocationNode::__Cr_dtor_ce4b5(this) }
}

impl rt::Destroy for unique_ptr_Sample {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Sample) { unique_ptr_Sample::__Cr_dtor_612dd(this) }
}

impl rt::Destroy for unique_ptr_Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Scavenger) { unique_ptr_Scavenger::__Cr_dtor_0a329(this) }
}

impl rt::Destroy for __Cr_unique_ptr_JobTask_098f2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_JobTask_098f2) { __Cr_unique_ptr_JobTask_098f2::__Cr_dtor_ca36b(this) }
}

impl rt::Destroy for unique_ptr_ScavengerJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScavengerJobTask) { unique_ptr_ScavengerJobTask::__Cr_dtor_a369e(this) }
}

impl rt::Destroy for unique_ptr_SemiSpaceNewSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SemiSpaceNewSpace) { unique_ptr_SemiSpaceNewSpace::__Cr_dtor_399cd(this) }
}

impl rt::Destroy for unique_ptr_SharedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SharedLargeObjectSpace) {
        unique_ptr_SharedLargeObjectSpace::__Cr_dtor_4a5e1(this)
    }
}

impl rt::Destroy for unique_ptr_SharedReadOnlySpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SharedReadOnlySpace) {
        unique_ptr_SharedReadOnlySpace::__Cr_dtor_042d7(this)
    }
}

impl rt::Destroy for unique_ptr_SharedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SharedSpace) { unique_ptr_SharedSpace::__Cr_dtor_7e9ae(this) }
}

impl rt::Destroy for unique_ptr_SharedTrustedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SharedTrustedLargeObjectSpace) {
        unique_ptr_SharedTrustedLargeObjectSpace::__Cr_dtor_6e490(this)
    }
}

impl rt::Destroy for unique_ptr_SharedTrustedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SharedTrustedSpace) { unique_ptr_SharedTrustedSpace::__Cr_dtor_e9e90(this) }
}

impl rt::Destroy for unique_ptr_SourcePositionTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SourcePositionTable) {
        unique_ptr_SourcePositionTable::__Cr_dtor_9fe7a(this)
    }
}

impl rt::Destroy for unique_ptr_Space {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Space) { unique_ptr_Space::__Cr_dtor_2db09(this) }
}

impl rt::Destroy for unique_ptr_StatisticsExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StatisticsExtension) {
        unique_ptr_StatisticsExtension::__Cr_dtor_cb54a(this)
    }
}

impl rt::Destroy for unique_ptr_StickySpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StickySpace) { unique_ptr_StickySpace::__Cr_dtor_794cf(this) }
}

impl rt::Destroy for unique_ptr_StressConcurrentAllocationTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StressConcurrentAllocationTask) {
        unique_ptr_StressConcurrentAllocationTask::__Cr_dtor_a7f24(this)
    }
}

impl rt::Destroy for unique_ptr_StringForwardingTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringForwardingTable) {
        unique_ptr_StringForwardingTable::__Cr_dtor_e7279(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Block_7c98d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Block_7c98d) { __Cr_unique_ptr_Block_7c98d::__Cr_dtor_32e02(this) }
}

impl rt::Destroy for unique_ptr_BlockVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BlockVector) { unique_ptr_BlockVector::__Cr_dtor_1496a(this) }
}

impl rt::Destroy for unique_ptr_StringTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringTable) { unique_ptr_StringTable::__Cr_dtor_30390(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Data_995ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Data_995ad) { __Cr_unique_ptr_Data_995ad::__Cr_dtor_b8379(this) }
}

impl rt::Destroy for unique_ptr_MajorSweeperJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MajorSweeperJob) { unique_ptr_MajorSweeperJob::__Cr_dtor_8e116(this) }
}

impl rt::Destroy for unique_ptr_MinorSweeperJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MinorSweeperJob) { unique_ptr_MinorSweeperJob::__Cr_dtor_c2a2d(this) }
}

impl rt::Destroy for unique_ptr_Symbolizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Symbolizer) { unique_ptr_Symbolizer::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_TaskOnContextDispose {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TaskOnContextDispose) {
        unique_ptr_TaskOnContextDispose::__Cr_dtor_b2299(this)
    }
}

impl rt::Destroy for unique_ptr_Ticker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Ticker) { unique_ptr_Ticker::__Cr_dtor_25b5c(this) }
}

impl rt::Destroy for unique_ptr_TriggerFailureExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TriggerFailureExtension) {
        unique_ptr_TriggerFailureExtension::__Cr_dtor_4ecbb(this)
    }
}

impl rt::Destroy for unique_ptr_TrustedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TrustedLargeObjectSpace) {
        unique_ptr_TrustedLargeObjectSpace::__Cr_dtor_12ec5(this)
    }
}

impl rt::Destroy for unique_ptr_TrustedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TrustedSpace) { unique_ptr_TrustedSpace::__Cr_dtor_bbe13(this) }
}

impl rt::Destroy for unique_ptr_a302 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a302) { unique_ptr_a302::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_TurbofanCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TurbofanCompilationJob) {
        unique_ptr_TurbofanCompilationJob::__Cr_dtor_7f5f4(this)
    }
}

impl rt::Destroy for unique_ptr_TypedSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypedSlots) { unique_ptr_TypedSlots::__Cr_dtor_d7f33(this) }
}

impl rt::Destroy for unique_ptr_UnifiedHeapMarker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnifiedHeapMarker) { unique_ptr_UnifiedHeapMarker::__Cr_dtor_1a2fc(this) }
}

impl rt::Destroy for unique_ptr_UnoptimizedCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnoptimizedCompilationJob) {
        unique_ptr_UnoptimizedCompilationJob::__Cr_dtor_2ef4e(this)
    }
}

impl rt::Destroy for unique_ptr_UnreachableObjectsFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnreachableObjectsFilter) {
        unique_ptr_UnreachableObjectsFilter::__Cr_dtor_d0828(this)
    }
}

impl rt::Destroy for unique_ptr_Utf16CharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Utf16CharacterStream) {
        unique_ptr_Utf16CharacterStream::__Cr_dtor_fa80b(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Local_e0e41 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Local_e0e41) { __Cr_unique_ptr_Local_e0e41::__Cr_dtor_61deb(this) }
}

impl rt::Destroy for unique_ptr_YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_YoungGenerationMarkingVisitor_0) {
        unique_ptr_YoungGenerationMarkingVisitor_0::__Cr_dtor_815bc(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_7f51_77f51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_7f51_77f51) { __Cr_unique_ptr_7f51_77f51::__Cr_dtor_5f148(this) }
}

impl rt::Destroy for unique_ptr_YoungPendingAllocations {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_YoungPendingAllocations) {
        unique_ptr_YoungPendingAllocations::__Cr_dtor_5be88(this)
    }
}

impl rt::Destroy for unique_ptr_Zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Zone) { unique_ptr_Zone::__Cr_dtor_d2cf9(this) }
}

impl rt::Destroy for unique_ptr_ZoneConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ZoneConsumedPreparseData) {
        unique_ptr_ZoneConsumedPreparseData::__Cr_dtor_8a8a9(this)
    }
}

impl rt::Destroy for unique_ptr_BaselineBatchCompilerJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BaselineBatchCompilerJob) {
        unique_ptr_BaselineBatchCompilerJob::__Cr_dtor_81ec7(this)
    }
}

impl rt::Destroy for unique_ptr_BytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BytecodeOffsetIterator) {
        unique_ptr_BytecodeOffsetIterator::__Cr_dtor_1fcad(this)
    }
}

impl rt::Destroy for unique_ptr_ConcurrentBaselineCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConcurrentBaselineCompiler) {
        unique_ptr_ConcurrentBaselineCompiler::__Cr_dtor_93251(this)
    }
}

impl rt::Destroy for unique_ptr_JobDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JobDispatcher) { unique_ptr_JobDispatcher::__Cr_dtor_b7d0b(this) }
}

impl rt::Destroy for unique_ptr_0048 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0048) { unique_ptr_0048::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_0fe6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0fe6) { unique_ptr_0fe6::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_7699 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7699) { unique_ptr_7699::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_5ddf {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5ddf) { unique_ptr_5ddf::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_CaseInfo_0ab5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CaseInfo_0ab5) { unique_ptr_CaseInfo_0ab5::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8f9f_18f9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8f9f_18f9f) { __Cr_unique_ptr_8f9f_18f9f::__Cr_dtor_7616d(this) }
}

impl rt::Destroy for unique_ptr_f3d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f3d1) { unique_ptr_f3d1::__Cr_dtor_d2ac5(this) }
}

impl rt::Destroy for unique_ptr_CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeGenerator) { unique_ptr_CodeGenerator::__Cr_dtor_ac81a(this) }
}

impl rt::Destroy for unique_ptr_9718 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9718) { unique_ptr_9718::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_e2b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e2b3) { unique_ptr_e2b3::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_NodeState_ptr_3335 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NodeState_ptr_3335) { unique_ptr_NodeState_ptr_3335::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_NodeState_ptr_2f5a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NodeState_ptr_2f5a) { unique_ptr_NodeState_ptr_2f5a::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_JSHeapBroker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JSHeapBroker) { unique_ptr_JSHeapBroker::__Cr_dtor_e87a1(this) }
}

impl rt::Destroy for unique_ptr_Node_ptr_ptr_a440 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node_ptr_ptr_a440) { unique_ptr_Node_ptr_ptr_a440::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_Node_ptr_ptr_0c3c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node_ptr_ptr_0c3c) { unique_ptr_Node_ptr_ptr_0c3c::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_PipelineCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PipelineCompilationJob) {
        unique_ptr_PipelineCompilationJob::__Cr_dtor_1ca94(this)
    }
}

impl rt::Destroy for unique_ptr_NodeState_ptr_675d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NodeState_ptr_675d) { unique_ptr_NodeState_ptr_675d::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_RpoNumber_ptr_ed1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RpoNumber_ptr_ed1d) { unique_ptr_RpoNumber_ptr_ed1d::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_TurbofanPipelineStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TurbofanPipelineStatistics) {
        unique_ptr_TurbofanPipelineStatistics::__Cr_dtor_cffd1(this)
    }
}

impl rt::Destroy for unique_ptr_c277 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c277) { unique_ptr_c277::__Cr_dtor_9c6f8(this) }
}

impl rt::Destroy for unique_ptr_f13f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f13f) { unique_ptr_f13f::__Cr_dtor_87849(this) }
}

impl rt::Destroy for unique_ptr_OpIndex_ptr_dd4a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OpIndex_ptr_dd4a) { unique_ptr_OpIndex_ptr_dd4a::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_7608 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_7608) {
        unique_ptr_SnapshotData_ptr_7608::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_01fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_01fa) {
        unique_ptr_SnapshotData_ptr_01fa::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_30e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_30e8) {
        unique_ptr_SnapshotData_ptr_30e8::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_0df6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_0df6) {
        unique_ptr_SnapshotData_ptr_0df6::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_95d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_95d4) {
        unique_ptr_SnapshotData_ptr_95d4::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_b481 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_b481) {
        unique_ptr_SnapshotData_ptr_b481::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_2831 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_2831) {
        unique_ptr_SnapshotData_ptr_2831::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_058a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_058a) {
        unique_ptr_SnapshotData_ptr_058a::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_383d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_383d) {
        unique_ptr_SnapshotData_ptr_383d::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_8d53 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_8d53) {
        unique_ptr_SnapshotData_ptr_8d53::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_SnapshotData_ptr_6ae2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SnapshotData_ptr_6ae2) {
        unique_ptr_SnapshotData_ptr_6ae2::__Cr_dtor_3b767(this)
    }
}

impl rt::Destroy for unique_ptr_f83a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f83a) { unique_ptr_f83a::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_cda0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cda0) { unique_ptr_cda0::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for __Cr_unique_ptr_362e_3362e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_362e_3362e) { __Cr_unique_ptr_362e_3362e::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for __Cr_unique_ptr_9154_b9154 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_9154_b9154) { __Cr_unique_ptr_9154_b9154::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_fc6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fc6e) { unique_ptr_fc6e::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_df85 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_df85) { unique_ptr_df85::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_5037 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5037) { unique_ptr_5037::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_dea7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dea7) { unique_ptr_dea7::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for __Cr_unique_ptr_724b_0724b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_724b_0724b) { __Cr_unique_ptr_724b_0724b::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_289b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_289b) { unique_ptr_289b::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_08d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_08d0) { unique_ptr_08d0::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_Case_21d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Case_21d1) { unique_ptr_Case_21d1::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_TurboshaftCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TurboshaftCompilationJob) {
        unique_ptr_TurboshaftCompilationJob::__Cr_dtor_81a0f(this)
    }
}

impl rt::Destroy for unique_ptr_7e5c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7e5c) { unique_ptr_7e5c::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_InterpreterCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InterpreterCompilationJob) {
        unique_ptr_InterpreterCompilationJob::__Cr_dtor_ec56f(this)
    }
}

impl rt::Destroy for unique_ptr_PrototypeAssignments {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrototypeAssignments) {
        unique_ptr_PrototypeAssignments::__Cr_dtor_35127(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_dtor_4000d(this)
    }
}

impl rt::Destroy for unique_ptr_31d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_31d7) { unique_ptr_31d7::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_MaglevCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MaglevCodeGenerator) {
        unique_ptr_MaglevCodeGenerator::__Cr_dtor_b9191(this)
    }
}

impl rt::Destroy for unique_ptr_MaglevCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MaglevCompilationInfo) {
        unique_ptr_MaglevCompilationInfo::__Cr_dtor_8f934(this)
    }
}

impl rt::Destroy for unique_ptr_MaglevCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MaglevCompilationJob) {
        unique_ptr_MaglevCompilationJob::__Cr_dtor_5e206(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_JobTask_7b486 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_JobTask_7b486) { __Cr_unique_ptr_JobTask_7b486::__Cr_dtor_d2d43(this) }
}

impl rt::Destroy for unique_ptr_0944 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0944) { unique_ptr_0944::__Cr_dtor_3b767(this) }
}

impl rt::Destroy for unique_ptr_DelayedEvent_WasmModuleCompiled {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedEvent_WasmModuleCompiled) {
        unique_ptr_DelayedEvent_WasmModuleCompiled::__Cr_dtor_899cb(this)
    }
}

impl rt::Destroy for unique_ptr_47ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_47ae) { unique_ptr_47ae::__Cr_dtor_899cb(this) }
}

impl rt::Destroy for unique_ptr_DelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedEventBase) { unique_ptr_DelayedEventBase::__Cr_dtor_edc54(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Task_7a399 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Task_7a399) { __Cr_unique_ptr_Task_7a399::__Cr_dtor_08475(this) }
}

impl rt::Destroy for unique_ptr_BytecodeSequenceNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BytecodeSequenceNode) {
        unique_ptr_BytecodeSequenceNode::__Cr_dtor_05611(this)
    }
}

impl rt::Destroy for unique_ptr_RegExpMacroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RegExpMacroAssembler) {
        unique_ptr_RegExpMacroAssembler::__Cr_dtor_29b13(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_Tree_ptr_79af {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Tree_ptr_79af) { unique_ptr_Tree_ptr_79af::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_BackgroundCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BackgroundCompileJob) {
        unique_ptr_BackgroundCompileJob::__Cr_dtor_a1b58(this)
    }
}

impl rt::Destroy for unique_ptr_c729 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c729) { unique_ptr_c729::__Cr_dtor_7eaa6(this) }
}

impl rt::Destroy for unique_ptr_ClearWeakScriptHandleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClearWeakScriptHandleTask) {
        unique_ptr_ClearWeakScriptHandleTask::__Cr_dtor_7e1e2(this)
    }
}

impl rt::Destroy for unique_ptr_CompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompilationUnitBuilder) {
        unique_ptr_CompilationUnitBuilder::__Cr_dtor_a9feb(this)
    }
}

impl rt::Destroy for unique_ptr_QueueImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_QueueImpl) { unique_ptr_QueueImpl::__Cr_dtor_bee96(this) }
}

impl rt::Destroy for unique_ptr_DebugSideTableBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugSideTableBuilder) {
        unique_ptr_DebugSideTableBuilder::__Cr_dtor_45eeb(this)
    }
}

impl rt::Destroy for unique_ptr_ff60 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ff60) { unique_ptr_ff60::__Cr_dtor_c278b(this) }
}

impl rt::Destroy for unique_ptr_ValidateFunctionsTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ValidateFunctionsTask) {
        unique_ptr_ValidateFunctionsTask::__Cr_dtor_abfc8(this)
    }
}

impl rt::Destroy for unique_ptr_WasmGCForegroundTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmGCForegroundTask) {
        unique_ptr_WasmGCForegroundTask::__Cr_dtor_7555c(this)
    }
}

impl rt::Destroy for unique_ptr_WriteOutPGOTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WriteOutPGOTask) { unique_ptr_WriteOutPGOTask::__Cr_dtor_7a615(this) }
}

impl rt::Destroy for unique_ptr_AssumptionsJournal {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssumptionsJournal) { unique_ptr_AssumptionsJournal::__Cr_dtor_ca6b9(this) }
}

impl rt::Destroy for unique_ptr_AsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncCompileJob) { unique_ptr_AsyncCompileJob::__Cr_dtor_da1c8(this) }
}

impl rt::Destroy for unique_ptr_CompilationStateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompilationStateCallback) {
        unique_ptr_CompilationStateCallback::__Cr_dtor_b019b(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_CompileTask_83b8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CompileTask_83b8e) {
        __Cr_unique_ptr_CompileTask_83b8e::__Cr_dtor_65363(this)
    }
}

impl rt::Destroy for unique_ptr_AsyncStreamingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncStreamingProcessor) {
        unique_ptr_AsyncStreamingProcessor::__Cr_dtor_832ff(this)
    }
}

impl rt::Destroy for unique_ptr_CompilationEventCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompilationEventCallback) {
        unique_ptr_CompilationEventCallback::__Cr_dtor_b613d(this)
    }
}

impl rt::Destroy for unique_ptr_CompilationState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompilationState) { unique_ptr_CompilationState::__Cr_dtor_b452a(this) }
}

impl rt::Destroy for unique_ptr_DebugInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugInfo) { unique_ptr_DebugInfo::__Cr_dtor_bc3ef(this) }
}

impl rt::Destroy for unique_ptr_DebugSideTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugSideTable) { unique_ptr_DebugSideTable::__Cr_dtor_2b1ef(this) }
}

impl rt::Destroy for unique_ptr_DeserializeCodeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DeserializeCodeTask) {
        unique_ptr_DeserializeCodeTask::__Cr_dtor_f71f4(this)
    }
}

impl rt::Destroy for unique_ptr_FastApiData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FastApiData) { unique_ptr_FastApiData::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_InstantiationResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstantiationResultResolver) {
        unique_ptr_InstantiationResultResolver::__Cr_dtor_41bbe(this)
    }
}

impl rt::Destroy for unique_ptr_LiftoffFrameDescriptionForDeopt {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LiftoffFrameDescriptionForDeopt) {
        unique_ptr_LiftoffFrameDescriptionForDeopt::__Cr_dtor_40dcb(this)
    }
}

impl rt::Destroy for unique_ptr_NamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NamesProvider) { unique_ptr_NamesProvider::__Cr_dtor_bf69e(this) }
}

impl rt::Destroy for unique_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NativeModule) { unique_ptr_NativeModule::__Cr_dtor_8d890(this) }
}

impl rt::Destroy for unique_ptr_OffsetsProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OffsetsProvider) { unique_ptr_OffsetsProvider::__Cr_dtor_d0fb4(this) }
}

impl rt::Destroy for unique_ptr_ProfileInformation {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfileInformation) { unique_ptr_ProfileInformation::__Cr_dtor_f6933(this) }
}

impl rt::Destroy for unique_ptr_StackMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StackMemory) { unique_ptr_StackMemory::__Cr_dtor_4fa9a(this) }
}

impl rt::Destroy for unique_ptr_StreamingDecoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StreamingDecoder) { unique_ptr_StreamingDecoder::__Cr_dtor_f0a43(this) }
}

impl rt::Destroy for unique_ptr_DecodeFunctionBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeFunctionBody) { unique_ptr_DecodeFunctionBody::__Cr_dtor_9c77c(this) }
}

impl rt::Destroy for unique_ptr_DecodeFunctionLength {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeFunctionLength) {
        unique_ptr_DecodeFunctionLength::__Cr_dtor_b4446(this)
    }
}

impl rt::Destroy for unique_ptr_DecodeNumberOfFunctions {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeNumberOfFunctions) {
        unique_ptr_DecodeNumberOfFunctions::__Cr_dtor_5b7ea(this)
    }
}

impl rt::Destroy for unique_ptr_DecodeSectionID {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeSectionID) { unique_ptr_DecodeSectionID::__Cr_dtor_3546b(this) }
}

impl rt::Destroy for unique_ptr_DecodeSectionLength {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeSectionLength) {
        unique_ptr_DecodeSectionLength::__Cr_dtor_9e562(this)
    }
}

impl rt::Destroy for unique_ptr_DecodeSectionPayload {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodeSectionPayload) {
        unique_ptr_DecodeSectionPayload::__Cr_dtor_20a7f(this)
    }
}

impl rt::Destroy for unique_ptr_DecodingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DecodingState) { unique_ptr_DecodingState::__Cr_dtor_80b13(this) }
}

impl rt::Destroy for unique_ptr_StreamingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StreamingProcessor) { unique_ptr_StreamingProcessor::__Cr_dtor_0c6e6(this) }
}

impl rt::Destroy for unique_ptr_ValidateFunctionsStreamingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ValidateFunctionsStreamingJob) {
        unique_ptr_ValidateFunctionsStreamingJob::__Cr_dtor_2ca95(this)
    }
}

impl rt::Destroy for unique_ptr_WasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmCode) { unique_ptr_WasmCode::__Cr_dtor_3f796(this) }
}

impl rt::Destroy for unique_ptr_3f92 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3f92) { unique_ptr_3f92::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_25b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_25b3) { unique_ptr_25b3::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_IsolateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IsolateInfo) { unique_ptr_IsolateInfo::__Cr_dtor_81a4e(this) }
}

impl rt::Destroy for unique_ptr_LogCodesTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogCodesTask) { unique_ptr_LogCodesTask::__Cr_dtor_b39f0(this) }
}

impl rt::Destroy for unique_ptr_NativeModuleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NativeModuleInfo) { unique_ptr_NativeModuleInfo::__Cr_dtor_0a5f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_WasmExport_8839 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmExport_8839) { unique_ptr_WasmExport_8839::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_WasmFunctionCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmFunctionCoverageData) {
        unique_ptr_WasmFunctionCoverageData::__Cr_dtor_70f58(this)
    }
}

impl rt::Destroy for unique_ptr_WasmModuleSourceMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmModuleSourceMap) {
        unique_ptr_WasmModuleSourceMap::__Cr_dtor_41e28(this)
    }
}

impl rt::Destroy for unique_ptr_DefaultJobHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DefaultJobHandle) { unique_ptr_DefaultJobHandle::__Cr_dtor_fa3ea(this) }
}

impl rt::Destroy for unique_ptr_DefaultJobWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DefaultJobWorker) { unique_ptr_DefaultJobWorker::__Cr_dtor_118c4(this) }
}

impl rt::Destroy for unique_ptr_DefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DefaultPlatform) { unique_ptr_DefaultPlatform::__Cr_dtor_b0729(this) }
}

impl rt::Destroy for unique_ptr_WorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WorkerThread) { unique_ptr_WorkerThread::__Cr_dtor_88923(this) }
}

impl rt::Destroy for __Cr_unique_ptr_TracingController_8df68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_TracingController_8df68) {
        __Cr_unique_ptr_TracingController_8df68::__Cr_dtor_a4425(this)
    }
}

impl rt::Destroy for unique_ptr_TracedValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TracedValue) { unique_ptr_TracedValue::__Cr_dtor_88377(this) }
}

impl rt::Destroy for unique_ptr_Notification {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Notification) { unique_ptr_Notification::__Cr_dtor_2b7e1(this) }
}

impl rt::Destroy for unique_ptr_PreSerialized {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PreSerialized) { unique_ptr_PreSerialized::__Cr_dtor_ca97e(this) }
}

impl rt::Destroy for unique_ptr_ProtocolError {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProtocolError) { unique_ptr_ProtocolError::__Cr_dtor_a85d1(this) }
}

impl rt::Destroy for unique_ptr_Response {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Response) { unique_ptr_Response::__Cr_dtor_68647(this) }
}

impl rt::Destroy for unique_ptr_DeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DeferredMessage) { unique_ptr_DeferredMessage::__Cr_dtor_534ef(this) }
}

impl rt::Destroy for unique_ptr_DomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DomainDispatcher) { unique_ptr_DomainDispatcher::__Cr_dtor_57933(this) }
}

impl rt::Destroy for unique_ptr_WeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeakPtr) { unique_ptr_WeakPtr::__Cr_dtor_bf022(this) }
}

impl rt::Destroy for unique_ptr_IncomingDeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncomingDeferredMessage) {
        unique_ptr_IncomingDeferredMessage::__Cr_dtor_b8935(this)
    }
}

impl rt::Destroy for unique_ptr_OutgoingDeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OutgoingDeferredMessage) {
        unique_ptr_OutgoingDeferredMessage::__Cr_dtor_dc596(this)
    }
}

impl rt::Destroy for unique_ptr_ParserHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParserHandler) { unique_ptr_ParserHandler::__Cr_dtor_60eb5(this) }
}

impl rt::Destroy for unique_ptr_Serializable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Serializable) { unique_ptr_Serializable::__Cr_dtor_22eae(this) }
}

impl rt::Destroy for unique_ptr_State_ptr_6f9a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_State_ptr_6f9a) { unique_ptr_State_ptr_6f9a::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_BigIntMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BigIntMirror) { unique_ptr_BigIntMirror::__Cr_dtor_da542(this) }
}

impl rt::Destroy for unique_ptr_EmptyStringBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EmptyStringBuffer) { unique_ptr_EmptyStringBuffer::__Cr_dtor_1f9d0(this) }
}

impl rt::Destroy for unique_ptr_f295 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f295) { unique_ptr_f295::__Cr_dtor_c846b(this) }
}

impl rt::Destroy for unique_ptr_4a63 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4a63) { unique_ptr_4a63::__Cr_dtor_c846b(this) }
}

impl rt::Destroy for unique_ptr_5659 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5659) { unique_ptr_5659::__Cr_dtor_c846b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8dd9_98dd9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8dd9_98dd9) { __Cr_unique_ptr_8dd9_98dd9::__Cr_dtor_c846b(this) }
}

impl rt::Destroy for unique_ptr_FunctionMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionMirror) { unique_ptr_FunctionMirror::__Cr_dtor_aa57c(this) }
}

impl rt::Destroy for unique_ptr_HeapSnapshotProgress {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapSnapshotProgress) {
        unique_ptr_HeapSnapshotProgress::__Cr_dtor_f2bf5(this)
    }
}

impl rt::Destroy for unique_ptr_InspectableHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InspectableHeapObject) {
        unique_ptr_InspectableHeapObject::__Cr_dtor_6c764(this)
    }
}

impl rt::Destroy for unique_ptr_LocationMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LocationMirror) { unique_ptr_LocationMirror::__Cr_dtor_6e8d5(this) }
}

impl rt::Destroy for unique_ptr_NumberMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NumberMirror) { unique_ptr_NumberMirror::__Cr_dtor_62b6d(this) }
}

impl rt::Destroy for unique_ptr_ObjectMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectMirror) { unique_ptr_ObjectMirror::__Cr_dtor_61e4c(this) }
}

impl rt::Destroy for unique_ptr_PrimitiveValueMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrimitiveValueMirror) {
        unique_ptr_PrimitiveValueMirror::__Cr_dtor_a0a65(this)
    }
}

impl rt::Destroy for unique_ptr_StringBuffer16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringBuffer16) { unique_ptr_StringBuffer16::__Cr_dtor_d1570(this) }
}

impl rt::Destroy for unique_ptr_StringBuffer8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringBuffer8) { unique_ptr_StringBuffer8::__Cr_dtor_ff610(this) }
}

impl rt::Destroy for unique_ptr_SymbolMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SymbolMirror) { unique_ptr_SymbolMirror::__Cr_dtor_48445(this) }
}

impl rt::Destroy for unique_ptr_AsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncStackTrace) { unique_ptr_AsyncStackTrace::__Cr_dtor_46012(this) }
}

impl rt::Destroy for unique_ptr_DeepSerializationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DeepSerializationResult) {
        unique_ptr_DeepSerializationResult::__Cr_dtor_a44ff(this)
    }
}

impl rt::Destroy for unique_ptr_DisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DisassemblyCollectorImpl) {
        unique_ptr_DisassemblyCollectorImpl::__Cr_dtor_cb948(this)
    }
}

impl rt::Destroy for unique_ptr_InspectedContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InspectedContext) { unique_ptr_InspectedContext::__Cr_dtor_482c4(this) }
}

impl rt::Destroy for unique_ptr_ContextCollectedCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ContextCollectedCallbacks) {
        unique_ptr_ContextCollectedCallbacks::__Cr_dtor_4c642(this)
    }
}

impl rt::Destroy for unique_ptr_RemoteCallFrameId {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RemoteCallFrameId) { unique_ptr_RemoteCallFrameId::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_RemoteObjectId {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RemoteObjectId) { unique_ptr_RemoteObjectId::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_StringBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringBuffer) { unique_ptr_StringBuffer::__Cr_dtor_70278(this) }
}

impl rt::Destroy for unique_ptr_V8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8ConsoleMessage) { unique_ptr_V8ConsoleMessage::__Cr_dtor_f7123(this) }
}

impl rt::Destroy for unique_ptr_V8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8ConsoleMessageStorage) {
        unique_ptr_V8ConsoleMessageStorage::__Cr_dtor_176c7(this)
    }
}

impl rt::Destroy for unique_ptr_CachedScript_ptr_7284 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CachedScript_ptr_7284) {
        unique_ptr_CachedScript_ptr_7284::__Cr_dtor_492bf(this)
    }
}

impl rt::Destroy for unique_ptr_V8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8DebuggerScript) { unique_ptr_V8DebuggerScript::__Cr_dtor_d4bac(this) }
}

impl rt::Destroy for __Cr_unique_ptr_GCTask_59481 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_GCTask_59481) { __Cr_unique_ptr_GCTask_59481::__Cr_dtor_8649e(this) }
}

impl rt::Destroy for unique_ptr_HeapSnapshotTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_HeapSnapshotTask) { unique_ptr_HeapSnapshotTask::__Cr_dtor_e7742(this) }
}

impl rt::Destroy for unique_ptr_V8Inspector {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8Inspector) { unique_ptr_V8Inspector::__Cr_dtor_e12b1(this) }
}

impl rt::Destroy for unique_ptr_CancelToken {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CancelToken) { unique_ptr_CancelToken::__Cr_dtor_c3e35(this) }
}

impl rt::Destroy for unique_ptr_TerminateTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TerminateTask) { unique_ptr_TerminateTask::__Cr_dtor_be8f8(this) }
}

impl rt::Destroy for unique_ptr_V8InspectorSession {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8InspectorSession) { unique_ptr_V8InspectorSession::__Cr_dtor_599d0(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Inspectable_231ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Inspectable_231ba) {
        __Cr_unique_ptr_Inspectable_231ba::__Cr_dtor_00b35(this)
    }
}

impl rt::Destroy for unique_ptr_V8InspectorSessionImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8InspectorSessionImpl) {
        unique_ptr_V8InspectorSessionImpl::__Cr_dtor_2ad3a(this)
    }
}

impl rt::Destroy for unique_ptr_V8Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8Regex) { unique_ptr_V8Regex::__Cr_dtor_4ddf3(this) }
}

impl rt::Destroy for unique_ptr_V8StackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8StackTrace) { unique_ptr_V8StackTrace::__Cr_dtor_fee37(this) }
}

impl rt::Destroy for unique_ptr_V8StackTraceImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_V8StackTraceImpl) { unique_ptr_V8StackTraceImpl::__Cr_dtor_da7c5(this) }
}

impl rt::Destroy for unique_ptr_ValueMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ValueMirror) { unique_ptr_ValueMirror::__Cr_dtor_1ca31(this) }
}

impl rt::Destroy for unique_ptr_WrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WrapOptions) { unique_ptr_WrapOptions::__Cr_dtor_d904d(this) }
}

impl rt::Destroy for unique_ptr_BinaryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BinaryValue) { unique_ptr_BinaryValue::__Cr_dtor_9d61a(this) }
}

impl rt::Destroy for unique_ptr_ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConsoleMessage) { unique_ptr_ConsoleMessage::__Cr_dtor_16c9a(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_9092a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_9092a) {
        __Cr_unique_ptr_DomainDispatcherImpl_9092a::__Cr_dtor_bd9ad(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_SearchMatch_25ae3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SearchMatch_25ae3) {
        __Cr_unique_ptr_SearchMatch_25ae3::__Cr_dtor_8214c(this)
    }
}

impl rt::Destroy for unique_ptr_BreakLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BreakLocation) { unique_ptr_BreakLocation::__Cr_dtor_aba4b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_CallFrame_bd9ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CallFrame_bd9ae) {
        __Cr_unique_ptr_CallFrame_bd9ae::__Cr_dtor_e0c26(this)
    }
}

impl rt::Destroy for unique_ptr_DebugSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugSymbols) { unique_ptr_DebugSymbols::__Cr_dtor_0847f(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_dc3f1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_dc3f1) {
        __Cr_unique_ptr_DomainDispatcherImpl_dc3f1::__Cr_dtor_4950f(this)
    }
}

impl rt::Destroy for unique_ptr_Location {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Location) { unique_ptr_Location::__Cr_dtor_f66eb(this) }
}

impl rt::Destroy for unique_ptr_LocationRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LocationRange) { unique_ptr_LocationRange::__Cr_dtor_75205(this) }
}

impl rt::Destroy for unique_ptr_ResolvedBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ResolvedBreakpoint) { unique_ptr_ResolvedBreakpoint::__Cr_dtor_9c7f9(this) }
}

impl rt::Destroy for unique_ptr_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Scope) { unique_ptr_Scope::__Cr_dtor_7bd57(this) }
}

impl rt::Destroy for unique_ptr_ScriptPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScriptPosition) { unique_ptr_ScriptPosition::__Cr_dtor_6f0c1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_SearchMatch_f5056 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SearchMatch_f5056) {
        __Cr_unique_ptr_SearchMatch_f5056::__Cr_dtor_55797(this)
    }
}

impl rt::Destroy for unique_ptr_WasmDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmDisassemblyChunk) {
        unique_ptr_WasmDisassemblyChunk::__Cr_dtor_7263a(this)
    }
}

impl rt::Destroy for unique_ptr_DictionaryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DictionaryValue) { unique_ptr_DictionaryValue::__Cr_dtor_711f2(this) }
}

impl rt::Destroy for unique_ptr_FundamentalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FundamentalValue) { unique_ptr_FundamentalValue::__Cr_dtor_90028(this) }
}

impl rt::Destroy for unique_ptr_CollectGarbageCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CollectGarbageCallback) {
        unique_ptr_CollectGarbageCallback::__Cr_dtor_206e7(this)
    }
}

impl rt::Destroy for unique_ptr_TakeHeapSnapshotCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TakeHeapSnapshotCallback) {
        unique_ptr_TakeHeapSnapshotCallback::__Cr_dtor_290d8(this)
    }
}

impl rt::Destroy for unique_ptr_CollectGarbageCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CollectGarbageCallbackImpl) {
        unique_ptr_CollectGarbageCallbackImpl::__Cr_dtor_00176(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_4dfe4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_4dfe4) {
        __Cr_unique_ptr_DomainDispatcherImpl_4dfe4::__Cr_dtor_5d535(this)
    }
}

impl rt::Destroy for unique_ptr_SamplingHeapProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SamplingHeapProfile) {
        unique_ptr_SamplingHeapProfile::__Cr_dtor_a41d4(this)
    }
}

impl rt::Destroy for unique_ptr_SamplingHeapProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SamplingHeapProfileNode) {
        unique_ptr_SamplingHeapProfileNode::__Cr_dtor_d2565(this)
    }
}

impl rt::Destroy for unique_ptr_SamplingHeapProfileSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SamplingHeapProfileSample) {
        unique_ptr_SamplingHeapProfileSample::__Cr_dtor_00462(this)
    }
}

impl rt::Destroy for unique_ptr_TakeHeapSnapshotCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TakeHeapSnapshotCallbackImpl) {
        unique_ptr_TakeHeapSnapshotCallbackImpl::__Cr_dtor_98a66(this)
    }
}

impl rt::Destroy for unique_ptr_ListValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ListValue) { unique_ptr_ListValue::__Cr_dtor_e76bc(this) }
}

impl rt::Destroy for unique_ptr_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Object) { unique_ptr_Object::__Cr_dtor_018c9(this) }
}

impl rt::Destroy for unique_ptr_CoverageRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CoverageRange) { unique_ptr_CoverageRange::__Cr_dtor_bd60a(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_d24ed {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_d24ed) {
        __Cr_unique_ptr_DomainDispatcherImpl_d24ed::__Cr_dtor_10701(this)
    }
}

impl rt::Destroy for unique_ptr_FunctionCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionCoverage) { unique_ptr_FunctionCoverage::__Cr_dtor_ebb7b(this) }
}

impl rt::Destroy for unique_ptr_PositionTickInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PositionTickInfo) { unique_ptr_PositionTickInfo::__Cr_dtor_a7a8e(this) }
}

impl rt::Destroy for unique_ptr_Profile {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Profile) { unique_ptr_Profile::__Cr_dtor_8840c(this) }
}

impl rt::Destroy for unique_ptr_ProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfileNode) { unique_ptr_ProfileNode::__Cr_dtor_a7a1a(this) }
}

impl rt::Destroy for unique_ptr_ScriptCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScriptCoverage) { unique_ptr_ScriptCoverage::__Cr_dtor_4c9bf(this) }
}

impl rt::Destroy for unique_ptr_AwaitPromiseCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AwaitPromiseCallbackImpl) {
        unique_ptr_AwaitPromiseCallbackImpl::__Cr_dtor_6cada(this)
    }
}

impl rt::Destroy for unique_ptr_AwaitPromiseCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AwaitPromiseCallback) {
        unique_ptr_AwaitPromiseCallback::__Cr_dtor_d3ac0(this)
    }
}

impl rt::Destroy for unique_ptr_CallFunctionOnCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallFunctionOnCallback) {
        unique_ptr_CallFunctionOnCallback::__Cr_dtor_bd513(this)
    }
}

impl rt::Destroy for unique_ptr_EvaluateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EvaluateCallback) { unique_ptr_EvaluateCallback::__Cr_dtor_2c63d(this) }
}

impl rt::Destroy for unique_ptr_RunScriptCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RunScriptCallback) { unique_ptr_RunScriptCallback::__Cr_dtor_2fac7(this) }
}

impl rt::Destroy for unique_ptr_TerminateExecutionCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TerminateExecutionCallback) {
        unique_ptr_TerminateExecutionCallback::__Cr_dtor_afdcd(this)
    }
}

impl rt::Destroy for unique_ptr_CallArgument {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallArgument) { unique_ptr_CallArgument::__Cr_dtor_b012c(this) }
}

impl rt::Destroy for __Cr_unique_ptr_CallFrame_2b440 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_CallFrame_2b440) {
        __Cr_unique_ptr_CallFrame_2b440::__Cr_dtor_de40d(this)
    }
}

impl rt::Destroy for unique_ptr_CallFunctionOnCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallFunctionOnCallbackImpl) {
        unique_ptr_CallFunctionOnCallbackImpl::__Cr_dtor_8e5fe(this)
    }
}

impl rt::Destroy for unique_ptr_CustomPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CustomPreview) { unique_ptr_CustomPreview::__Cr_dtor_a51e8(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DeepSerializedValue_2f7ec {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DeepSerializedValue_2f7ec) {
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::__Cr_dtor_2867c(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_f1857 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_f1857) {
        __Cr_unique_ptr_DomainDispatcherImpl_f1857::__Cr_dtor_9b2a0(this)
    }
}

impl rt::Destroy for unique_ptr_EntryPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EntryPreview) { unique_ptr_EntryPreview::__Cr_dtor_a399a(this) }
}

impl rt::Destroy for unique_ptr_EvaluateCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_EvaluateCallbackImpl) {
        unique_ptr_EvaluateCallbackImpl::__Cr_dtor_52cca(this)
    }
}

impl rt::Destroy for unique_ptr_ExceptionDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExceptionDetails) { unique_ptr_ExceptionDetails::__Cr_dtor_19824(this) }
}

impl rt::Destroy for unique_ptr_ExecutionContextDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExecutionContextDescription) {
        unique_ptr_ExecutionContextDescription::__Cr_dtor_7e8cc(this)
    }
}

impl rt::Destroy for unique_ptr_InternalPropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InternalPropertyDescriptor) {
        unique_ptr_InternalPropertyDescriptor::__Cr_dtor_7ee61(this)
    }
}

impl rt::Destroy for unique_ptr_ObjectPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectPreview) { unique_ptr_ObjectPreview::__Cr_dtor_f5c74(this) }
}

impl rt::Destroy for unique_ptr_PrivatePropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrivatePropertyDescriptor) {
        unique_ptr_PrivatePropertyDescriptor::__Cr_dtor_7cc39(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_PropertyDescriptor_dfb65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65) {
        __Cr_unique_ptr_PropertyDescriptor_dfb65::__Cr_dtor_c4f12(this)
    }
}

impl rt::Destroy for unique_ptr_PropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PropertyPreview) { unique_ptr_PropertyPreview::__Cr_dtor_1e2b3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_RemoteObject_46b3c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_RemoteObject_46b3c) {
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(this)
    }
}

impl rt::Destroy for unique_ptr_RunScriptCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RunScriptCallbackImpl) {
        unique_ptr_RunScriptCallbackImpl::__Cr_dtor_f2798(this)
    }
}

impl rt::Destroy for unique_ptr_SerializationOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SerializationOptions) {
        unique_ptr_SerializationOptions::__Cr_dtor_29ece(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_StackTrace_d8333 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_StackTrace_d8333) {
        __Cr_unique_ptr_StackTrace_d8333::__Cr_dtor_c664c(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_StackTraceId_8b5b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_StackTraceId_8b5b0) {
        __Cr_unique_ptr_StackTraceId_8b5b0::__Cr_dtor_92a94(this)
    }
}

impl rt::Destroy for unique_ptr_TerminateExecutionCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TerminateExecutionCallbackImpl) {
        unique_ptr_TerminateExecutionCallbackImpl::__Cr_dtor_f0333(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Domain_c2cac {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Domain_c2cac) { __Cr_unique_ptr_Domain_c2cac::__Cr_dtor_ad01e(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Domain_886c1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Domain_886c1) { __Cr_unique_ptr_Domain_886c1::__Cr_dtor_71474(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DomainDispatcherImpl_4747e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DomainDispatcherImpl_4747e) {
        __Cr_unique_ptr_DomainDispatcherImpl_4747e::__Cr_dtor_b7d9e(this)
    }
}

impl rt::Destroy for unique_ptr_StringValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringValue) { unique_ptr_StringValue::__Cr_dtor_56d73(this) }
}

impl rt::Destroy for unique_ptr_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Value) { unique_ptr_Value::__Cr_dtor_4d067(this) }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn new_Heap_a6d6(__u: *mut __Cr_unique_ptr_Heap_aa969) -> Self {
        let p_ = __Cr_unique_ptr_Heap_aa969::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Heap>() } else { &raw mut (*p_).base_Heap },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Heap>::new::<crate::src::heap::cppgc_internal::heap::Heap>(
            *__Cr_unique_ptr_Heap_aa969::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_76a6f(this: *mut Self) {
        Self::__Cr_reset_Heap_ptr_b79c7(this, std::ptr::null_mut::<Heap>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Heap_ptr_b79c7(this: *mut Self, __p: *mut Heap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Heap> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Heap_ptr_const_2b9bb(tmp);
        }
    }
}

impl unique_ptr_Visitor {
    #[inline]
    pub unsafe fn new_7239(__u: *mut unique_ptr_ConcurrentMarkingVisitor) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ConcurrentMarkingVisitor::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Visitor>::new::<ConcurrentMarkingVisitor>(
            *unique_ptr_ConcurrentMarkingVisitor::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_be5c(__u: *mut unique_ptr_UnifiedHeapVerificationVisitor) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_UnifiedHeapVerificationVisitor::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Visitor>::new::<UnifiedHeapVerificationVisitor>(
            *unique_ptr_UnifiedHeapVerificationVisitor::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_20e83(this: *mut Self) { Self::reset_Visitor_ptr(this, std::ptr::null_mut::<Visitor>()); }

    #[inline]
    pub unsafe fn reset_Visitor_ptr(this: *mut Self, __p: *mut Visitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Visitor> { _empty: 0, _of: std::marker::PhantomData }.call_Visitor_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CppHeap_ec652 {
    #[inline]
    pub unsafe fn new_CppHeap_abe2(__u: *mut __Cr_unique_ptr_CppHeap_84e1f) -> Self {
        let p_ = __Cr_unique_ptr_CppHeap_84e1f::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<CppHeap>() } else { &raw mut (*p_).base_CppHeap },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<CppHeap>::new::<crate::src::heap::cppgc_js::cpp_heap::CppHeap>(
            *__Cr_unique_ptr_CppHeap_84e1f::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5c68f(this: *mut Self) {
        Self::__Cr_reset_CppHeap_ptr_bb25e(this, std::ptr::null_mut::<CppHeap>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_CppHeap_ptr_bb25e(this: *mut Self, __p: *mut CppHeap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CppHeap> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_CppHeap_ptr_const_b7889(tmp);
        }
    }
}

impl unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn new_991d(__u: *mut unique_ptr_CancelableIdleTask) -> Self {
        let p_ = unique_ptr_CancelableIdleTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<IdleTask>() } else { &raw mut (*p_).base_IdleTask },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<IdleTask>::new::<CancelableIdleTask>(
            *unique_ptr_CancelableIdleTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29736(this: *mut Self) { Self::reset_IdleTask_ptr(this, std::ptr::null_mut::<IdleTask>()); }

    #[inline]
    pub unsafe fn reset_IdleTask_ptr(this: *mut Self, __p: *mut IdleTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IdleTask> { _empty: 0, _of: std::marker::PhantomData }.call_IdleTask_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Task_abff1 {
    #[inline]
    pub unsafe fn new_AsyncGC_2c18(__u: *mut unique_ptr_AsyncGC) -> Self {
        let p_ = unique_ptr_AsyncGC::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<AsyncGC>(*unique_ptr_AsyncGC::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7b6f(__u: *mut unique_ptr_7cfa) -> Self {
        let p_ = unique_ptr_7cfa::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<BackgroundCollectionInterruptTask>(*unique_ptr_7cfa::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_5577(__u: *mut unique_ptr_ActivateMemoryReducerTask) -> Self {
        let p_ = unique_ptr_ActivateMemoryReducerTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<ActivateMemoryReducerTask>(
            *unique_ptr_ActivateMemoryReducerTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5078(__u: *mut unique_ptr_AsyncWaiterTimeoutTask) -> Self {
        let p_ = unique_ptr_AsyncWaiterTimeoutTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<AsyncWaiterTimeoutTask>(
            *unique_ptr_AsyncWaiterTimeoutTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_CancelableTask_9def(__u: *mut unique_ptr_CancelableTask) -> Self {
        let p_ = unique_ptr_CancelableTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<CancelableTask>(*unique_ptr_CancelableTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_76b4(__u: *mut unique_ptr_FinalizationRegistryCleanupTask) -> Self {
        let p_ = unique_ptr_FinalizationRegistryCleanupTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<FinalizationRegistryCleanupTask>(
            *unique_ptr_FinalizationRegistryCleanupTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f114(__u: *mut unique_ptr_GlobalSafepointInterruptTask) -> Self {
        let p_ = unique_ptr_GlobalSafepointInterruptTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<GlobalSafepointInterruptTask>(
            *unique_ptr_GlobalSafepointInterruptTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_HeartbeatTask_fbd6(__u: *mut unique_ptr_HeartbeatTask) -> Self {
        let p_ = unique_ptr_HeartbeatTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<HeartbeatTask>(*unique_ptr_HeartbeatTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Task_e1bf(__u: *mut __Cr_unique_ptr_Task_e9f22) -> Self {
        let p_ = __Cr_unique_ptr_Task_e9f22::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<IncrementalMarkingJob_Task>(
            *__Cr_unique_ptr_Task_e9f22::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TimerTask_4aeb(__u: *mut __Cr_unique_ptr_TimerTask_95446) -> Self {
        let p_ = __Cr_unique_ptr_TimerTask_95446::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<LimitBasedMemoryReducer_TimerTask>(
            *__Cr_unique_ptr_TimerTask_95446::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f9c0(__u: *mut unique_ptr_ReleasePooledChunksTask) -> Self {
        let p_ = unique_ptr_ReleasePooledChunksTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<MemoryPool_ReleasePooledChunksTask>(
            *unique_ptr_ReleasePooledChunksTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_8540(__u: *mut unique_ptr_MemoryPressureInterruptTask) -> Self {
        let p_ = unique_ptr_MemoryPressureInterruptTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<MemoryPressureInterruptTask>(
            *unique_ptr_MemoryPressureInterruptTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TimerTask_4d8e(__u: *mut __Cr_unique_ptr_TimerTask_38cf4) -> Self {
        let p_ = __Cr_unique_ptr_TimerTask_38cf4::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<MemoryReducer_TimerTask>(
            *__Cr_unique_ptr_TimerTask_38cf4::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_Task_71bf(__u: *mut __Cr_unique_ptr_Task_a41a4) -> Self {
        let p_ = __Cr_unique_ptr_Task_a41a4::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<MinorGCJob_Task>(*__Cr_unique_ptr_Task_a41a4::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1cf7(__u: *mut unique_ptr_ResolveAsyncWaiterPromisesTask) -> Self {
        let p_ = unique_ptr_ResolveAsyncWaiterPromisesTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<ResolveAsyncWaiterPromisesTask>(
            *unique_ptr_ResolveAsyncWaiterPromisesTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4061(__u: *mut unique_ptr_StressConcurrentAllocationTask) -> Self {
        let p_ = unique_ptr_StressConcurrentAllocationTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<StressConcurrentAllocationTask>(
            *unique_ptr_StressConcurrentAllocationTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0152(__u: *mut unique_ptr_TaskOnContextDispose) -> Self {
        let p_ = unique_ptr_TaskOnContextDispose::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<TaskOnContextDispose>(
            *unique_ptr_TaskOnContextDispose::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_dc97(__u: *mut unique_ptr_ClearWeakScriptHandleTask) -> Self {
        let p_ = unique_ptr_ClearWeakScriptHandleTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<ClearWeakScriptHandleTask>(
            *unique_ptr_ClearWeakScriptHandleTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_74fb(__u: *mut unique_ptr_WasmGCForegroundTask) -> Self {
        let p_ = unique_ptr_WasmGCForegroundTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<WasmGCForegroundTask>(
            *unique_ptr_WasmGCForegroundTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_CompileTask_84f9(__u: *mut __Cr_unique_ptr_CompileTask_83b8e) -> Self {
        let p_ = __Cr_unique_ptr_CompileTask_83b8e::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<AsyncCompileJob_CompileTask>(
            *__Cr_unique_ptr_CompileTask_83b8e::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_LogCodesTask_520d(__u: *mut unique_ptr_LogCodesTask) -> Self {
        let p_ = unique_ptr_LogCodesTask::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_Task },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Task>::new::<WasmEngine_LogCodesTask>(*unique_ptr_LogCodesTask::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Task_ref_7f4da(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Task_ptr_6c454(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_82e25(this: *mut Self) {
        Self::__Cr_reset_Task_ptr_6c454(this, std::ptr::null_mut::<Task>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Task_ptr_6c454(this: *mut Self, __p: *mut Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Task> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Task_ptr_const_59a87(tmp);
        }
    }
}

impl unique_ptr_ConsumedPreparseData {
    #[inline]
    pub unsafe fn new_8920(__u: *mut unique_ptr_OnHeapConsumedPreparseData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_OnHeapConsumedPreparseData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<ConsumedPreparseData>::new::<OnHeapConsumedPreparseData>(
            *unique_ptr_OnHeapConsumedPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_9349(__u: *mut unique_ptr_ZoneConsumedPreparseData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ZoneConsumedPreparseData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<ConsumedPreparseData>::new::<ZoneConsumedPreparseData>(
            *unique_ptr_ZoneConsumedPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b43ad(this: *mut Self) {
        Self::reset_ConsumedPreparseData_ptr(this, std::ptr::null_mut::<ConsumedPreparseData>());
    }

    #[inline]
    pub unsafe fn reset_ConsumedPreparseData_ptr(this: *mut Self, __p: *mut ConsumedPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConsumedPreparseData_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodingState {
    #[inline]
    pub unsafe fn new_b6c1(__u: *mut unique_ptr_DecodeNumberOfFunctions) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_DecodeNumberOfFunctions::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<StreamingDecoder_DecodingState>::new::<StreamingDecoder_DecodeNumberOfFunctions>(
            *unique_ptr_DecodeNumberOfFunctions::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f177(__u: *mut unique_ptr_DecodeSectionLength) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_DecodeSectionLength::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<StreamingDecoder_DecodingState>::new::<StreamingDecoder_DecodeSectionLength>(
            *unique_ptr_DecodeSectionLength::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_unique_ptr_DecodingState_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DecodingState_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_80b13(this: *mut Self) {
        Self::reset_DecodingState_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodingState>());
    }

    #[inline]
    pub unsafe fn reset_DecodingState_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodingState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodingState> { _empty: 0, _of: std::marker::PhantomData }
                .call_DecodingState_ptr(tmp);
        }
    }
}

impl unique_ptr_ValueMirror {
    #[inline]
    pub unsafe fn new_BigIntMirror_92cf(__u: *mut unique_ptr_BigIntMirror) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_BigIntMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<ValueMirror>::new::<BigIntMirror>(*unique_ptr_BigIntMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_FunctionMirror_9ee3(__u: *mut unique_ptr_FunctionMirror) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_FunctionMirror::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<ValueMirror>::new::<FunctionMirror>(*unique_ptr_FunctionMirror::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_LocationMirror_3fff(__u: *mut unique_ptr_LocationMirror) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_LocationMirror::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<ValueMirror>::new::<LocationMirror>(*unique_ptr_LocationMirror::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_NumberMirror_abc6(__u: *mut unique_ptr_NumberMirror) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_NumberMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<ValueMirror>::new::<NumberMirror>(*unique_ptr_NumberMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SymbolMirror_6228(__u: *mut unique_ptr_SymbolMirror) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_SymbolMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<ValueMirror>::new::<SymbolMirror>(*unique_ptr_SymbolMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn op_assign_unique_ptr_ValueMirror_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ValueMirror_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1ca31(this: *mut Self) {
        Self::reset_ValueMirror_ptr(this, std::ptr::null_mut::<ValueMirror>());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_17b9c(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_ValueMirror_ptr(this, std::ptr::null_mut::<ValueMirror>());
        this
    }

    #[inline]
    pub unsafe fn reset_ValueMirror_ptr(this: *mut Self, __p: *mut ValueMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ValueMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_ValueMirror_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_SearchMatch_25ae3 {
    #[inline]
    pub unsafe fn new_SearchMatch_5850(__u: *mut __Cr_unique_ptr_SearchMatch_f5056) -> Self {
        let p_ = __Cr_unique_ptr_SearchMatch_f5056::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<SearchMatch>() } else { &raw mut (*p_).base_SearchMatch },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<SearchMatch>::new::<crate::gen_::src::inspector::protocol::Debugger::SearchMatch>(
            *__Cr_unique_ptr_SearchMatch_f5056::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8214c(this: *mut Self) {
        Self::__Cr_reset_SearchMatch_ptr_1744b(this, std::ptr::null_mut::<SearchMatch>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_SearchMatch_ptr_1744b(this: *mut Self, __p: *mut SearchMatch) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SearchMatch> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_SearchMatch_ptr_const_bfbce(tmp);
        }
    }
}

impl __Cr_unique_ptr_RemoteObject_1e809 {
    #[inline]
    pub unsafe fn new_RemoteObject_ee0e(__u: *mut __Cr_unique_ptr_RemoteObject_46b3c) -> Self {
        let p_ = __Cr_unique_ptr_RemoteObject_46b3c::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::RemoteObject>()
            } else {
                &raw mut (*p_).base_RemoteObject
            },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<crate::gen_::include::inspector::Runtime::RemoteObject>::new::<RemoteObject>(
            *__Cr_unique_ptr_RemoteObject_46b3c::get_deleter(__u),
        );
        this
    }
}

impl __Cr_unique_ptr_StackTrace_df7a0 {
    #[inline]
    pub unsafe fn new_StackTrace_e347(__u: *mut __Cr_unique_ptr_StackTrace_d8333) -> Self {
        let p_ = __Cr_unique_ptr_StackTrace_d8333::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::StackTrace>()
            } else {
                &raw mut (*p_).base_StackTrace
            },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<crate::gen_::include::inspector::Runtime::StackTrace>::new::<StackTrace>(
            *__Cr_unique_ptr_StackTrace_d8333::get_deleter(__u),
        );
        this
    }
}

impl __Cr_unique_ptr_StackTraceId_4ced2 {
    #[inline]
    pub unsafe fn new_StackTraceId_25c5(__u: *mut __Cr_unique_ptr_StackTraceId_8b5b0) -> Self {
        let p_ = __Cr_unique_ptr_StackTraceId_8b5b0::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::StackTraceId>()
            } else {
                &raw mut (*p_).base_StackTraceId
            },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<crate::gen_::include::inspector::Runtime::StackTraceId>::new::<StackTraceId>(
            *__Cr_unique_ptr_StackTraceId_8b5b0::get_deleter(__u),
        );
        this
    }
}

impl __Cr_unique_ptr_Domain_c2cac {
    #[inline]
    pub unsafe fn new_Domain_e1be(__u: *mut __Cr_unique_ptr_Domain_886c1) -> Self {
        let p_ = __Cr_unique_ptr_Domain_886c1::release(__u);
        let this = Self {
            __ptr_: if p_.is_null() { std::ptr::null_mut::<Domain>() } else { &raw mut (*p_).base_Domain },
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<Domain>::new::<crate::gen_::src::inspector::protocol::Schema::Domain>(
            *__Cr_unique_ptr_Domain_886c1::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ad01e(this: *mut Self) {
        Self::__Cr_reset_Domain_ptr_7aa54(this, std::ptr::null_mut::<Domain>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Domain_ptr_7aa54(this: *mut Self, __p: *mut Domain) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Domain> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Domain_ptr_const_25079(tmp);
        }
    }
}

impl unique_ptr_CompactionWorklists {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CompactionWorklists_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CompactionWorklists_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a69c5(this: *mut Self) {
        Self::reset_CompactionWorklists_ptr(this, std::ptr::null_mut::<CompactionWorklists>());
    }

    #[inline]
    pub unsafe fn reset_CompactionWorklists_ptr(this: *mut Self, __p: *mut CompactionWorklists) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompactionWorklists> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompactionWorklists_ptr(tmp);
        }
    }
}

impl unique_ptr_MetricRecorder {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MetricRecorder_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MetricRecorder_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_730cc(this: *mut Self) {
        Self::reset_MetricRecorder_ptr(this, std::ptr::null_mut::<MetricRecorder>());
    }

    #[inline]
    pub unsafe fn reset_MetricRecorder_ptr(this: *mut Self, __p: *mut MetricRecorder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MetricRecorder> { _empty: 0, _of: std::marker::PhantomData }
                .call_MetricRecorder_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_b539b<SlotSet, BasePage_SlotSetDeleter> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SlotSet_SlotSetDeleter_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SlotSet_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_72191(this: *mut Self) { Self::reset_SlotSet_ptr(this, std::ptr::null_mut::<SlotSet>()); }

    #[inline]
    pub unsafe fn op_deref_SlotSet_ptr_0(self) -> *mut SlotSet { self.__ptr_ }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }

    #[inline]
    pub unsafe fn reset_SlotSet_ptr(this: *mut Self, __p: *mut SlotSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            BasePage_SlotSetDeleter::call(&raw const (*this).__deleter_, tmp);
        }
    }
}

impl __Cr_unique_ptr_Local_73533 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Local_ref_9ed14(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Local_ptr_82d25(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c2d37(this: *mut Self) {
        Self::__Cr_reset_Local_ptr_82d25(this, std::ptr::null_mut::<Worklist_Local<*mut *const rt::c_void, 256>>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Local_ptr_82d25(this: *mut Self, __p: *mut Worklist_Local<*mut *const rt::c_void, 256>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            default_delete_Local { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_Local_ptr_const_fd71a(tmp);
        }
    }
}

impl unique_ptr_8dff {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_8dff_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_T_6ea35(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl unique_ptr_BreakIterator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BreakIterator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BreakIterator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8a89f(this: *mut Self) {
        Self::reset_BreakIterator_ptr(this, std::ptr::null_mut::<BreakIterator>());
    }

    #[inline]
    pub unsafe fn reset_BreakIterator_ptr(this: *mut Self, __p: *mut BreakIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_BreakIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_Calendar {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Calendar_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Calendar_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0a303(this: *mut Self) { Self::reset_Calendar_ptr(this, std::ptr::null_mut::<Calendar>()); }

    #[inline]
    pub unsafe fn reset_Calendar_ptr(this: *mut Self, __p: *mut Calendar) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Calendar> { _empty: 0, _of: std::marker::PhantomData }.call_Calendar_ptr(tmp);
        }
    }
}

impl unique_ptr_PluralRules {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PluralRules_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PluralRules_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_09e5f(this: *mut Self) {
        Self::reset_PluralRules_ptr(this, std::ptr::null_mut::<PluralRules>());
    }

    #[inline]
    pub unsafe fn reset_PluralRules_ptr(this: *mut Self, __p: *mut PluralRules) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PluralRules> { _empty: 0, _of: std::marker::PhantomData }
                .call_PluralRules_ptr(tmp);
        }
    }
}

impl unique_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SimpleDateFormat_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SimpleDateFormat_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0fcda(this: *mut Self) {
        Self::reset_SimpleDateFormat_ptr(this, std::ptr::null_mut::<SimpleDateFormat>());
    }

    #[inline]
    pub unsafe fn reset_SimpleDateFormat_ptr(this: *mut Self, __p: *mut SimpleDateFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SimpleDateFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_SimpleDateFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TimeZone {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_TimeZone_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TimeZone_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a705e(this: *mut Self) { Self::reset_TimeZone_ptr(this, std::ptr::null_mut::<TimeZone>()); }

    #[inline]
    pub unsafe fn reset_TimeZone_ptr(this: *mut Self, __p: *mut TimeZone) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TimeZone> { _empty: 0, _of: std::marker::PhantomData }.call_TimeZone_ptr(tmp);
        }
    }
}

impl unique_ptr_UnicodeString {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_UnicodeString_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_UnicodeString_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c487d(this: *mut Self) {
        Self::reset_UnicodeString_ptr(this, std::ptr::null_mut::<UnicodeString>());
    }

    #[inline]
    pub unsafe fn reset_UnicodeString_ptr(this: *mut Self, __p: *mut UnicodeString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnicodeString> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnicodeString_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_i32_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_T_1e675(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl unique_ptr_vector_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_BreakLocation_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_BreakLocation_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_13f66(this: *mut Self) {
        Self::reset_vector_unique_ptr_BreakLocation_ptr(this, std::ptr::null_mut::<vector_unique_ptr_BreakLocation>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_BreakLocation_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_BreakLocation,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_BreakLocation> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_BreakLocation_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_vector_unique_ptr_CallFrame_ref_483bf(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::__Cr_reset_vector_unique_ptr_CallFrame_ptr_61bd7(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_88fc4(this: *mut Self) {
        Self::__Cr_reset_vector_unique_ptr_CallFrame_ptr_61bd7(
            this,
            std::ptr::null_mut::<__Cr_vector_unique_ptr_CallFrame_38dbf>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_vector_unique_ptr_CallFrame_ptr_61bd7(
        this: *mut Self,
        __p: *mut __Cr_vector_unique_ptr_CallFrame_38dbf,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__Cr_vector_unique_ptr_CallFrame_38dbf> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_vector_unique_ptr_CallFrame_ptr_const_a6cc2(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_DebugSymbols_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_DebugSymbols_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e3084(this: *mut Self) {
        Self::reset_vector_unique_ptr_DebugSymbols_ptr(this, std::ptr::null_mut::<vector_unique_ptr_DebugSymbols>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_DebugSymbols_ptr(this: *mut Self, __p: *mut vector_unique_ptr_DebugSymbols) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_DebugSymbols> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_DebugSymbols_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_Location {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_Location_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_Location_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_80eff(this: *mut Self) {
        Self::reset_vector_unique_ptr_Location_ptr(this, std::ptr::null_mut::<vector_unique_ptr_Location>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_Location_ptr(this: *mut Self, __p: *mut vector_unique_ptr_Location) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_Location> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_Location_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_LocationRange_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_LocationRange_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_defb0(this: *mut Self) {
        Self::reset_vector_unique_ptr_LocationRange_ptr(this, std::ptr::null_mut::<vector_unique_ptr_LocationRange>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_LocationRange_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_LocationRange,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_LocationRange> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_LocationRange_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_Scope {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_Scope_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_Scope_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e3375(this: *mut Self) {
        Self::reset_vector_unique_ptr_Scope_ptr(this, std::ptr::null_mut::<vector_unique_ptr_Scope>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_Scope_ptr(this: *mut Self, __p: *mut vector_unique_ptr_Scope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_Scope> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_Scope_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_ScriptPosition_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_ScriptPosition_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_93eac(this: *mut Self) {
        Self::reset_vector_unique_ptr_ScriptPosition_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_ScriptPosition>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_ScriptPosition_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_ScriptPosition,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_ScriptPosition> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_ScriptPosition_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_SearchMatch {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_SearchMatch_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_SearchMatch_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c5c2d(this: *mut Self) {
        Self::reset_vector_unique_ptr_SearchMatch_ptr(
            this,
            std::ptr::null_mut::<__Cr_vector_unique_ptr_SearchMatch_c7530>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_SearchMatch_ptr(
        this: *mut Self,
        __p: *mut __Cr_vector_unique_ptr_SearchMatch_c7530,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__Cr_vector_unique_ptr_SearchMatch_c7530> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_SearchMatch_ptr(tmp);
        }
    }
}

impl unique_ptr_13db {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_13db_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_002f_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4e8e6(this: *mut Self) {
        Self::reset_vector_002f_ptr(this, std::ptr::null_mut::<vector_002f>());
    }

    #[inline]
    pub unsafe fn reset_vector_002f_ptr(this: *mut Self, __p: *mut vector_002f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_002f> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_002f_ptr(tmp);
        }
    }
}

impl unique_ptr_c51f {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_c51f_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_c41a_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9a6a9(this: *mut Self) {
        Self::reset_vector_c41a_ptr(this, std::ptr::null_mut::<vector_c41a>());
    }

    #[inline]
    pub unsafe fn reset_vector_c41a_ptr(this: *mut Self, __p: *mut vector_c41a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_c41a> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_c41a_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_CoverageRange_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_CoverageRange_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_706a5(this: *mut Self) {
        Self::reset_vector_unique_ptr_CoverageRange_ptr(this, std::ptr::null_mut::<vector_unique_ptr_CoverageRange>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_CoverageRange_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_CoverageRange,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_CoverageRange> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_CoverageRange_ptr(tmp);
        }
    }
}

impl unique_ptr_d8fe {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_d8fe_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_FunctionCoverage_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d52ec(this: *mut Self) {
        Self::reset_vector_unique_ptr_FunctionCoverage_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_FunctionCoverage>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_FunctionCoverage_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_FunctionCoverage,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_FunctionCoverage> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_FunctionCoverage_ptr(tmp);
        }
    }
}

impl unique_ptr_61b4 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_61b4_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_PositionTickInfo_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6f595(this: *mut Self) {
        Self::reset_vector_unique_ptr_PositionTickInfo_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_PositionTickInfo>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_PositionTickInfo_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_PositionTickInfo,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_PositionTickInfo> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_PositionTickInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_ProfileNode_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_ProfileNode_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bcbb6(this: *mut Self) {
        Self::reset_vector_unique_ptr_ProfileNode_ptr(this, std::ptr::null_mut::<vector_unique_ptr_ProfileNode>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_ProfileNode_ptr(this: *mut Self, __p: *mut vector_unique_ptr_ProfileNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_ProfileNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_ProfileNode_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_ScriptCoverage_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_ScriptCoverage_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6a166(this: *mut Self) {
        Self::reset_vector_unique_ptr_ScriptCoverage_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_ScriptCoverage>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_ScriptCoverage_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_ScriptCoverage,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_ScriptCoverage> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_ScriptCoverage_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_CallArgument_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_CallArgument_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_562d7(this: *mut Self) {
        Self::reset_vector_unique_ptr_CallArgument_ptr(this, std::ptr::null_mut::<vector_unique_ptr_CallArgument>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_CallArgument_ptr(this: *mut Self, __p: *mut vector_unique_ptr_CallArgument) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_CallArgument> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_CallArgument_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_vector_unique_ptr_CallFrame_ref_49184(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::__Cr_reset_vector_unique_ptr_CallFrame_ptr_45022(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_37ad4(this: *mut Self) {
        Self::__Cr_reset_vector_unique_ptr_CallFrame_ptr_45022(
            this,
            std::ptr::null_mut::<__Cr_vector_unique_ptr_CallFrame_bff3d>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_vector_unique_ptr_CallFrame_ptr_45022(
        this: *mut Self,
        __p: *mut __Cr_vector_unique_ptr_CallFrame_bff3d,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__Cr_vector_unique_ptr_CallFrame_bff3d> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_vector_unique_ptr_CallFrame_ptr_const_f7dc3(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_EntryPreview_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_EntryPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1a527(this: *mut Self) {
        Self::reset_vector_unique_ptr_EntryPreview_ptr(this, std::ptr::null_mut::<vector_unique_ptr_EntryPreview>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_EntryPreview_ptr(this: *mut Self, __p: *mut vector_unique_ptr_EntryPreview) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_EntryPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_EntryPreview_ptr(tmp);
        }
    }
}

impl unique_ptr_f3a3 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_f3a3_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_db6f_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8c69f(this: *mut Self) {
        Self::reset_vector_db6f_ptr(this, std::ptr::null_mut::<vector_db6f>());
    }

    #[inline]
    pub unsafe fn reset_vector_db6f_ptr(this: *mut Self, __p: *mut vector_db6f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_db6f> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_db6f_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_51e9_751e9 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_51e9_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_0004_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_617b1(this: *mut Self) {
        Self::reset_vector_0004_ptr(this, std::ptr::null_mut::<vector_0004>());
    }

    #[inline]
    pub unsafe fn reset_vector_0004_ptr(this: *mut Self, __p: *mut vector_0004) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_0004> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_0004_ptr(tmp);
        }
    }
}

impl unique_ptr_37ce {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_37ce_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_PropertyDescriptor_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4f07c(this: *mut Self) {
        Self::reset_vector_unique_ptr_PropertyDescriptor_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_PropertyDescriptor>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_PropertyDescriptor_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_PropertyDescriptor,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_PropertyDescriptor> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_PropertyDescriptor_ptr(tmp);
        }
    }
}

impl unique_ptr_1129 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_1129_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_PropertyPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f7f9a(this: *mut Self) {
        Self::reset_vector_unique_ptr_PropertyPreview_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_PropertyPreview>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_PropertyPreview_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_PropertyPreview,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_PropertyPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_PropertyPreview_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_RemoteObject_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_vector_unique_ptr_RemoteObject_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e413e(this: *mut Self) {
        Self::reset_vector_unique_ptr_RemoteObject_ptr(this, std::ptr::null_mut::<vector_unique_ptr_RemoteObject>());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_86434(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_vector_unique_ptr_RemoteObject_ptr(this, std::ptr::null_mut::<vector_unique_ptr_RemoteObject>());
        this
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_RemoteObject_ptr(this: *mut Self, __p: *mut vector_unique_ptr_RemoteObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_RemoteObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_unique_ptr_RemoteObject_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_unique_ptr_Domain {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_unique_ptr_Domain_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_unique_ptr_Domain_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f44c9(this: *mut Self) {
        Self::reset_vector_unique_ptr_Domain_ptr(this, std::ptr::null_mut::<__Cr_vector_unique_ptr_Domain_d7375>());
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_Domain_ptr(this: *mut Self, __p: *mut __Cr_vector_unique_ptr_Domain_d7375) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__Cr_vector_unique_ptr_Domain_d7375> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_Domain_ptr(tmp);
        }
    }
}

impl unique_ptr_vector_String16 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_vector_String16_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_vector_String16_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2cedd(this: *mut Self) {
        Self::reset_vector_String16_ptr(this, std::ptr::null_mut::<vector_String16>());
    }

    #[inline]
    pub unsafe fn reset_vector_String16_ptr(this: *mut Self, __p: *mut vector_String16) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_String16> { _empty: 0, _of: std::marker::PhantomData }
                .call_vector_String16_ptr(tmp);
        }
    }
}

impl unique_ptr_Duration {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Duration_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Duration_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d227d(this: *mut Self) { Self::reset_Duration_ptr(this, std::ptr::null_mut::<Duration>()); }

    #[inline]
    pub unsafe fn reset_Duration_ptr(this: *mut Self, __p: *mut Duration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Duration> { _empty: 0, _of: std::marker::PhantomData }.call_Duration_ptr(tmp);
        }
    }
}

impl unique_ptr_Instant {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Instant_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Instant_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_afd37(this: *mut Self) { Self::reset_Instant_ptr(this, std::ptr::null_mut::<Instant>()); }

    #[inline]
    pub unsafe fn reset_Instant_ptr(this: *mut Self, __p: *mut Instant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Instant> { _empty: 0, _of: std::marker::PhantomData }.call_Instant_ptr(tmp);
        }
    }
}

impl unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ParsedDate_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ParsedDate_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab7f1(this: *mut Self) {
        Self::reset_ParsedDate_ptr(this, std::ptr::null_mut::<ParsedDate>());
    }

    #[inline]
    pub unsafe fn reset_ParsedDate_ptr(this: *mut Self, __p: *mut ParsedDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParsedDate> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParsedDate_ptr(tmp);
        }
    }
}

impl unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ParsedDateTime_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ParsedDateTime_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_844be(this: *mut Self) {
        Self::reset_ParsedDateTime_ptr(this, std::ptr::null_mut::<ParsedDateTime>());
    }

    #[inline]
    pub unsafe fn reset_ParsedDateTime_ptr(this: *mut Self, __p: *mut ParsedDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParsedDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParsedDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ParsedZonedDateTime_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ParsedZonedDateTime_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_70203(this: *mut Self) {
        Self::reset_ParsedZonedDateTime_ptr(this, std::ptr::null_mut::<ParsedZonedDateTime>());
    }

    #[inline]
    pub unsafe fn reset_ParsedZonedDateTime_ptr(this: *mut Self, __p: *mut ParsedZonedDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParsedZonedDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParsedZonedDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PlainDate_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PlainDate_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ce774(this: *mut Self) {
        Self::reset_PlainDate_ptr(this, std::ptr::null_mut::<PlainDate>());
    }

    #[inline]
    pub unsafe fn reset_PlainDate_ptr(this: *mut Self, __p: *mut PlainDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlainDate> { _empty: 0, _of: std::marker::PhantomData }.call_PlainDate_ptr(tmp);
        }
    }
}

impl unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PlainDateTime_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PlainDateTime_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_90109(this: *mut Self) {
        Self::reset_PlainDateTime_ptr(this, std::ptr::null_mut::<PlainDateTime>());
    }

    #[inline]
    pub unsafe fn reset_PlainDateTime_ptr(this: *mut Self, __p: *mut PlainDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlainDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlainDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PlainMonthDay_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PlainMonthDay_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fb504(this: *mut Self) {
        Self::reset_PlainMonthDay_ptr(this, std::ptr::null_mut::<PlainMonthDay>());
    }

    #[inline]
    pub unsafe fn reset_PlainMonthDay_ptr(this: *mut Self, __p: *mut PlainMonthDay) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlainMonthDay> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlainMonthDay_ptr(tmp);
        }
    }
}

impl unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PlainTime_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PlainTime_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_298e4(this: *mut Self) {
        Self::reset_PlainTime_ptr(this, std::ptr::null_mut::<PlainTime>());
    }

    #[inline]
    pub unsafe fn reset_PlainTime_ptr(this: *mut Self, __p: *mut PlainTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlainTime> { _empty: 0, _of: std::marker::PhantomData }.call_PlainTime_ptr(tmp);
        }
    }
}

impl unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PlainYearMonth_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PlainYearMonth_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_00c2f(this: *mut Self) {
        Self::reset_PlainYearMonth_ptr(this, std::ptr::null_mut::<PlainYearMonth>());
    }

    #[inline]
    pub unsafe fn reset_PlainYearMonth_ptr(this: *mut Self, __p: *mut PlainYearMonth) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlainYearMonth> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlainYearMonth_ptr(tmp);
        }
    }
}

impl unique_ptr_Provider {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Provider_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Provider_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48de0(this: *mut Self) { Self::reset_Provider_ptr(this, std::ptr::null_mut::<Provider>()); }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_bb5a8(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_Provider_ptr(this, std::ptr::null_mut::<Provider>());
        this
    }

    #[inline]
    pub unsafe fn reset_Provider_ptr(this: *mut Self, __p: *mut Provider) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Provider> { _empty: 0, _of: std::marker::PhantomData }.call_Provider_ptr(tmp);
        }
    }
}

impl unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ZonedDateTime_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ZonedDateTime_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b449e(this: *mut Self) {
        Self::reset_ZonedDateTime_ptr(this, std::ptr::null_mut::<ZonedDateTime>());
    }

    #[inline]
    pub unsafe fn reset_ZonedDateTime_ptr(this: *mut Self, __p: *mut ZonedDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ZonedDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_ZonedDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_ConvertableToTraceFormat {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ConvertableToTraceFormat_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ConvertableToTraceFormat_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6ee9c(this: *mut Self) {
        Self::reset_ConvertableToTraceFormat_ptr(this, std::ptr::null_mut::<ConvertableToTraceFormat>());
    }

    #[inline]
    pub unsafe fn reset_ConvertableToTraceFormat_ptr(this: *mut Self, __p: *mut ConvertableToTraceFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConvertableToTraceFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConvertableToTraceFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_Global_Script {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Global_Script_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Global_Script_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7ad3d(this: *mut Self) {
        Self::reset_Global_Script_ptr(this, std::ptr::null_mut::<Global<Script>>());
    }

    #[inline]
    pub unsafe fn reset_Global_Script_ptr(this: *mut Self, __p: *mut Global<Script>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Global<Script>> { _empty: 0, _of: std::marker::PhantomData }
                .call_Global_Script_ptr(tmp);
        }
    }
}

impl unique_ptr_JobHandle {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_JobHandle_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_JobHandle_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1a1d1(this: *mut Self) {
        Self::reset_JobHandle_ptr(this, std::ptr::null_mut::<JobHandle>());
    }

    #[inline]
    pub unsafe fn reset_JobHandle_ptr(this: *mut Self, __p: *mut JobHandle) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JobHandle> { _empty: 0, _of: std::marker::PhantomData }.call_JobHandle_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Platform_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Platform_ptr_060ba(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d5f60(this: *mut Self) {
        Self::__Cr_reset_Platform_ptr_060ba(this, std::ptr::null_mut::<Platform>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Platform_ptr_060ba(this: *mut Self, __p: *mut Platform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Platform> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Platform_ptr_const_acc9e(tmp);
        }
    }
}

impl unique_ptr_ScopedBoostablePriority {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ScopedBoostablePriority_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ScopedBoostablePriority_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_87555(this: *mut Self) {
        Self::reset_ScopedBoostablePriority_ptr(this, std::ptr::null_mut::<ScopedBoostablePriority>());
    }

    #[inline]
    pub unsafe fn reset_ScopedBoostablePriority_ptr(this: *mut Self, __p: *mut ScopedBoostablePriority) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScopedBoostablePriority> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScopedBoostablePriority_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_TracingController_f7ec3 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_TracingController_ref_49e81(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_TracingController_ptr_ac03b(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d35c7(this: *mut Self) {
        Self::__Cr_reset_TracingController_ptr_ac03b(this, std::ptr::null_mut::<TracingController>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_TracingController_ptr_ac03b(this: *mut Self, __p: *mut TracingController) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TracingController> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_TracingController_ptr_const_9b54a(tmp);
        }
    }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_VirtualAddressSpace_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_VirtualAddressSpace_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn op_assign_965f(this: *mut Self, __u: *mut unique_ptr_EmulatedVirtualAddressSubspace) -> *mut Self {
        Self::reset_VirtualAddressSpace_ptr(
            this,
            unique_ptr_EmulatedVirtualAddressSubspace::release(__u) as *mut VirtualAddressSpace,
        );
        this
    }
}

impl unique_ptr_BoundedPageAllocator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BoundedPageAllocator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BoundedPageAllocator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_258c0(this: *mut Self) {
        Self::reset_BoundedPageAllocator_ptr(this, std::ptr::null_mut::<BoundedPageAllocator>());
    }

    #[inline]
    pub unsafe fn reset_BoundedPageAllocator_ptr(this: *mut Self, __p: *mut BoundedPageAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BoundedPageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_BoundedPageAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_RegionAllocator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_RegionAllocator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_RegionAllocator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_752c7(this: *mut Self) {
        Self::reset_RegionAllocator_ptr(this, std::ptr::null_mut::<RegionAllocator>());
    }

    #[inline]
    pub unsafe fn reset_RegionAllocator_ptr(this: *mut Self, __p: *mut RegionAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RegionAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_RegionAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_ScopeIterator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ScopeIterator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ScopeIterator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_725cd(this: *mut Self) {
        Self::reset_ScopeIterator_ptr(this, std::ptr::null_mut::<ScopeIterator>());
    }

    #[inline]
    pub unsafe fn reset_ScopeIterator_ptr(this: *mut Self, __p: *mut ScopeIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScopeIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScopeIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_SweepingState {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SweepingState_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SweepingState_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_faf11(this: *mut Self) {
        Self::reset_SweepingState_ptr(this, std::ptr::null_mut::<ArrayBufferSweeper_SweepingState>());
    }

    #[inline]
    pub unsafe fn reset_SweepingState_ptr(this: *mut Self, __p: *mut ArrayBufferSweeper_SweepingState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ArrayBufferSweeper_SweepingState> { _empty: 0, _of: std::marker::PhantomData }
                .call_SweepingState_ptr(tmp);
        }
    }
}

impl unique_ptr_AssemblerBuffer {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_AssemblerBuffer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_AssemblerBuffer_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7168a(this: *mut Self) {
        Self::reset_AssemblerBuffer_ptr(this, std::ptr::null_mut::<AssemblerBuffer>());
    }

    #[inline]
    pub unsafe fn reset_AssemblerBuffer_ptr(this: *mut Self, __p: *mut AssemblerBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AssemblerBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssemblerBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_BackgroundCompileTask {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BackgroundCompileTask_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BackgroundCompileTask_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e5319(this: *mut Self) {
        Self::reset_BackgroundCompileTask_ptr(this, std::ptr::null_mut::<BackgroundCompileTask>());
    }

    #[inline]
    pub unsafe fn reset_BackgroundCompileTask_ptr(this: *mut Self, __p: *mut BackgroundCompileTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackgroundCompileTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_BackgroundCompileTask_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_BackingStore_43bf7 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BackingStore_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_BackingStore_ptr_57b89(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e07b9(this: *mut Self) {
        Self::__Cr_reset_BackingStore_ptr_57b89(this, std::ptr::null_mut::<BackingStore>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_BackingStore_ptr_57b89(this: *mut Self, __p: *mut BackingStore) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackingStore> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_BackingStore_ptr_const_6146b(tmp);
        }
    }
}

impl unique_ptr_CodeAddressMap {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CodeAddressMap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CodeAddressMap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_afa60(this: *mut Self) {
        Self::reset_CodeAddressMap_ptr(this, std::ptr::null_mut::<CodeAddressMap>());
    }

    #[inline]
    pub unsafe fn reset_CodeAddressMap_ptr(this: *mut Self, __p: *mut CodeAddressMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeAddressMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeAddressMap_ptr(tmp);
        }
    }
}

impl unique_ptr_7166 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_7166_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ConservativeTracedHandlesMarkingVisitor_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f9610(this: *mut Self) {
        Self::reset_ConservativeTracedHandlesMarkingVisitor_ptr(
            this,
            std::ptr::null_mut::<ConservativeTracedHandlesMarkingVisitor>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ConservativeTracedHandlesMarkingVisitor_ptr(
        this: *mut Self,
        __p: *mut ConservativeTracedHandlesMarkingVisitor,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConservativeTracedHandlesMarkingVisitor> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ConservativeTracedHandlesMarkingVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_Coverage {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Coverage_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Coverage_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bf192(this: *mut Self) { Self::reset_Coverage_ptr(this, std::ptr::null_mut::<Coverage>()); }

    #[inline]
    pub unsafe fn reset_Coverage_ptr(this: *mut Self, __p: *mut Coverage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Coverage> { _empty: 0, _of: std::marker::PhantomData }.call_Coverage_ptr(tmp);
        }
    }
}

impl unique_ptr_CpuProfile {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CpuProfile_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CpuProfile_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d4b3b(this: *mut Self) {
        Self::reset_CpuProfile_ptr(this, std::ptr::null_mut::<CpuProfile>());
    }

    #[inline]
    pub unsafe fn reset_CpuProfile_ptr(this: *mut Self, __p: *mut CpuProfile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CpuProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_CpuProfile_ptr(tmp);
        }
    }
}

impl unique_ptr_EmbedderStackStateScope {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_EmbedderStackStateScope_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_EmbedderStackStateScope_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2361f(this: *mut Self) {
        Self::reset_EmbedderStackStateScope_ptr(this, std::ptr::null_mut::<EmbedderStackStateScope>());
    }

    #[inline]
    pub unsafe fn reset_EmbedderStackStateScope_ptr(this: *mut Self, __p: *mut EmbedderStackStateScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderStackStateScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_EmbedderStackStateScope_ptr(tmp);
        }
    }
}

impl unique_ptr_GlobalSafepoint {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_GlobalSafepoint_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_GlobalSafepoint_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1f442(this: *mut Self) {
        Self::reset_GlobalSafepoint_ptr(this, std::ptr::null_mut::<GlobalSafepoint>());
    }

    #[inline]
    pub unsafe fn reset_GlobalSafepoint_ptr(this: *mut Self, __p: *mut GlobalSafepoint) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GlobalSafepoint> { _empty: 0, _of: std::marker::PhantomData }
                .call_GlobalSafepoint_ptr(tmp);
        }
    }
}

impl unique_ptr_AllocationTrackerForDebugging {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_AllocationTrackerForDebugging_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_AllocationTrackerForDebugging_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cf295(this: *mut Self) {
        Self::reset_AllocationTrackerForDebugging_ptr(this, std::ptr::null_mut::<Heap_AllocationTrackerForDebugging>());
    }

    #[inline]
    pub unsafe fn reset_AllocationTrackerForDebugging_ptr(
        this: *mut Self,
        __p: *mut Heap_AllocationTrackerForDebugging,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Heap_AllocationTrackerForDebugging> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_AllocationTrackerForDebugging_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapProfiler {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_HeapProfiler_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_HeapProfiler_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b7c8d(this: *mut Self) {
        Self::reset_HeapProfiler_ptr(this, std::ptr::null_mut::<HeapProfiler>());
    }

    #[inline]
    pub unsafe fn reset_HeapProfiler_ptr(this: *mut Self, __p: *mut HeapProfiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapProfiler> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapProfiler_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapProfilerNativeMoveListener {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_HeapProfilerNativeMoveListener_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_HeapProfilerNativeMoveListener_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3bfe7(this: *mut Self) {
        Self::reset_HeapProfilerNativeMoveListener_ptr(this, std::ptr::null_mut::<HeapProfilerNativeMoveListener>());
    }

    #[inline]
    pub unsafe fn reset_HeapProfilerNativeMoveListener_ptr(this: *mut Self, __p: *mut HeapProfilerNativeMoveListener) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapProfilerNativeMoveListener> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapProfilerNativeMoveListener_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapSnapshot {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_HeapSnapshot_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_HeapSnapshot_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a6faa(this: *mut Self) {
        Self::reset_HeapSnapshot_ptr(this, std::ptr::null_mut::<HeapSnapshot>());
    }

    #[inline]
    pub unsafe fn reset_HeapSnapshot_ptr(this: *mut Self, __p: *mut HeapSnapshot) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapSnapshot> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapSnapshot_ptr(tmp);
        }
    }
}

impl unique_ptr_CanonicalHandlesMap {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CanonicalHandlesMap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CanonicalHandlesMap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6edbe(this: *mut Self) {
        Self::reset_CanonicalHandlesMap_ptr(this, std::ptr::null_mut::<internal_IdentityMap_77165<*mut usize>>());
    }

    #[inline]
    pub unsafe fn reset_CanonicalHandlesMap_ptr(this: *mut Self, __p: *mut internal_IdentityMap_77165<*mut usize>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<internal_IdentityMap_77165<*mut usize>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CanonicalHandlesMap_ptr(tmp);
        }
    }
}

impl unique_ptr_JitLogger {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_JitLogger_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_JitLogger_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d77a7(this: *mut Self) {
        Self::reset_JitLogger_ptr(this, std::ptr::null_mut::<JitLogger>());
    }

    #[inline]
    pub unsafe fn reset_JitLogger_ptr(this: *mut Self, __p: *mut JitLogger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JitLogger> { _empty: 0, _of: std::marker::PhantomData }.call_JitLogger_ptr(tmp);
        }
    }
}

impl unique_ptr_LazyCompileDispatcher {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_LazyCompileDispatcher_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_LazyCompileDispatcher_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c4178(this: *mut Self) {
        Self::reset_LazyCompileDispatcher_ptr(this, std::ptr::null_mut::<LazyCompileDispatcher>());
    }

    #[inline]
    pub unsafe fn reset_LazyCompileDispatcher_ptr(this: *mut Self, __p: *mut LazyCompileDispatcher) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LazyCompileDispatcher> { _empty: 0, _of: std::marker::PhantomData }
                .call_LazyCompileDispatcher_ptr(tmp);
        }
    }
}

impl unique_ptr_LogFile {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_LogFile_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_LogFile_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2df4e(this: *mut Self) { Self::reset_LogFile_ptr(this, std::ptr::null_mut::<LogFile>()); }

    #[inline]
    pub unsafe fn reset_LogFile_ptr(this: *mut Self, __p: *mut LogFile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LogFile> { _empty: 0, _of: std::marker::PhantomData }.call_LogFile_ptr(tmp);
        }
    }
}

impl unique_ptr_LowLevelLogger {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_LowLevelLogger_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_LowLevelLogger_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bd7ca(this: *mut Self) {
        Self::reset_LowLevelLogger_ptr(this, std::ptr::null_mut::<LowLevelLogger>());
    }

    #[inline]
    pub unsafe fn reset_LowLevelLogger_ptr(this: *mut Self, __p: *mut LowLevelLogger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LowLevelLogger> { _empty: 0, _of: std::marker::PhantomData }
                .call_LowLevelLogger_ptr(tmp);
        }
    }
}

impl unique_ptr_MainMarkingVisitor {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MainMarkingVisitor_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MainMarkingVisitor_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6268d(this: *mut Self) {
        Self::reset_MainMarkingVisitor_ptr(this, std::ptr::null_mut::<MainMarkingVisitor>());
    }

    #[inline]
    pub unsafe fn reset_MainMarkingVisitor_ptr(this: *mut Self, __p: *mut MainMarkingVisitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MainMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_MainMarkingVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_MarkingBarrier {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MarkingBarrier_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MarkingBarrier_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_61800(this: *mut Self) {
        Self::reset_MarkingBarrier_ptr(this, std::ptr::null_mut::<MarkingBarrier>());
    }

    #[inline]
    pub unsafe fn reset_MarkingBarrier_ptr(this: *mut Self, __p: *mut MarkingBarrier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkingBarrier> { _empty: 0, _of: std::marker::PhantomData }
                .call_MarkingBarrier_ptr(tmp);
        }
    }
}

impl unique_ptr_MarkingWorklists {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MarkingWorklists_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MarkingWorklists_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_168cd(this: *mut Self) {
        Self::reset_MarkingWorklists_ptr(this, std::ptr::null_mut::<MarkingWorklists>());
    }

    #[inline]
    pub unsafe fn reset_MarkingWorklists_ptr(this: *mut Self, __p: *mut MarkingWorklists) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkingWorklists> { _empty: 0, _of: std::marker::PhantomData }
                .call_MarkingWorklists_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Local_3566e {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Local_ref_b63d2(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Local_ptr_9d447(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_12a3c(this: *mut Self) {
        Self::__Cr_reset_Local_ptr_9d447(this, std::ptr::null_mut::<MarkingWorklists_Local>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Local_ptr_9d447(this: *mut Self, __p: *mut MarkingWorklists_Local) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkingWorklists_Local> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Local_ptr_const_63671(tmp);
        }
    }
}

impl unique_ptr_MemoryPool {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MemoryPool_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MemoryPool_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c734a(this: *mut Self) {
        Self::reset_MemoryPool_ptr(this, std::ptr::null_mut::<MemoryPool>());
    }

    #[inline]
    pub unsafe fn reset_MemoryPool_ptr(this: *mut Self, __p: *mut MemoryPool) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryPool> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryPool_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryReducerBase {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MemoryReducerBase_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MemoryReducerBase_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9e1ee(this: *mut Self) {
        Self::reset_MemoryReducerBase_ptr(this, std::ptr::null_mut::<MemoryReducerBase>());
    }

    #[inline]
    pub unsafe fn reset_MemoryReducerBase_ptr(this: *mut Self, __p: *mut MemoryReducerBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryReducerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryReducerBase_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectIterator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ObjectIterator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ObjectIterator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ef13e(this: *mut Self) {
        Self::reset_ObjectIterator_ptr(this, std::ptr::null_mut::<ObjectIterator>());
    }

    #[inline]
    pub unsafe fn reset_ObjectIterator_ptr(this: *mut Self, __p: *mut ObjectIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_OptimizingCompileTaskExecutor {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_OptimizingCompileTaskExecutor_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_OptimizingCompileTaskExecutor_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e67d9(this: *mut Self) {
        Self::reset_OptimizingCompileTaskExecutor_ptr(this, std::ptr::null_mut::<OptimizingCompileTaskExecutor>());
    }

    #[inline]
    pub unsafe fn reset_OptimizingCompileTaskExecutor_ptr(this: *mut Self, __p: *mut OptimizingCompileTaskExecutor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OptimizingCompileTaskExecutor> { _empty: 0, _of: std::marker::PhantomData }
                .call_OptimizingCompileTaskExecutor_ptr(tmp);
        }
    }
}

impl unique_ptr_PerfBasicLogger {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PerfBasicLogger_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PerfBasicLogger_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a91d3(this: *mut Self) {
        Self::reset_PerfBasicLogger_ptr(this, std::ptr::null_mut::<PerfBasicLogger>());
    }

    #[inline]
    pub unsafe fn reset_PerfBasicLogger_ptr(this: *mut Self, __p: *mut PerfBasicLogger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PerfBasicLogger> { _empty: 0, _of: std::marker::PhantomData }
                .call_PerfBasicLogger_ptr(tmp);
        }
    }
}

impl unique_ptr_PerfJitLogger {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PerfJitLogger_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PerfJitLogger_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_69fd2(this: *mut Self) {
        Self::reset_PerfJitLogger_ptr(this, std::ptr::null_mut::<PerfJitLogger>());
    }

    #[inline]
    pub unsafe fn reset_PerfJitLogger_ptr(this: *mut Self, __p: *mut PerfJitLogger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PerfJitLogger> { _empty: 0, _of: std::marker::PhantomData }
                .call_PerfJitLogger_ptr(tmp);
        }
    }
}

impl unique_ptr_PersistentHandles {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PersistentHandles_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PersistentHandles_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6d1e6(this: *mut Self) {
        Self::reset_PersistentHandles_ptr(this, std::ptr::null_mut::<PersistentHandles>());
    }

    #[inline]
    pub unsafe fn reset_PersistentHandles_ptr(this: *mut Self, __p: *mut PersistentHandles) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PersistentHandles> { _empty: 0, _of: std::marker::PhantomData }
                .call_PersistentHandles_ptr(tmp);
        }
    }
}

impl unique_ptr_Profiler {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Profiler_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Profiler_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f968a(this: *mut Self) { Self::reset_Profiler_ptr(this, std::ptr::null_mut::<Profiler>()); }

    #[inline]
    pub unsafe fn reset_Profiler_ptr(this: *mut Self, __p: *mut Profiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Profiler> { _empty: 0, _of: std::marker::PhantomData }.call_Profiler_ptr(tmp);
        }
    }
}

impl unique_ptr_ReadOnlyArtifacts {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ReadOnlyArtifacts_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ReadOnlyArtifacts_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06044(this: *mut Self) {
        Self::reset_ReadOnlyArtifacts_ptr(this, std::ptr::null_mut::<ReadOnlyArtifacts>());
    }

    #[inline]
    pub unsafe fn reset_ReadOnlyArtifacts_ptr(this: *mut Self, __p: *mut ReadOnlyArtifacts) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ReadOnlyArtifacts> { _empty: 0, _of: std::marker::PhantomData }
                .call_ReadOnlyArtifacts_ptr(tmp);
        }
    }
}

impl unique_ptr_ReadOnlyHeap {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ReadOnlyHeap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ReadOnlyHeap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a41a0(this: *mut Self) {
        Self::reset_ReadOnlyHeap_ptr(this, std::ptr::null_mut::<ReadOnlyHeap>());
    }

    #[inline]
    pub unsafe fn reset_ReadOnlyHeap_ptr(this: *mut Self, __p: *mut ReadOnlyHeap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ReadOnlyHeap> { _empty: 0, _of: std::marker::PhantomData }
                .call_ReadOnlyHeap_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedObjectConveyorHandles {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SharedObjectConveyorHandles_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SharedObjectConveyorHandles_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_107bf(this: *mut Self) {
        Self::reset_SharedObjectConveyorHandles_ptr(this, std::ptr::null_mut::<SharedObjectConveyorHandles>());
    }

    #[inline]
    pub unsafe fn reset_SharedObjectConveyorHandles_ptr(this: *mut Self, __p: *mut SharedObjectConveyorHandles) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedObjectConveyorHandles> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedObjectConveyorHandles_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedReadOnlySpace {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SharedReadOnlySpace_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SharedReadOnlySpace_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_042d7(this: *mut Self) {
        Self::reset_SharedReadOnlySpace_ptr(this, std::ptr::null_mut::<SharedReadOnlySpace>());
    }

    #[inline]
    pub unsafe fn reset_SharedReadOnlySpace_ptr(this: *mut Self, __p: *mut SharedReadOnlySpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedReadOnlySpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedReadOnlySpace_ptr(tmp);
        }
    }
}

impl unique_ptr_StringForwardingTable {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StringForwardingTable_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StringForwardingTable_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e7279(this: *mut Self) {
        Self::reset_StringForwardingTable_ptr(this, std::ptr::null_mut::<StringForwardingTable>());
    }

    #[inline]
    pub unsafe fn reset_StringForwardingTable_ptr(this: *mut Self, __p: *mut StringForwardingTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringForwardingTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringForwardingTable_ptr(tmp);
        }
    }
}

impl unique_ptr_StringTable {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StringTable_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StringTable_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_30390(this: *mut Self) {
        Self::reset_StringTable_ptr(this, std::ptr::null_mut::<StringTable>());
    }

    #[inline]
    pub unsafe fn reset_StringTable_ptr(this: *mut Self, __p: *mut StringTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringTable_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Data_995ad {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Data_ref_233a7(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Data_ptr_e62c9(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b8379(this: *mut Self) {
        Self::__Cr_reset_Data_ptr_e62c9(this, std::ptr::null_mut::<StringTable_Data>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Data_ptr_e62c9(this: *mut Self, __p: *mut StringTable_Data) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringTable_Data> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Data_ptr_const_78a69(tmp);
        }
    }
}

impl unique_ptr_Ticker {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Ticker_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Ticker_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25b5c(this: *mut Self) { Self::reset_Ticker_ptr(this, std::ptr::null_mut::<Ticker>()); }

    #[inline]
    pub unsafe fn reset_Ticker_ptr(this: *mut Self, __p: *mut Ticker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Ticker> { _empty: 0, _of: std::marker::PhantomData }.call_Ticker_ptr(tmp);
        }
    }
}

impl unique_ptr_UnoptimizedCompilationJob {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_UnoptimizedCompilationJob_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_UnoptimizedCompilationJob_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2ef4e(this: *mut Self) {
        Self::reset_UnoptimizedCompilationJob_ptr(this, std::ptr::null_mut::<UnoptimizedCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_UnoptimizedCompilationJob_ptr(this: *mut Self, __p: *mut UnoptimizedCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnoptimizedCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnoptimizedCompilationJob_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Local_e0e41 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Local_ref_70cdc(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Local_ptr_bfa65(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_61deb(this: *mut Self) {
        Self::__Cr_reset_Local_ptr_bfa65(this, std::ptr::null_mut::<WeakObjects_Local>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Local_ptr_bfa65(this: *mut Self, __p: *mut WeakObjects_Local) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WeakObjects_Local> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Local_ptr_const_5ae1e(tmp);
        }
    }
}

impl unique_ptr_YoungGenerationMarkingVisitor_0 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_YoungGenerationMarkingVisitor_0_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_YoungGenerationMarkingVisitor_0_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_815bc(this: *mut Self) {
        Self::reset_YoungGenerationMarkingVisitor_0_ptr(this, std::ptr::null_mut::<YoungGenerationMarkingVisitor<0>>());
    }

    #[inline]
    pub unsafe fn reset_YoungGenerationMarkingVisitor_0_ptr(
        this: *mut Self,
        __p: *mut YoungGenerationMarkingVisitor<0>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<YoungGenerationMarkingVisitor<0>> { _empty: 0, _of: std::marker::PhantomData }
                .call_YoungGenerationMarkingVisitor_0_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_7f51_77f51 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_7f51_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_YoungGenerationRememberedSetsMarkingWorklist_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5f148(this: *mut Self) {
        Self::reset_YoungGenerationRememberedSetsMarkingWorklist_ptr(
            this,
            std::ptr::null_mut::<YoungGenerationRememberedSetsMarkingWorklist>(),
        );
    }

    #[inline]
    pub unsafe fn reset_YoungGenerationRememberedSetsMarkingWorklist_ptr(
        this: *mut Self,
        __p: *mut YoungGenerationRememberedSetsMarkingWorklist,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<YoungGenerationRememberedSetsMarkingWorklist> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_YoungGenerationRememberedSetsMarkingWorklist_ptr(tmp);
        }
    }
}

impl unique_ptr_YoungPendingAllocations {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_YoungPendingAllocations_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_YoungPendingAllocations_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5be88(this: *mut Self) {
        Self::reset_YoungPendingAllocations_ptr(this, std::ptr::null_mut::<YoungPendingAllocations>());
    }

    #[inline]
    pub unsafe fn reset_YoungPendingAllocations_ptr(this: *mut Self, __p: *mut YoungPendingAllocations) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<YoungPendingAllocations> { _empty: 0, _of: std::marker::PhantomData }
                .call_YoungPendingAllocations_ptr(tmp);
        }
    }
}

impl unique_ptr_BaselineBatchCompilerJob {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BaselineBatchCompilerJob_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BaselineBatchCompilerJob_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_81ec7(this: *mut Self) {
        Self::reset_BaselineBatchCompilerJob_ptr(this, std::ptr::null_mut::<BaselineBatchCompilerJob>());
    }

    #[inline]
    pub unsafe fn reset_BaselineBatchCompilerJob_ptr(this: *mut Self, __p: *mut BaselineBatchCompilerJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BaselineBatchCompilerJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_BaselineBatchCompilerJob_ptr(tmp);
        }
    }
}

impl unique_ptr_BytecodeOffsetIterator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BytecodeOffsetIterator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BytecodeOffsetIterator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1fcad(this: *mut Self) {
        Self::reset_BytecodeOffsetIterator_ptr(this, std::ptr::null_mut::<BytecodeOffsetIterator>());
    }

    #[inline]
    pub unsafe fn reset_BytecodeOffsetIterator_ptr(this: *mut Self, __p: *mut BytecodeOffsetIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BytecodeOffsetIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_BytecodeOffsetIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_ConcurrentBaselineCompiler {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ConcurrentBaselineCompiler_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ConcurrentBaselineCompiler_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_93251(this: *mut Self) {
        Self::reset_ConcurrentBaselineCompiler_ptr(this, std::ptr::null_mut::<ConcurrentBaselineCompiler>());
    }

    #[inline]
    pub unsafe fn reset_ConcurrentBaselineCompiler_ptr(this: *mut Self, __p: *mut ConcurrentBaselineCompiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentBaselineCompiler> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConcurrentBaselineCompiler_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_8f9f_18f9f {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_8f9f_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CodeAssemblerExceptionHandlerLabel_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7616d(this: *mut Self) {
        Self::reset_CodeAssemblerExceptionHandlerLabel_ptr(
            this,
            std::ptr::null_mut::<CodeAssemblerExceptionHandlerLabel>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CodeAssemblerExceptionHandlerLabel_ptr(
        this: *mut Self,
        __p: *mut CodeAssemblerExceptionHandlerLabel,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeAssemblerExceptionHandlerLabel> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CodeAssemblerExceptionHandlerLabel_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeGenerator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CodeGenerator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CodeGenerator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ac81a(this: *mut Self) {
        Self::reset_CodeGenerator_ptr(this, std::ptr::null_mut::<CodeGenerator>());
    }

    #[inline]
    pub unsafe fn reset_CodeGenerator_ptr(this: *mut Self, __p: *mut CodeGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeGenerator> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeGenerator_ptr(tmp);
        }
    }
}

impl unique_ptr_TurbofanPipelineStatistics {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_TurbofanPipelineStatistics_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TurbofanPipelineStatistics_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cffd1(this: *mut Self) {
        Self::reset_TurbofanPipelineStatistics_ptr(this, std::ptr::null_mut::<TurbofanPipelineStatistics>());
    }

    #[inline]
    pub unsafe fn reset_TurbofanPipelineStatistics_ptr(this: *mut Self, __p: *mut TurbofanPipelineStatistics) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TurbofanPipelineStatistics> { _empty: 0, _of: std::marker::PhantomData }
                .call_TurbofanPipelineStatistics_ptr(tmp);
        }
    }
}

impl unique_ptr_PrototypeAssignments {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PrototypeAssignments_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PrototypeAssignments_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_35127(this: *mut Self) {
        Self::reset_PrototypeAssignments_ptr(this, std::ptr::null_mut::<PrototypeAssignments>());
    }

    #[inline]
    pub unsafe fn reset_PrototypeAssignments_ptr(this: *mut Self, __p: *mut PrototypeAssignments) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PrototypeAssignments> { _empty: 0, _of: std::marker::PhantomData }
                .call_PrototypeAssignments_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_KnownNodeAspects_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4000d(this: *mut Self) {
        Self::reset_KnownNodeAspects_ptr(this, std::ptr::null_mut::<KnownNodeAspects>());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_da811(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_KnownNodeAspects_ptr(this, std::ptr::null_mut::<KnownNodeAspects>());
        this
    }

    #[inline]
    pub unsafe fn reset_KnownNodeAspects_ptr(this: *mut Self, __p: *mut KnownNodeAspects) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            KnownNodeAspects_Deleter { _empty: 0 }.call(tmp);
        }
    }
}

impl unique_ptr_MaglevCodeGenerator {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MaglevCodeGenerator_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MaglevCodeGenerator_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b9191(this: *mut Self) {
        Self::reset_MaglevCodeGenerator_ptr(this, std::ptr::null_mut::<MaglevCodeGenerator>());
    }

    #[inline]
    pub unsafe fn reset_MaglevCodeGenerator_ptr(this: *mut Self, __p: *mut MaglevCodeGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevCodeGenerator> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevCodeGenerator_ptr(tmp);
        }
    }
}

impl unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MaglevCompilationJob_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MaglevCompilationJob_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5e206(this: *mut Self) {
        Self::reset_MaglevCompilationJob_ptr(this, std::ptr::null_mut::<MaglevCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_MaglevCompilationJob_ptr(this: *mut Self, __p: *mut MaglevCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_BytecodeSequenceNode {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BytecodeSequenceNode_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BytecodeSequenceNode_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_05611(this: *mut Self) {
        Self::reset_BytecodeSequenceNode_ptr(this, std::ptr::null_mut::<BytecodeSequenceNode>());
    }

    #[inline]
    pub unsafe fn reset_BytecodeSequenceNode_ptr(this: *mut Self, __p: *mut BytecodeSequenceNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BytecodeSequenceNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_BytecodeSequenceNode_ptr(tmp);
        }
    }
}

impl unique_ptr_RegExpMacroAssembler {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_RegExpMacroAssembler_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_RegExpMacroAssembler_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29b13(this: *mut Self) {
        Self::reset_RegExpMacroAssembler_ptr(this, std::ptr::null_mut::<RegExpMacroAssembler>());
    }

    #[inline]
    pub unsafe fn reset_RegExpMacroAssembler_ptr(this: *mut Self, __p: *mut RegExpMacroAssembler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RegExpMacroAssembler> { _empty: 0, _of: std::marker::PhantomData }
                .call_RegExpMacroAssembler_ptr(tmp);
        }
    }
}

impl unique_ptr_CompilationUnitBuilder {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CompilationUnitBuilder_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CompilationUnitBuilder_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a9feb(this: *mut Self) {
        Self::reset_CompilationUnitBuilder_ptr(this, std::ptr::null_mut::<CompilationUnitBuilder>());
    }

    #[inline]
    pub unsafe fn reset_CompilationUnitBuilder_ptr(this: *mut Self, __p: *mut CompilationUnitBuilder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompilationUnitBuilder> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompilationUnitBuilder_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugSideTableBuilder {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DebugSideTableBuilder_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DebugSideTableBuilder_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_45eeb(this: *mut Self) {
        Self::reset_DebugSideTableBuilder_ptr(this, std::ptr::null_mut::<DebugSideTableBuilder>());
    }

    #[inline]
    pub unsafe fn reset_DebugSideTableBuilder_ptr(this: *mut Self, __p: *mut DebugSideTableBuilder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugSideTableBuilder> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugSideTableBuilder_ptr(tmp);
        }
    }
}

impl unique_ptr_AssumptionsJournal {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_AssumptionsJournal_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_AssumptionsJournal_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ca6b9(this: *mut Self) {
        Self::reset_AssumptionsJournal_ptr(this, std::ptr::null_mut::<AssumptionsJournal>());
    }

    #[inline]
    pub unsafe fn reset_AssumptionsJournal_ptr(this: *mut Self, __p: *mut AssumptionsJournal) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AssumptionsJournal> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssumptionsJournal_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncCompileJob {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_AsyncCompileJob_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_AsyncCompileJob_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_da1c8(this: *mut Self) {
        Self::reset_AsyncCompileJob_ptr(this, std::ptr::null_mut::<AsyncCompileJob>());
    }

    #[inline]
    pub unsafe fn reset_AsyncCompileJob_ptr(this: *mut Self, __p: *mut AsyncCompileJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncCompileJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncCompileJob_ptr(tmp);
        }
    }
}

impl unique_ptr_CompilationEventCallback {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CompilationEventCallback_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CompilationEventCallback_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b613d(this: *mut Self) {
        Self::reset_CompilationEventCallback_ptr(this, std::ptr::null_mut::<CompilationEventCallback>());
    }

    #[inline]
    pub unsafe fn reset_CompilationEventCallback_ptr(this: *mut Self, __p: *mut CompilationEventCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompilationEventCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompilationEventCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CompilationState {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CompilationState_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CompilationState_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b452a(this: *mut Self) {
        Self::reset_CompilationState_ptr(this, std::ptr::null_mut::<CompilationState>());
    }

    #[inline]
    pub unsafe fn reset_CompilationState_ptr(this: *mut Self, __p: *mut CompilationState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompilationState> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompilationState_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugInfo {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DebugInfo_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DebugInfo_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bc3ef(this: *mut Self) {
        Self::reset_DebugInfo_ptr(this, std::ptr::null_mut::<DebugInfo>());
    }

    #[inline]
    pub unsafe fn reset_DebugInfo_ptr(this: *mut Self, __p: *mut DebugInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugInfo> { _empty: 0, _of: std::marker::PhantomData }.call_DebugInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugSideTable {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DebugSideTable_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DebugSideTable_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2b1ef(this: *mut Self) {
        Self::reset_DebugSideTable_ptr(this, std::ptr::null_mut::<DebugSideTable>());
    }

    #[inline]
    pub unsafe fn reset_DebugSideTable_ptr(this: *mut Self, __p: *mut DebugSideTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugSideTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugSideTable_ptr(tmp);
        }
    }
}

impl unique_ptr_LiftoffFrameDescriptionForDeopt {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_LiftoffFrameDescriptionForDeopt_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_LiftoffFrameDescriptionForDeopt_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_40dcb(this: *mut Self) {
        Self::reset_LiftoffFrameDescriptionForDeopt_ptr(this, std::ptr::null_mut::<LiftoffFrameDescriptionForDeopt>());
    }

    #[inline]
    pub unsafe fn reset_LiftoffFrameDescriptionForDeopt_ptr(
        this: *mut Self,
        __p: *mut LiftoffFrameDescriptionForDeopt,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LiftoffFrameDescriptionForDeopt> { _empty: 0, _of: std::marker::PhantomData }
                .call_LiftoffFrameDescriptionForDeopt_ptr(tmp);
        }
    }
}

impl unique_ptr_NamesProvider {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_NamesProvider_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_NamesProvider_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bf69e(this: *mut Self) {
        Self::reset_NamesProvider_ptr(this, std::ptr::null_mut::<NamesProvider>());
    }

    #[inline]
    pub unsafe fn reset_NamesProvider_ptr(this: *mut Self, __p: *mut NamesProvider) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NamesProvider> { _empty: 0, _of: std::marker::PhantomData }
                .call_NamesProvider_ptr(tmp);
        }
    }
}

impl unique_ptr_OffsetsProvider {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_OffsetsProvider_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_OffsetsProvider_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d0fb4(this: *mut Self) {
        Self::reset_OffsetsProvider_ptr(this, std::ptr::null_mut::<OffsetsProvider>());
    }

    #[inline]
    pub unsafe fn reset_OffsetsProvider_ptr(this: *mut Self, __p: *mut OffsetsProvider) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OffsetsProvider> { _empty: 0, _of: std::marker::PhantomData }
                .call_OffsetsProvider_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfileInformation {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ProfileInformation_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ProfileInformation_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6933(this: *mut Self) {
        Self::reset_ProfileInformation_ptr(this, std::ptr::null_mut::<ProfileInformation>());
    }

    #[inline]
    pub unsafe fn reset_ProfileInformation_ptr(this: *mut Self, __p: *mut ProfileInformation) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfileInformation> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfileInformation_ptr(tmp);
        }
    }
}

impl unique_ptr_StackMemory {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StackMemory_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StackMemory_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4fa9a(this: *mut Self) {
        Self::reset_StackMemory_ptr(this, std::ptr::null_mut::<StackMemory>());
    }

    #[inline]
    pub unsafe fn reset_StackMemory_ptr(this: *mut Self, __p: *mut StackMemory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StackMemory> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackMemory_ptr(tmp);
        }
    }
}

impl unique_ptr_StreamingProcessor {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StreamingProcessor_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StreamingProcessor_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0c6e6(this: *mut Self) {
        Self::reset_StreamingProcessor_ptr(this, std::ptr::null_mut::<StreamingProcessor>());
    }

    #[inline]
    pub unsafe fn reset_StreamingProcessor_ptr(this: *mut Self, __p: *mut StreamingProcessor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_StreamingProcessor_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WasmCode_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WasmCode_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3f796(this: *mut Self) { Self::reset_WasmCode_ptr(this, std::ptr::null_mut::<WasmCode>()); }

    #[inline]
    pub unsafe fn reset_WasmCode_ptr(this: *mut Self, __p: *mut WasmCode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmCode> { _empty: 0, _of: std::marker::PhantomData }.call_WasmCode_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmFunctionCoverageData {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WasmFunctionCoverageData_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WasmFunctionCoverageData_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_70f58(this: *mut Self) {
        Self::reset_WasmFunctionCoverageData_ptr(this, std::ptr::null_mut::<WasmFunctionCoverageData>());
    }

    #[inline]
    pub unsafe fn reset_WasmFunctionCoverageData_ptr(this: *mut Self, __p: *mut WasmFunctionCoverageData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmFunctionCoverageData> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmFunctionCoverageData_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmModuleSourceMap {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WasmModuleSourceMap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WasmModuleSourceMap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_41e28(this: *mut Self) {
        Self::reset_WasmModuleSourceMap_ptr(this, std::ptr::null_mut::<WasmModuleSourceMap>());
    }

    #[inline]
    pub unsafe fn reset_WasmModuleSourceMap_ptr(this: *mut Self, __p: *mut WasmModuleSourceMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmModuleSourceMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmModuleSourceMap_ptr(tmp);
        }
    }
}

impl unique_ptr_DomainDispatcher {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DomainDispatcher_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DomainDispatcher_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_57933(this: *mut Self) {
        Self::reset_DomainDispatcher_ptr(this, std::ptr::null_mut::<DomainDispatcher>());
    }

    #[inline]
    pub unsafe fn reset_DomainDispatcher_ptr(this: *mut Self, __p: *mut DomainDispatcher) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DomainDispatcher> { _empty: 0, _of: std::marker::PhantomData }
                .call_DomainDispatcher_ptr(tmp);
        }
    }
}

impl unique_ptr_Serializable {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Serializable_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Serializable_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_22eae(this: *mut Self) {
        Self::reset_Serializable_ptr(this, std::ptr::null_mut::<Serializable>());
    }

    #[inline]
    pub unsafe fn reset_Serializable_ptr(this: *mut Self, __p: *mut Serializable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Serializable> { _empty: 0, _of: std::marker::PhantomData }
                .call_Serializable_ptr(tmp);
        }
    }
}

impl unique_ptr_DisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DisassemblyCollectorImpl_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DisassemblyCollectorImpl_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cb948(this: *mut Self) {
        Self::reset_DisassemblyCollectorImpl_ptr(this, std::ptr::null_mut::<DisassemblyCollectorImpl>());
    }

    #[inline]
    pub unsafe fn reset_DisassemblyCollectorImpl_ptr(this: *mut Self, __p: *mut DisassemblyCollectorImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DisassemblyCollectorImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_DisassemblyCollectorImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_StringBuffer {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StringBuffer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StringBuffer_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_70278(this: *mut Self) {
        Self::reset_StringBuffer_ptr(this, std::ptr::null_mut::<StringBuffer>());
    }

    #[inline]
    pub unsafe fn reset_StringBuffer_ptr(this: *mut Self, __p: *mut StringBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_V8Inspector {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_V8Inspector_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_V8Inspector_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e12b1(this: *mut Self) {
        Self::reset_V8Inspector_ptr(this, std::ptr::null_mut::<V8Inspector>());
    }

    #[inline]
    pub unsafe fn reset_V8Inspector_ptr(this: *mut Self, __p: *mut V8Inspector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8Inspector> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8Inspector_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Inspectable_231ba {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Inspectable_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Inspectable_ptr_ef9f6(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_00b35(this: *mut Self) {
        Self::__Cr_reset_Inspectable_ptr_ef9f6(this, std::ptr::null_mut::<V8InspectorSession_Inspectable>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Inspectable_ptr_ef9f6(this: *mut Self, __p: *mut V8InspectorSession_Inspectable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8InspectorSession_Inspectable> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Inspectable_ptr_const_02d05(tmp);
        }
    }
}

impl unique_ptr_V8Regex {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_V8Regex_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_V8Regex_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4ddf3(this: *mut Self) { Self::reset_V8Regex_ptr(this, std::ptr::null_mut::<V8Regex>()); }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_5bb61(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_V8Regex_ptr(this, std::ptr::null_mut::<V8Regex>());
        this
    }

    #[inline]
    pub unsafe fn reset_V8Regex_ptr(this: *mut Self, __p: *mut V8Regex) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8Regex> { _empty: 0, _of: std::marker::PhantomData }.call_V8Regex_ptr(tmp);
        }
    }
}

impl unique_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_V8StackTraceImpl_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_V8StackTraceImpl_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_da7c5(this: *mut Self) {
        Self::reset_V8StackTraceImpl_ptr(this, std::ptr::null_mut::<V8StackTraceImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8StackTraceImpl_ptr(this: *mut Self, __p: *mut V8StackTraceImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8StackTraceImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_WrapOptions {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WrapOptions_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WrapOptions_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d904d(this: *mut Self) {
        Self::reset_WrapOptions_ptr(this, std::ptr::null_mut::<WrapOptions>());
    }

    #[inline]
    pub unsafe fn reset_WrapOptions_ptr(this: *mut Self, __p: *mut WrapOptions) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WrapOptions> { _empty: 0, _of: std::marker::PhantomData }
                .call_WrapOptions_ptr(tmp);
        }
    }
}

impl unique_ptr_Location {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Location_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Location_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f66eb(this: *mut Self) { Self::reset_Location_ptr(this, std::ptr::null_mut::<Location>()); }

    #[inline]
    pub unsafe fn reset_Location_ptr(this: *mut Self, __p: *mut Location) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Location> { _empty: 0, _of: std::marker::PhantomData }.call_Location_ptr(tmp);
        }
    }
}

impl unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_LocationRange_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_LocationRange_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_75205(this: *mut Self) {
        Self::reset_LocationRange_ptr(this, std::ptr::null_mut::<LocationRange>());
    }

    #[inline]
    pub unsafe fn reset_LocationRange_ptr(this: *mut Self, __p: *mut LocationRange) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LocationRange> { _empty: 0, _of: std::marker::PhantomData }
                .call_LocationRange_ptr(tmp);
        }
    }
}

impl unique_ptr_Scope {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Scope_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Scope_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7bd57(this: *mut Self) { Self::reset_Scope_ptr(this, std::ptr::null_mut::<Scope>()); }

    #[inline]
    pub unsafe fn reset_Scope_ptr(this: *mut Self, __p: *mut Scope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Scope> { _empty: 0, _of: std::marker::PhantomData }.call_Scope_ptr(tmp);
        }
    }
}

impl unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ScriptPosition_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ScriptPosition_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6f0c1(this: *mut Self) {
        Self::reset_ScriptPosition_ptr(this, std::ptr::null_mut::<ScriptPosition>());
    }

    #[inline]
    pub unsafe fn reset_ScriptPosition_ptr(this: *mut Self, __p: *mut ScriptPosition) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptPosition> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScriptPosition_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WasmDisassemblyChunk_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WasmDisassemblyChunk_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7263a(this: *mut Self) {
        Self::reset_WasmDisassemblyChunk_ptr(this, std::ptr::null_mut::<WasmDisassemblyChunk>());
    }

    #[inline]
    pub unsafe fn reset_WasmDisassemblyChunk_ptr(this: *mut Self, __p: *mut WasmDisassemblyChunk) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmDisassemblyChunk> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmDisassemblyChunk_ptr(tmp);
        }
    }
}

impl unique_ptr_DictionaryValue {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DictionaryValue_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DictionaryValue_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_711f2(this: *mut Self) {
        Self::reset_DictionaryValue_ptr(this, std::ptr::null_mut::<DictionaryValue>());
    }

    #[inline]
    pub unsafe fn reset_DictionaryValue_ptr(this: *mut Self, __p: *mut DictionaryValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DictionaryValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_DictionaryValue_ptr(tmp);
        }
    }
}

impl unique_ptr_SamplingHeapProfile {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SamplingHeapProfile_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SamplingHeapProfile_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a41d4(this: *mut Self) {
        Self::reset_SamplingHeapProfile_ptr(this, std::ptr::null_mut::<SamplingHeapProfile>());
    }

    #[inline]
    pub unsafe fn reset_SamplingHeapProfile_ptr(this: *mut Self, __p: *mut SamplingHeapProfile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_SamplingHeapProfile_ptr(tmp);
        }
    }
}

impl unique_ptr_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SamplingHeapProfileNode_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SamplingHeapProfileNode_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d2565(this: *mut Self) {
        Self::reset_SamplingHeapProfileNode_ptr(this, std::ptr::null_mut::<SamplingHeapProfileNode>());
    }

    #[inline]
    pub unsafe fn reset_SamplingHeapProfileNode_ptr(this: *mut Self, __p: *mut SamplingHeapProfileNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfileNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_SamplingHeapProfileNode_ptr(tmp);
        }
    }
}

impl unique_ptr_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SamplingHeapProfileSample_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SamplingHeapProfileSample_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_00462(this: *mut Self) {
        Self::reset_SamplingHeapProfileSample_ptr(this, std::ptr::null_mut::<SamplingHeapProfileSample>());
    }

    #[inline]
    pub unsafe fn reset_SamplingHeapProfileSample_ptr(this: *mut Self, __p: *mut SamplingHeapProfileSample) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfileSample> { _empty: 0, _of: std::marker::PhantomData }
                .call_SamplingHeapProfileSample_ptr(tmp);
        }
    }
}

impl unique_ptr_ListValue {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ListValue_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ListValue_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e76bc(this: *mut Self) {
        Self::reset_ListValue_ptr(this, std::ptr::null_mut::<ListValue>());
    }

    #[inline]
    pub unsafe fn reset_ListValue_ptr(this: *mut Self, __p: *mut ListValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ListValue> { _empty: 0, _of: std::marker::PhantomData }.call_ListValue_ptr(tmp);
        }
    }
}

impl unique_ptr_Object {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Object_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Object_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_018c9(this: *mut Self) { Self::reset_Object_ptr(this, std::ptr::null_mut::<Object>()); }

    #[inline]
    pub unsafe fn reset_Object_ptr(this: *mut Self, __p: *mut Object) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Object> { _empty: 0, _of: std::marker::PhantomData }.call_Object_ptr(tmp);
        }
    }
}

impl unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CoverageRange_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CoverageRange_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bd60a(this: *mut Self) {
        Self::reset_CoverageRange_ptr(this, std::ptr::null_mut::<CoverageRange>());
    }

    #[inline]
    pub unsafe fn reset_CoverageRange_ptr(this: *mut Self, __p: *mut CoverageRange) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CoverageRange> { _empty: 0, _of: std::marker::PhantomData }
                .call_CoverageRange_ptr(tmp);
        }
    }
}

impl unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_FunctionCoverage_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_FunctionCoverage_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ebb7b(this: *mut Self) {
        Self::reset_FunctionCoverage_ptr(this, std::ptr::null_mut::<FunctionCoverage>());
    }

    #[inline]
    pub unsafe fn reset_FunctionCoverage_ptr(this: *mut Self, __p: *mut FunctionCoverage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FunctionCoverage> { _empty: 0, _of: std::marker::PhantomData }
                .call_FunctionCoverage_ptr(tmp);
        }
    }
}

impl unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PositionTickInfo_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PositionTickInfo_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7a8e(this: *mut Self) {
        Self::reset_PositionTickInfo_ptr(this, std::ptr::null_mut::<PositionTickInfo>());
    }

    #[inline]
    pub unsafe fn reset_PositionTickInfo_ptr(this: *mut Self, __p: *mut PositionTickInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PositionTickInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_PositionTickInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_Profile {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Profile_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Profile_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8840c(this: *mut Self) { Self::reset_Profile_ptr(this, std::ptr::null_mut::<Profile>()); }

    #[inline]
    pub unsafe fn reset_Profile_ptr(this: *mut Self, __p: *mut Profile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Profile> { _empty: 0, _of: std::marker::PhantomData }.call_Profile_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ProfileNode_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ProfileNode_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7a1a(this: *mut Self) {
        Self::reset_ProfileNode_ptr(this, std::ptr::null_mut::<ProfileNode>());
    }

    #[inline]
    pub unsafe fn reset_ProfileNode_ptr(this: *mut Self, __p: *mut ProfileNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfileNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfileNode_ptr(tmp);
        }
    }
}

impl unique_ptr_TerminateExecutionCallback {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_TerminateExecutionCallback_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TerminateExecutionCallback_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_afdcd(this: *mut Self) {
        Self::reset_TerminateExecutionCallback_ptr(this, std::ptr::null_mut::<Backend_TerminateExecutionCallback>());
    }

    #[inline]
    pub unsafe fn reset_TerminateExecutionCallback_ptr(this: *mut Self, __p: *mut Backend_TerminateExecutionCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_TerminateExecutionCallback> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TerminateExecutionCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CallArgument_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CallArgument_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b012c(this: *mut Self) {
        Self::reset_CallArgument_ptr(this, std::ptr::null_mut::<CallArgument>());
    }

    #[inline]
    pub unsafe fn reset_CallArgument_ptr(this: *mut Self, __p: *mut CallArgument) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallArgument> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallArgument_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CallFrame_2b440 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CallFrame_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_CallFrame_ptr_3a08a(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_de40d(this: *mut Self) {
        Self::__Cr_reset_CallFrame_ptr_3a08a(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Runtime::CallFrame>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_CallFrame_ptr_3a08a(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Runtime::CallFrame,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Runtime::CallFrame> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_CallFrame_ptr_const_47b58(tmp);
        }
    }
}

impl unique_ptr_CustomPreview {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CustomPreview_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CustomPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a51e8(this: *mut Self) {
        Self::reset_CustomPreview_ptr(this, std::ptr::null_mut::<CustomPreview>());
    }

    #[inline]
    pub unsafe fn reset_CustomPreview_ptr(this: *mut Self, __p: *mut CustomPreview) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CustomPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_CustomPreview_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DeepSerializedValue_2f7ec {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DeepSerializedValue_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_DeepSerializedValue_ptr_2d025(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2867c(this: *mut Self) {
        Self::__Cr_reset_DeepSerializedValue_ptr_2d025(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Runtime::DeepSerializedValue>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DeepSerializedValue_ptr_2d025(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Runtime::DeepSerializedValue,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Runtime::DeepSerializedValue> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DeepSerializedValue_ptr_const_79927(tmp);
        }
    }
}

impl unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_EntryPreview_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_EntryPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a399a(this: *mut Self) {
        Self::reset_EntryPreview_ptr(this, std::ptr::null_mut::<EntryPreview>());
    }

    #[inline]
    pub unsafe fn reset_EntryPreview_ptr(this: *mut Self, __p: *mut EntryPreview) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EntryPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_EntryPreview_ptr(tmp);
        }
    }
}

impl unique_ptr_ExceptionDetails {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ExceptionDetails_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ExceptionDetails_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_19824(this: *mut Self) {
        Self::reset_ExceptionDetails_ptr(this, std::ptr::null_mut::<ExceptionDetails>());
    }

    #[inline]
    pub unsafe fn reset_ExceptionDetails_ptr(this: *mut Self, __p: *mut ExceptionDetails) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExceptionDetails> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExceptionDetails_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectPreview {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ObjectPreview_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ObjectPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f5c74(this: *mut Self) {
        Self::reset_ObjectPreview_ptr(this, std::ptr::null_mut::<ObjectPreview>());
    }

    #[inline]
    pub unsafe fn reset_ObjectPreview_ptr(this: *mut Self, __p: *mut ObjectPreview) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectPreview_ptr(tmp);
        }
    }
}

impl unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_PropertyPreview_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_PropertyPreview_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1e2b3(this: *mut Self) {
        Self::reset_PropertyPreview_ptr(this, std::ptr::null_mut::<PropertyPreview>());
    }

    #[inline]
    pub unsafe fn reset_PropertyPreview_ptr(this: *mut Self, __p: *mut PropertyPreview) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PropertyPreview> { _empty: 0, _of: std::marker::PhantomData }
                .call_PropertyPreview_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_RemoteObject_46b3c {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_RemoteObject_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_RemoteObject_ptr_2c65f(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_49d94(this: *mut Self) {
        Self::__Cr_reset_RemoteObject_ptr_2c65f(this, std::ptr::null_mut::<RemoteObject>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_RemoteObject_ptr_2c65f(this: *mut Self, __p: *mut RemoteObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RemoteObject> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_RemoteObject_ptr_const_eca90(tmp);
        }
    }
}

impl unique_ptr_SerializationOptions {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SerializationOptions_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SerializationOptions_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29ece(this: *mut Self) {
        Self::reset_SerializationOptions_ptr(this, std::ptr::null_mut::<SerializationOptions>());
    }

    #[inline]
    pub unsafe fn reset_SerializationOptions_ptr(this: *mut Self, __p: *mut SerializationOptions) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SerializationOptions> { _empty: 0, _of: std::marker::PhantomData }
                .call_SerializationOptions_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_StackTrace_d8333 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StackTrace_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StackTrace_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c664c(this: *mut Self) {
        Self::reset_StackTrace_ptr(this, std::ptr::null_mut::<StackTrace>());
    }

    #[inline]
    pub unsafe fn reset_StackTrace_ptr(this: *mut Self, __p: *mut StackTrace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StackTrace> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackTrace_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_StackTraceId_8b5b0 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_StackTraceId_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_StackTraceId_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_92a94(this: *mut Self) {
        Self::reset_StackTraceId_ptr(this, std::ptr::null_mut::<StackTraceId>());
    }

    #[inline]
    pub unsafe fn reset_StackTraceId_ptr(this: *mut Self, __p: *mut StackTraceId) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StackTraceId> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackTraceId_ptr(tmp);
        }
    }
}

impl unique_ptr_Value {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Value_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Value_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4d067(this: *mut Self) { Self::reset_Value_ptr(this, std::ptr::null_mut::<Value>()); }

    #[inline]
    pub unsafe fn reset_Value_ptr(this: *mut Self, __p: *mut Value) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Value> { _empty: 0, _of: std::marker::PhantomData }.call_Value_ptr(tmp);
        }
    }
}

impl unique_ptr_SweepingOnMutatorThreadObserver {
    #[inline]
    pub unsafe fn op_assign_68a1(this: *mut Self, __u: *mut unique_ptr_14e5) -> *mut Self {
        Self::reset_SweepingOnMutatorThreadObserver_ptr(
            this,
            unique_ptr_14e5::release(__u) as *mut Sweeper_SweepingOnMutatorThreadObserver,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1bf4b(this: *mut Self) {
        Self::reset_SweepingOnMutatorThreadObserver_ptr(
            this,
            std::ptr::null_mut::<Sweeper_SweepingOnMutatorThreadObserver>(),
        );
    }

    #[inline]
    pub unsafe fn reset_SweepingOnMutatorThreadObserver_ptr(
        this: *mut Self,
        __p: *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper_SweepingOnMutatorThreadObserver> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SweepingOnMutatorThreadObserver_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_PageAllocator_3c9d7 {
    #[inline]
    pub unsafe fn op_assign_af34(this: *mut Self, __u: *mut unique_ptr_BoundedPageAllocator) -> *mut Self {
        Self::__Cr_reset_PageAllocator_ptr_eed8d(
            this,
            unique_ptr_BoundedPageAllocator::release(__u) as *mut PageAllocator,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f77a7(this: *mut Self) {
        Self::__Cr_reset_PageAllocator_ptr_eed8d(this, std::ptr::null_mut::<PageAllocator>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_PageAllocator_ptr_eed8d(this: *mut Self, __p: *mut PageAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_PageAllocator_ptr_const_cba99(tmp);
        }
    }
}

impl unique_ptr_HeapObjectsFilter {
    #[inline]
    pub unsafe fn op_assign_524c(this: *mut Self, __u: *mut unique_ptr_UnreachableObjectsFilter) -> *mut Self {
        Self::reset_HeapObjectsFilter_ptr(
            this,
            unique_ptr_UnreachableObjectsFilter::release(__u) as *mut HeapObjectsFilter,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fe939(this: *mut Self) {
        Self::reset_HeapObjectsFilter_ptr(this, std::ptr::null_mut::<HeapObjectsFilter>());
    }

    #[inline]
    pub unsafe fn reset_HeapObjectsFilter_ptr(this: *mut Self, __p: *mut HeapObjectsFilter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapObjectsFilter> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapObjectsFilter_ptr(tmp);
        }
    }
}

impl unique_ptr_DeferredMessage {
    #[inline]
    pub unsafe fn op_assign_7e1b(this: *mut Self, __u: *mut unique_ptr_IncomingDeferredMessage) -> *mut Self {
        Self::reset_DeferredMessage_ptr(this, unique_ptr_IncomingDeferredMessage::release(__u) as *mut DeferredMessage);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_534ef(this: *mut Self) {
        Self::reset_DeferredMessage_ptr(this, std::ptr::null_mut::<DeferredMessage>());
    }

    #[inline]
    pub unsafe fn reset_DeferredMessage_ptr(this: *mut Self, __p: *mut DeferredMessage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeferredMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeferredMessage_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_b9cf3<BasicTimeZone> {
    #[inline]
    pub unsafe fn __Cr_dtor_e6d62(this: *mut Self) {
        Self::reset_BasicTimeZone_ptr(this, std::ptr::null::<BasicTimeZone>());
    }

    #[inline]
    pub unsafe fn reset_BasicTimeZone_ptr(this: *mut Self, __p: *const BasicTimeZone) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BasicTimeZone> { _empty: 0, _of: std::marker::PhantomData }
                .call_BasicTimeZone_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_b9cf3<RegisterConfiguration> {
    #[inline]
    pub unsafe fn __Cr_dtor_5b4ed(this: *mut Self) {
        Self::reset_RegisterConfiguration_ptr(this, std::ptr::null::<RegisterConfiguration>());
    }

    #[inline]
    pub unsafe fn reset_RegisterConfiguration_ptr(this: *mut Self, __p: *const RegisterConfiguration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RegisterConfiguration> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_RegisterConfiguration_ptr_const_5bbe6(tmp);
        }
    }
}

impl unique_ptr_CustomSpaceBase {
    #[inline]
    pub unsafe fn __Cr_dtor_aa248(this: *mut Self) {
        Self::reset_CustomSpaceBase_ptr(this, std::ptr::null_mut::<CustomSpaceBase>());
    }

    #[inline]
    pub unsafe fn reset_CustomSpaceBase_ptr(this: *mut Self, __p: *mut CustomSpaceBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CustomSpaceBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_CustomSpaceBase_ptr(tmp);
        }
    }
}

impl unique_ptr_ConcurrentMarkingTask {
    #[inline]
    pub unsafe fn __Cr_dtor_80adc(this: *mut Self) {
        Self::reset_ConcurrentMarkingTask_ptr(this, std::ptr::null_mut::<ConcurrentMarkingTask>());
    }

    #[inline]
    pub unsafe fn reset_ConcurrentMarkingTask_ptr(this: *mut Self, __p: *mut ConcurrentMarkingTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConcurrentMarkingTask_ptr(tmp);
        }
    }
}

impl unique_ptr_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn __Cr_dtor_5a996(this: *mut Self) {
        Self::reset_ConcurrentSweepTask_ptr(this, std::ptr::null_mut::<ConcurrentSweepTask>());
    }

    #[inline]
    pub unsafe fn reset_ConcurrentSweepTask_ptr(this: *mut Self, __p: *mut ConcurrentSweepTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentSweepTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConcurrentSweepTask_ptr(tmp);
        }
    }
}

impl unique_ptr_FreeHandlerBase {
    #[inline]
    pub unsafe fn __Cr_dtor_05feb(this: *mut Self) {
        Self::reset_FreeHandlerBase_ptr(this, std::ptr::null_mut::<FreeHandlerBase>());
    }

    #[inline]
    pub unsafe fn reset_FreeHandlerBase_ptr(this: *mut Self, __p: *mut FreeHandlerBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FreeHandlerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_FreeHandlerBase_ptr(tmp);
        }
    }
}

impl unique_ptr_VerificationVisitor {
    #[inline]
    pub unsafe fn __Cr_dtor_59477(this: *mut Self) {
        Self::reset_VerificationVisitor_ptr(this, std::ptr::null_mut::<VerificationVisitor>());
    }

    #[inline]
    pub unsafe fn reset_VerificationVisitor_ptr(this: *mut Self, __p: *mut VerificationVisitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<VerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_VerificationVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_BaseSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_f4c7a(this: *mut Self) {
        Self::reset_BaseSpace_ptr(this, std::ptr::null_mut::<BaseSpace>());
    }

    #[inline]
    pub unsafe fn reset_BaseSpace_ptr(this: *mut Self, __p: *mut BaseSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BaseSpace> { _empty: 0, _of: std::marker::PhantomData }.call_BaseSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_ClassNameAsHeapObjectNameScope {
    #[inline]
    pub unsafe fn __Cr_dtor_5e09b(this: *mut Self) {
        Self::reset_ClassNameAsHeapObjectNameScope_ptr(this, std::ptr::null_mut::<ClassNameAsHeapObjectNameScope>());
    }

    #[inline]
    pub unsafe fn reset_ClassNameAsHeapObjectNameScope_ptr(this: *mut Self, __p: *mut ClassNameAsHeapObjectNameScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ClassNameAsHeapObjectNameScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_ClassNameAsHeapObjectNameScope_ptr(tmp);
        }
    }
}

impl unique_ptr_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn __Cr_dtor_0aa74(this: *mut Self) {
        Self::reset_ConcurrentMarkingVisitor_ptr(this, std::ptr::null_mut::<ConcurrentMarkingVisitor>());
    }

    #[inline]
    pub unsafe fn reset_ConcurrentMarkingVisitor_ptr(this: *mut Self, __p: *mut ConcurrentMarkingVisitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConcurrentMarkingVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_GCInvokerImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_b149e(this: *mut Self) {
        Self::reset_GCInvokerImpl_ptr(this, std::ptr::null_mut::<GCInvoker_GCInvokerImpl>());
    }

    #[inline]
    pub unsafe fn reset_GCInvokerImpl_ptr(this: *mut Self, __p: *mut GCInvoker_GCInvokerImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GCInvoker_GCInvokerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_GCInvokerImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_GCTask_c9275 {
    #[inline]
    pub unsafe fn __Cr_dtor_00a96(this: *mut Self) {
        Self::__Cr_reset_GCTask_ptr_dc02d(this, std::ptr::null_mut::<GCInvoker_GCInvokerImpl_GCTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_GCTask_ptr_dc02d(this: *mut Self, __p: *mut GCInvoker_GCInvokerImpl_GCTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GCInvoker_GCInvokerImpl_GCTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_GCTask_ptr_const_e7444(tmp);
        }
    }
}

impl __Cr_unique_ptr_Heap_aa969 {
    #[inline]
    pub unsafe fn __Cr_dtor_d3e37(this: *mut Self) {
        Self::__Cr_reset_Heap_ptr_85aaa(this, std::ptr::null_mut::<crate::src::heap::cppgc_internal::heap::Heap>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Heap_ptr_85aaa(this: *mut Self, __p: *mut crate::src::heap::cppgc_internal::heap::Heap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::src::heap::cppgc_internal::heap::Heap> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_Heap_ptr_const_903a1(tmp);
        }
    }
}

impl unique_ptr_HeapGrowingImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_fe871(this: *mut Self) {
        Self::reset_HeapGrowingImpl_ptr(this, std::ptr::null_mut::<HeapGrowing_HeapGrowingImpl>());
    }

    #[inline]
    pub unsafe fn reset_HeapGrowingImpl_ptr(this: *mut Self, __p: *mut HeapGrowing_HeapGrowingImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapGrowing_HeapGrowingImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapGrowingImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_LargePageSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_16bc1(this: *mut Self) {
        Self::reset_LargePageSpace_ptr(this, std::ptr::null_mut::<LargePageSpace>());
    }

    #[inline]
    pub unsafe fn reset_LargePageSpace_ptr(this: *mut Self, __p: *mut LargePageSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LargePageSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_LargePageSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_Marker {
    #[inline]
    pub unsafe fn __Cr_dtor_11564(this: *mut Self) { Self::reset_Marker_ptr(this, std::ptr::null_mut::<Marker>()); }

    #[inline]
    pub unsafe fn reset_Marker_ptr(this: *mut Self, __p: *mut Marker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Marker> { _empty: 0, _of: std::marker::PhantomData }.call_Marker_ptr(tmp);
        }
    }
}

impl unique_ptr_MarkerBase {
    #[inline]
    pub unsafe fn __Cr_dtor_3ac26(this: *mut Self) {
        Self::reset_MarkerBase_ptr(this, std::ptr::null_mut::<MarkerBase>());
    }

    #[inline]
    pub unsafe fn reset_MarkerBase_ptr(this: *mut Self, __p: *mut MarkerBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_MarkerBase_ptr(tmp);
        }
    }
}

impl unique_ptr_IncrementalMarkingTask {
    #[inline]
    pub unsafe fn __Cr_dtor_41cc9(this: *mut Self) {
        Self::reset_IncrementalMarkingTask_ptr(this, std::ptr::null_mut::<MarkerBase_IncrementalMarkingTask>());
    }

    #[inline]
    pub unsafe fn reset_IncrementalMarkingTask_ptr(this: *mut Self, __p: *mut MarkerBase_IncrementalMarkingTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkerBase_IncrementalMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_IncrementalMarkingTask_ptr(tmp);
        }
    }
}

impl unique_ptr_MarkingStateBase {
    #[inline]
    pub unsafe fn __Cr_dtor_aaf88(this: *mut Self) {
        Self::reset_MarkingStateBase_ptr(this, std::ptr::null_mut::<MarkingStateBase>());
    }

    #[inline]
    pub unsafe fn reset_MarkingStateBase_ptr(this: *mut Self, __p: *mut MarkingStateBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkingStateBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_MarkingStateBase_ptr(tmp);
        }
    }
}

impl unique_ptr_NormalPageSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_1330b(this: *mut Self) {
        Self::reset_NormalPageSpace_ptr(this, std::ptr::null_mut::<NormalPageSpace>());
    }

    #[inline]
    pub unsafe fn reset_NormalPageSpace_ptr(this: *mut Self, __p: *mut NormalPageSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NormalPageSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_NormalPageSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_PageBackend {
    #[inline]
    pub unsafe fn __Cr_dtor_34a63(this: *mut Self) {
        Self::reset_PageBackend_ptr(this, std::ptr::null_mut::<PageBackend>());
    }

    #[inline]
    pub unsafe fn reset_PageBackend_ptr(this: *mut Self, __p: *mut PageBackend) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PageBackend> { _empty: 0, _of: std::marker::PhantomData }
                .call_PageBackend_ptr(tmp);
        }
    }
}

impl unique_ptr_PageMemoryRegion {
    #[inline]
    pub unsafe fn __Cr_dtor_2e208(this: *mut Self) {
        Self::reset_PageMemoryRegion_ptr(this, std::ptr::null_mut::<PageMemoryRegion>());
    }

    #[inline]
    pub unsafe fn reset_PageMemoryRegion_ptr(this: *mut Self, __p: *mut PageMemoryRegion) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PageMemoryRegion> { _empty: 0, _of: std::marker::PhantomData }
                .call_PageMemoryRegion_ptr(tmp);
        }
    }
}

impl unique_ptr_PreFinalizerHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_957c8(this: *mut Self) {
        Self::reset_PreFinalizerHandler_ptr(this, std::ptr::null_mut::<PreFinalizerHandler>());
    }

    #[inline]
    pub unsafe fn reset_PreFinalizerHandler_ptr(this: *mut Self, __p: *mut PreFinalizerHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PreFinalizerHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_PreFinalizerHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_StatsCollector {
    #[inline]
    pub unsafe fn __Cr_dtor_39de1(this: *mut Self) {
        Self::reset_StatsCollector_ptr(this, std::ptr::null_mut::<StatsCollector>());
    }

    #[inline]
    pub unsafe fn reset_StatsCollector_ptr(this: *mut Self, __p: *mut StatsCollector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StatsCollector> { _empty: 0, _of: std::marker::PhantomData }
                .call_StatsCollector_ptr(tmp);
        }
    }
}

impl unique_ptr_SweeperImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_e1256(this: *mut Self) {
        Self::reset_SweeperImpl_ptr(this, std::ptr::null_mut::<Sweeper_SweeperImpl>());
    }

    #[inline]
    pub unsafe fn reset_SweeperImpl_ptr(this: *mut Self, __p: *mut Sweeper_SweeperImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper_SweeperImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_SweeperImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_IncrementalSweepTask {
    #[inline]
    pub unsafe fn __Cr_dtor_66e61(this: *mut Self) {
        Self::reset_IncrementalSweepTask_ptr(this, std::ptr::null_mut::<Sweeper_SweeperImpl_IncrementalSweepTask>());
    }

    #[inline]
    pub unsafe fn reset_IncrementalSweepTask_ptr(this: *mut Self, __p: *mut Sweeper_SweeperImpl_IncrementalSweepTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper_SweeperImpl_IncrementalSweepTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_IncrementalSweepTask_ptr(tmp);
        }
    }
}

impl unique_ptr_WeakCallbackJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_453ca(this: *mut Self) {
        Self::reset_WeakCallbackJobTask_ptr(this, std::ptr::null_mut::<WeakCallbackJobTask>());
    }

    #[inline]
    pub unsafe fn reset_WeakCallbackJobTask_ptr(this: *mut Self, __p: *mut WeakCallbackJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WeakCallbackJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_WeakCallbackJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_Stack {
    #[inline]
    pub unsafe fn __Cr_dtor_8d5dc(this: *mut Self) { Self::reset_Stack_ptr(this, std::ptr::null_mut::<Stack>()); }

    #[inline]
    pub unsafe fn reset_Stack_ptr(this: *mut Self, __p: *mut Stack) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Stack> { _empty: 0, _of: std::marker::PhantomData }.call_Stack_ptr(tmp);
        }
    }
}

impl unique_ptr_Collator {
    #[inline]
    pub unsafe fn __Cr_dtor_2bcc4(this: *mut Self) { Self::reset_Collator_ptr(this, std::ptr::null_mut::<Collator>()); }

    #[inline]
    pub unsafe fn reset_Collator_ptr(this: *mut Self, __p: *mut Collator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Collator> { _empty: 0, _of: std::marker::PhantomData }.call_Collator_ptr(tmp);
        }
    }
}

impl unique_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_1735e(this: *mut Self) {
        Self::reset_DateIntervalFormat_ptr(this, std::ptr::null_mut::<DateIntervalFormat>());
    }

    #[inline]
    pub unsafe fn reset_DateIntervalFormat_ptr(this: *mut Self, __p: *mut DateIntervalFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DateIntervalFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_DateIntervalFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_DateTimePatternGenerator {
    #[inline]
    pub unsafe fn __Cr_dtor_bd626(this: *mut Self) {
        Self::reset_DateTimePatternGenerator_ptr(this, std::ptr::null_mut::<DateTimePatternGenerator>());
    }

    #[inline]
    pub unsafe fn reset_DateTimePatternGenerator_ptr(this: *mut Self, __p: *mut DateTimePatternGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DateTimePatternGenerator> { _empty: 0, _of: std::marker::PhantomData }
                .call_DateTimePatternGenerator_ptr(tmp);
        }
    }
}

impl unique_ptr_ListFormatter {
    #[inline]
    pub unsafe fn __Cr_dtor_28f3e(this: *mut Self) {
        Self::reset_ListFormatter_ptr(this, std::ptr::null_mut::<ListFormatter>());
    }

    #[inline]
    pub unsafe fn reset_ListFormatter_ptr(this: *mut Self, __p: *mut ListFormatter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }
                .call_ListFormatter_ptr(tmp);
        }
    }
}

impl unique_ptr_Locale {
    #[inline]
    pub unsafe fn __Cr_dtor_2ae43(this: *mut Self) { Self::reset_Locale_ptr(this, std::ptr::null_mut::<Locale>()); }

    #[inline]
    pub unsafe fn reset_Locale_ptr(this: *mut Self, __p: *mut Locale) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Locale> { _empty: 0, _of: std::marker::PhantomData }.call_Locale_ptr(tmp);
        }
    }
}

impl unique_ptr_LocaleDisplayNames {
    #[inline]
    pub unsafe fn __Cr_dtor_381b2(this: *mut Self) {
        Self::reset_LocaleDisplayNames_ptr(this, std::ptr::null_mut::<LocaleDisplayNames>());
    }

    #[inline]
    pub unsafe fn reset_LocaleDisplayNames_ptr(this: *mut Self, __p: *mut LocaleDisplayNames) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LocaleDisplayNames> { _empty: 0, _of: std::marker::PhantomData }
                .call_LocaleDisplayNames_ptr(tmp);
        }
    }
}

impl unique_ptr_NumberingSystem {
    #[inline]
    pub unsafe fn __Cr_dtor_c6501(this: *mut Self) {
        Self::reset_NumberingSystem_ptr(this, std::ptr::null_mut::<NumberingSystem>());
    }

    #[inline]
    pub unsafe fn reset_NumberingSystem_ptr(this: *mut Self, __p: *mut NumberingSystem) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NumberingSystem> { _empty: 0, _of: std::marker::PhantomData }
                .call_NumberingSystem_ptr(tmp);
        }
    }
}

impl unique_ptr_StringEnumeration {
    #[inline]
    pub unsafe fn __Cr_dtor_702af(this: *mut Self) {
        Self::reset_StringEnumeration_ptr(this, std::ptr::null_mut::<StringEnumeration>());
    }

    #[inline]
    pub unsafe fn reset_StringEnumeration_ptr(this: *mut Self, __p: *mut StringEnumeration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringEnumeration> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringEnumeration_ptr(tmp);
        }
    }
}

impl unique_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_91afa(this: *mut Self) {
        Self::reset___empty_state_i8_ptr(this, std::ptr::null_mut::<__empty_state_i8>());
    }

    #[inline]
    pub unsafe fn reset___empty_state_i8_ptr(this: *mut Self, __p: *mut __empty_state_i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__empty_state_i8> { _empty: 0, _of: std::marker::PhantomData }
                .call___empty_state_i8_ptr(tmp);
        }
    }
}

impl unique_ptr_522f {
    #[inline]
    pub unsafe fn __Cr_dtor_0c0b6(this: *mut Self) {
        Self::reset___hash_node_a6ad_ptr(this, std::ptr::null_mut::<__hash_node_a6ad>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_a6ad_ptr(this: *mut Self, __p: *mut __hash_node_a6ad) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_a6ad>>::call___hash_node_a6ad_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_4fc3 {
    #[inline]
    pub unsafe fn __Cr_dtor_d81ce(this: *mut Self) {
        Self::reset___hash_node_b8cc_ptr(this, std::ptr::null_mut::<__hash_node<__hash_value_type_a458, pair_3afd>>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_b8cc_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_a458, pair_3afd>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_6b4e>::call___hash_node_b8cc_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_18b4 {
    #[inline]
    pub unsafe fn __Cr_dtor_3dc94(this: *mut Self) {
        Self::reset___hash_node_df8d_ptr(this, std::ptr::null_mut::<__hash_node_df8d>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_df8d_ptr(this: *mut Self, __p: *mut __hash_node_df8d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_df8d>>::call___hash_node_df8d_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_bb24_fbb24 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b114(this: *mut Self) {
        Self::reset___hash_node_5227_ptr(this, std::ptr::null_mut::<__hash_node_5227>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_5227_ptr(this: *mut Self, __p: *mut __hash_node_5227) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_5227>>::call___hash_node_5227_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_4897 {
    #[inline]
    pub unsafe fn __Cr_dtor_2389c(this: *mut Self) {
        Self::reset___hash_node_bd3b_ptr(this, std::ptr::null_mut::<__hash_node_bd3b>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_bd3b_ptr(this: *mut Self, __p: *mut __hash_node_bd3b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_bd3b>>::call___hash_node_bd3b_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_1996 {
    #[inline]
    pub unsafe fn __Cr_dtor_5a5fb(this: *mut Self) {
        Self::reset___hash_node_6f99_ptr(this, std::ptr::null_mut::<__hash_node_6f99>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_6f99_ptr(this: *mut Self, __p: *mut __hash_node_6f99) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_6f99>>::call___hash_node_6f99_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_0ee4 {
    #[inline]
    pub unsafe fn __Cr_dtor_1d0da(this: *mut Self) {
        Self::reset___hash_node_2ed0_ptr(this, std::ptr::null_mut::<__hash_node_2ed0>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_2ed0_ptr(this: *mut Self, __p: *mut __hash_node_2ed0) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_2ed0>>::call___hash_node_2ed0_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_b348 {
    #[inline]
    pub unsafe fn __Cr_dtor_bea72(this: *mut Self) {
        Self::reset___hash_node_8ab7_ptr(
            this,
            std::ptr::null_mut::<
                __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_8ab7_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_85cf>::call___hash_node_8ab7_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8c99 {
    #[inline]
    pub unsafe fn __Cr_dtor_95001(this: *mut Self) {
        Self::reset___hash_node_0e35_ptr(this, std::ptr::null_mut::<__hash_node_0e35>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_0e35_ptr(this: *mut Self, __p: *mut __hash_node_0e35) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_0e35>>::call___hash_node_0e35_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_cc8b {
    #[inline]
    pub unsafe fn __Cr_dtor_a9595(this: *mut Self) {
        Self::reset___hash_node_5591_ptr(this, std::ptr::null_mut::<__hash_node_5591>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_5591_ptr(this: *mut Self, __p: *mut __hash_node_5591) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_5591>>::call___hash_node_5591_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_b081 {
    #[inline]
    pub unsafe fn __Cr_dtor_1a8d2(this: *mut Self) {
        Self::reset___hash_node_203f_ptr(
            this,
            std::ptr::null_mut::<
                __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_203f_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_e3d5>::call___hash_node_203f_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6590 {
    #[inline]
    pub unsafe fn __Cr_dtor_9742d(this: *mut Self) {
        Self::reset___hash_node_54bb_ptr(this, std::ptr::null_mut::<__hash_node_54bb>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_54bb_ptr(this: *mut Self, __p: *mut __hash_node_54bb) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_54bb>>::call___hash_node_54bb_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_3ffe {
    #[inline]
    pub unsafe fn __Cr_dtor_6aaac(this: *mut Self) {
        Self::reset___hash_node_d494_ptr(this, std::ptr::null_mut::<__hash_node_d494>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_d494_ptr(this: *mut Self, __p: *mut __hash_node_d494) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_d494>>::call___hash_node_d494_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_cc48 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d634(this: *mut Self) {
        Self::reset___hash_node_08ec_ptr(this, std::ptr::null_mut::<__hash_node_08ec>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_08ec_ptr(this: *mut Self, __p: *mut __hash_node_08ec) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_08ec>>::call___hash_node_08ec_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_3bf1 {
    #[inline]
    pub unsafe fn __Cr_dtor_500f5(this: *mut Self) {
        Self::reset___hash_node_7c4a_ptr(this, std::ptr::null_mut::<__hash_node_7c4a>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_7c4a_ptr(this: *mut Self, __p: *mut __hash_node_7c4a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_7c4a>>::call___hash_node_7c4a_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_5884 {
    #[inline]
    pub unsafe fn __Cr_dtor_d38b8(this: *mut Self) {
        Self::reset___hash_node_c54d_ptr(this, std::ptr::null_mut::<__hash_node_c54d>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_c54d_ptr(this: *mut Self, __p: *mut __hash_node_c54d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_c54d>>::call___hash_node_c54d_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_09f2 {
    #[inline]
    pub unsafe fn __Cr_dtor_43128(this: *mut Self) {
        Self::reset___hash_node_eaaf_ptr(this, std::ptr::null_mut::<__hash_node_eaaf>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_eaaf_ptr(this: *mut Self, __p: *mut __hash_node_eaaf) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_eaaf>>::call___hash_node_eaaf_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_f025 {
    #[inline]
    pub unsafe fn __Cr_dtor_83ae8(this: *mut Self) {
        Self::reset___hash_node_55d5_ptr(this, std::ptr::null_mut::<__hash_node_55d5>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_55d5_ptr(this: *mut Self, __p: *mut __hash_node_55d5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_55d5>>::call___hash_node_55d5_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_676a {
    #[inline]
    pub unsafe fn __Cr_dtor_7b5d6(this: *mut Self) {
        Self::reset___hash_node_d457_ptr(this, std::ptr::null_mut::<__hash_node_d457>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_d457_ptr(this: *mut Self, __p: *mut __hash_node_d457) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_d457>>::call___hash_node_d457_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_43ca {
    #[inline]
    pub unsafe fn __Cr_dtor_fe20c(this: *mut Self) {
        Self::reset___hash_node_ebb4_ptr(this, std::ptr::null_mut::<__hash_node_ebb4>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_ebb4_ptr(this: *mut Self, __p: *mut __hash_node_ebb4) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_ebb4>>::call___hash_node_ebb4_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_0af6 {
    #[inline]
    pub unsafe fn __Cr_dtor_1451f(this: *mut Self) {
        Self::reset___hash_node_6e32_ptr(this, std::ptr::null_mut::<__hash_node_6e32>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_6e32_ptr(this: *mut Self, __p: *mut __hash_node_6e32) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_6e32>>::call___hash_node_6e32_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_9847 {
    #[inline]
    pub unsafe fn __Cr_dtor_641b0(this: *mut Self) {
        Self::reset___hash_node_0605_ptr(this, std::ptr::null_mut::<__hash_node_0605>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_0605_ptr(this: *mut Self, __p: *mut __hash_node_0605) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_0605>>::call___hash_node_0605_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_c024 {
    #[inline]
    pub unsafe fn __Cr_dtor_abd26(this: *mut Self) {
        Self::reset___hash_node_1d02_ptr(this, std::ptr::null_mut::<__hash_node<__hash_value_type_c768, pair_0cf4>>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_1d02_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_c768, pair_0cf4>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_fc35>::call___hash_node_1d02_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9774 {
    #[inline]
    pub unsafe fn __Cr_dtor_14e9e(this: *mut Self) {
        Self::reset___hash_node_057e_ptr(this, std::ptr::null_mut::<__hash_node_057e>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_057e_ptr(this: *mut Self, __p: *mut __hash_node_057e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_057e>>::call___hash_node_057e_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_65db {
    #[inline]
    pub unsafe fn __Cr_dtor_3f9c0(this: *mut Self) {
        Self::reset___hash_node_5af7_ptr(this, std::ptr::null_mut::<__hash_node_5af7>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_5af7_ptr(this: *mut Self, __p: *mut __hash_node_5af7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_5af7>>::call___hash_node_5af7_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_5729 {
    #[inline]
    pub unsafe fn __Cr_dtor_1b66b(this: *mut Self) {
        Self::reset___hash_node_c5af_ptr(this, std::ptr::null_mut::<__hash_node_c5af>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_c5af_ptr(this: *mut Self, __p: *mut __hash_node_c5af) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_c5af>>::call___hash_node_c5af_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_585b {
    #[inline]
    pub unsafe fn __Cr_dtor_1b0ea(this: *mut Self) {
        Self::reset___hash_node_9a30_ptr(this, std::ptr::null_mut::<__hash_node_9a30>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_9a30_ptr(this: *mut Self, __p: *mut __hash_node_9a30) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_9a30>>::call___hash_node_9a30_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_abbd {
    #[inline]
    pub unsafe fn __Cr_dtor_382d1(this: *mut Self) {
        Self::reset___hash_node_911d_ptr(this, std::ptr::null_mut::<__hash_node_911d>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_911d_ptr(this: *mut Self, __p: *mut __hash_node_911d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_911d>>::call___hash_node_911d_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_ebb4 {
    #[inline]
    pub unsafe fn __Cr_dtor_60e0d(this: *mut Self) {
        Self::reset___hash_node_af08_ptr(
            this,
            std::ptr::null_mut::<__hash_node<__hash_value_type_String16_716b, pair_const_String16_041c>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_af08_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_String16_716b, pair_const_String16_041c>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_6c1c>::call___hash_node_af08_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_083d {
    #[inline]
    pub unsafe fn __Cr_dtor_c9317(this: *mut Self) {
        Self::reset___hash_node_1443_ptr(this, std::ptr::null_mut::<__hash_node_1443>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_1443_ptr(this: *mut Self, __p: *mut __hash_node_1443) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_1443>>::call___hash_node_1443_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_91b0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1326a(this: *mut Self) {
        Self::reset___hash_node_f2e5_ptr(this, std::ptr::null_mut::<__hash_node_f2e5>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_f2e5_ptr(this: *mut Self, __p: *mut __hash_node_f2e5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_f2e5>>::call___hash_node_f2e5_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_fcf1 {
    #[inline]
    pub unsafe fn __Cr_dtor_cc427(this: *mut Self) {
        Self::reset___hash_node_67c9_ptr(this, std::ptr::null_mut::<__hash_node_67c9>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_67c9_ptr(this: *mut Self, __p: *mut __hash_node_67c9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_67c9>>::call___hash_node_67c9_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_9154_09154 {
    #[inline]
    pub unsafe fn __Cr_dtor_494c7(this: *mut Self) {
        Self::reset___hash_node_4a94_ptr(this, std::ptr::null_mut::<__hash_node_4a94>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_4a94_ptr(this: *mut Self, __p: *mut __hash_node_4a94) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_4a94>>::call___hash_node_4a94_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_fbee {
    #[inline]
    pub unsafe fn __Cr_dtor_0c90f(this: *mut Self) {
        Self::reset___hash_node_String16_void_ptr_ptr(this, std::ptr::null_mut::<__hash_node<String16, String16>>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_String16_void_ptr_ptr(this: *mut Self, __p: *mut __hash_node<String16, String16>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator___hash_node_String16_void_ptr>::call___hash_node_String16_void_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr___loop_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_10f26(this: *mut Self) {
        Self::reset___loop_i8_ptr(this, std::ptr::null_mut::<__loop_i8>());
    }

    #[inline]
    pub unsafe fn reset___loop_i8_ptr(this: *mut Self, __p: *mut __loop_i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__loop_i8> { _empty: 0, _of: std::marker::PhantomData }.call___loop_i8_ptr(tmp);
        }
    }
}

impl unique_ptr___node_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_aaa13(this: *mut Self) {
        Self::reset___node_i8_ptr(this, std::ptr::null_mut::<__node_i8>());
    }

    #[inline]
    pub unsafe fn reset___node_i8_ptr(this: *mut Self, __p: *mut __node_i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__node_i8> { _empty: 0, _of: std::marker::PhantomData }.call___node_i8_ptr(tmp);
        }
    }
}

impl unique_ptr___thread_struct {
    #[inline]
    pub unsafe fn __Cr_dtor_aaf71(this: *mut Self) {
        Self::reset___thread_struct_ptr(this, std::ptr::null_mut::<__thread_struct>());
    }

    #[inline]
    pub unsafe fn reset___thread_struct_ptr(this: *mut Self, __p: *mut __thread_struct) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<__thread_struct> { _empty: 0, _of: std::marker::PhantomData }
                .call___thread_struct_ptr(tmp);
        }
    }
}

impl unique_ptr_82cb {
    #[inline]
    pub unsafe fn __Cr_dtor_0527b(this: *mut Self) {
        Self::__Cr_reset___tree_node_1f21_ptr_013dc(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset___tree_node_1f21_ptr_013dc(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_9077___tree_deleter::__Cr_call_T_a4edd(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl __Cr_unique_ptr_8b37_18b37 {
    #[inline]
    pub unsafe fn __Cr_dtor_f5a81(this: *mut Self) {
        Self::__Cr_reset___tree_node_1f21_ptr_6a50a(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset___tree_node_1f21_ptr_6a50a(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_37d1>::call___tree_node_1f21_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f057 {
    #[inline]
    pub unsafe fn __Cr_dtor_f9d68(this: *mut Self) {
        Self::reset___tree_node_8e2d_ptr(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_8e2d_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_dbf3>::call___tree_node_8e2d_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_34a6 {
    #[inline]
    pub unsafe fn __Cr_dtor_a0b87(this: *mut Self) {
        Self::reset___tree_node_d3eb_ptr(this, std::ptr::null_mut::<__tree_node_d3eb>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_d3eb_ptr(this: *mut Self, __p: *mut __tree_node_d3eb) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_d3eb>>::call___tree_node_d3eb_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_1a91 {
    #[inline]
    pub unsafe fn __Cr_dtor_779df(this: *mut Self) {
        Self::reset___tree_node_84b9_ptr(this, std::ptr::null_mut::<__tree_node_84b9>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_84b9_ptr(this: *mut Self, __p: *mut __tree_node_84b9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_84b9>>::call___tree_node_84b9_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_cd43 {
    #[inline]
    pub unsafe fn __Cr_dtor_9a2b4(this: *mut Self) {
        Self::reset___tree_node_1ad7_ptr(this, std::ptr::null_mut::<__tree_node_1ad7>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_1ad7_ptr(this: *mut Self, __p: *mut __tree_node_1ad7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_1ad7>>::call___tree_node_1ad7_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_0e3c {
    #[inline]
    pub unsafe fn __Cr_dtor_e3e9d(this: *mut Self) {
        Self::reset___tree_node_05fb_ptr(this, std::ptr::null_mut::<__tree_node_05fb>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_05fb_ptr(this: *mut Self, __p: *mut __tree_node_05fb) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_05fb>>::call___tree_node_05fb_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_c716 {
    #[inline]
    pub unsafe fn __Cr_dtor_4a93f(this: *mut Self) {
        Self::reset___tree_node_dafc_ptr(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_dafc_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<
            __value_type_string_unique_ptr_Calendar,
            pair_const_string_unique_ptr_Calendar,
        >,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_ecf5>::call___tree_node_dafc_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c5dc {
    #[inline]
    pub unsafe fn __Cr_dtor_fdd57(this: *mut Self) {
        Self::reset___tree_node_efc7_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_efc7_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_54da>::call___tree_node_efc7_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a515 {
    #[inline]
    pub unsafe fn __Cr_dtor_3fba9(this: *mut Self) {
        Self::reset___tree_node_8f77_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_8f77_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_beea>::call___tree_node_8f77_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_73d9 {
    #[inline]
    pub unsafe fn __Cr_dtor_c7009(this: *mut Self) {
        Self::reset___tree_node_8b9f_ptr(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_8b9f_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_c6d6>::call___tree_node_8b9f_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_111b {
    #[inline]
    pub unsafe fn __Cr_dtor_74952(this: *mut Self) {
        Self::reset___tree_node_a0cb_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_a0cb_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_f909>::call___tree_node_a0cb_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a821 {
    #[inline]
    pub unsafe fn __Cr_dtor_54c26(this: *mut Self) {
        Self::reset___tree_node_9f1a_ptr(this, std::ptr::null_mut::<__tree_node_9f1a>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_9f1a_ptr(this: *mut Self, __p: *mut __tree_node_9f1a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_9f1a>>::call___tree_node_9f1a_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_477b {
    #[inline]
    pub unsafe fn __Cr_dtor_e83f1(this: *mut Self) {
        Self::reset___tree_node_0f1e_ptr(this, std::ptr::null_mut::<__tree_node_0f1e>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_0f1e_ptr(this: *mut Self, __p: *mut __tree_node_0f1e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_0f1e>>::call___tree_node_0f1e_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_b46c {
    #[inline]
    pub unsafe fn __Cr_dtor_5bfce(this: *mut Self) {
        Self::reset___tree_node_6a12_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_6a12_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_4deb>::call___tree_node_6a12_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1365 {
    #[inline]
    pub unsafe fn __Cr_dtor_a7ce1(this: *mut Self) {
        Self::reset___tree_node_43a7_ptr(this, std::ptr::null_mut::<__tree_node_43a7>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_43a7_ptr(this: *mut Self, __p: *mut __tree_node_43a7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_43a7>>::call___tree_node_43a7_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_aae5 {
    #[inline]
    pub unsafe fn __Cr_dtor_10feb(this: *mut Self) {
        Self::reset___tree_node_f73a_ptr(this, std::ptr::null_mut::<__tree_node_f73a>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_f73a_ptr(this: *mut Self, __p: *mut __tree_node_f73a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_f73a>>::call___tree_node_f73a_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_33c8 {
    #[inline]
    pub unsafe fn __Cr_dtor_fcb96(this: *mut Self) {
        Self::reset___tree_node_81d7_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_81d7_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_f4fb>::call___tree_node_81d7_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl __Cr_unique_ptr_794c_e794c {
    #[inline]
    pub unsafe fn __Cr_dtor_18f2c(this: *mut Self) {
        Self::reset___tree_node_97bc_ptr(this, std::ptr::null_mut::<__tree_node_97bc>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_97bc_ptr(this: *mut Self, __p: *mut __tree_node_97bc) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_97bc>>::call___tree_node_97bc_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_0dca {
    #[inline]
    pub unsafe fn __Cr_dtor_958bd(this: *mut Self) {
        Self::reset___tree_node_e851_ptr(this, std::ptr::null_mut::<__tree_node_e851>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_e851_ptr(this: *mut Self, __p: *mut __tree_node_e851) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_e851>>::call___tree_node_e851_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_67ac {
    #[inline]
    pub unsafe fn __Cr_dtor_fe955(this: *mut Self) {
        Self::reset___tree_node_b6a4_ptr(this, std::ptr::null_mut::<__tree_node_b6a4>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_b6a4_ptr(this: *mut Self, __p: *mut __tree_node_b6a4) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_b6a4>>::call___tree_node_b6a4_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2497 {
    #[inline]
    pub unsafe fn __Cr_dtor_c137e(this: *mut Self) {
        Self::reset___tree_node_2b94_ptr(this, std::ptr::null_mut::<__tree_node_2b94>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_2b94_ptr(this: *mut Self, __p: *mut __tree_node_2b94) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_2b94>>::call___tree_node_2b94_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_b0cd {
    #[inline]
    pub unsafe fn __Cr_dtor_ba39d(this: *mut Self) {
        Self::reset___tree_node_3e1f_ptr(this, std::ptr::null_mut::<__tree_node_3e1f>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_3e1f_ptr(this: *mut Self, __p: *mut __tree_node_3e1f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_3e1f>>::call___tree_node_3e1f_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_9896 {
    #[inline]
    pub unsafe fn __Cr_dtor_24669(this: *mut Self) {
        Self::__Cr_reset___tree_node_usize_void_ptr_ptr_3769c(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<usize, usize>>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset___tree_node_usize_void_ptr_ptr_3769c(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<usize, usize>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_usize_less_usize_allocator_usize___tree_deleter::__Cr_call_T_9bcff(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0150 {
    #[inline]
    pub unsafe fn __Cr_dtor_5f9e1(this: *mut Self) {
        Self::reset___tree_node_String16_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<String16, String16>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_String16_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<String16, String16>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator___tree_node_String16_void_ptr>::call___tree_node_String16_void_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_map_u32_NameMap {
    #[inline]
    pub unsafe fn __Cr_dtor_97edc(this: *mut Self) {
        Self::reset_map_u32_NameMap_ptr(this, std::ptr::null_mut::<map_u32_NameMap>());
    }

    #[inline]
    pub unsafe fn reset_map_u32_NameMap_ptr(this: *mut Self, __p: *mut map_u32_NameMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<map_u32_NameMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_map_u32_NameMap_ptr(tmp);
        }
    }
}

impl unique_ptr_map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn __Cr_dtor_a321c(this: *mut Self) {
        Self::reset_map_u32_WireBytesRef_ptr(this, std::ptr::null_mut::<map_u32_WireBytesRef>());
    }

    #[inline]
    pub unsafe fn reset_map_u32_WireBytesRef_ptr(this: *mut Self, __p: *mut map_u32_WireBytesRef) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<map_u32_WireBytesRef> { _empty: 0, _of: std::marker::PhantomData }
                .call_map_u32_WireBytesRef_ptr(tmp);
        }
    }
}

impl unique_ptr_ostream {
    #[inline]
    pub unsafe fn __Cr_dtor_efbd6(this: *mut Self) { Self::reset_ostream_ptr(this, std::ptr::null_mut::<ostream>()); }

    #[inline]
    pub unsafe fn reset_ostream_ptr(this: *mut Self, __p: *mut ostream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ostream> { _empty: 0, _of: std::marker::PhantomData }.call_ostream_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_b539b<pair_span_const_u8_f2cd, *mut __destruct_n> {
    #[inline]
    pub unsafe fn __Cr_dtor_77964(this: *mut Self) {
        Self::reset_pair_span_const_u8_f2cd_ptr(this, std::ptr::null_mut::<pair_span_const_u8_f2cd>());
    }

    #[inline]
    pub unsafe fn reset_pair_span_const_u8_f2cd_ptr(this: *mut Self, __p: *mut pair_span_const_u8_f2cd) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __destruct_n::call_e4ce((*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b4f2 {
    #[inline]
    pub unsafe fn __Cr_dtor_f5b5f(this: *mut Self) {
        Self::reset_unordered_map_i32_shared_ptr_InspectedContext_ptr(
            this,
            std::ptr::null_mut::<unordered_map_i32_shared_ptr_InspectedContext>(),
        );
    }

    #[inline]
    pub unsafe fn reset_unordered_map_i32_shared_ptr_InspectedContext_ptr(
        this: *mut Self,
        __p: *mut unordered_map_i32_shared_ptr_InspectedContext,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<unordered_map_i32_shared_ptr_InspectedContext> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_unordered_map_i32_shared_ptr_InspectedContext_ptr(tmp);
        }
    }
}

impl unique_ptr_4834 {
    #[inline]
    pub unsafe fn __Cr_dtor_e7576(this: *mut Self) {
        Self::reset_unordered_set_Tagged_HeapObject_Hasher_ptr(
            this,
            std::ptr::null_mut::<unordered_set_Tagged_HeapObject_Hasher>(),
        );
    }

    #[inline]
    pub unsafe fn reset_unordered_set_Tagged_HeapObject_Hasher_ptr(
        this: *mut Self,
        __p: *mut unordered_set_Tagged_HeapObject_Hasher,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<unordered_set_Tagged_HeapObject_Hasher> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_unordered_set_Tagged_HeapObject_Hasher_ptr(tmp);
        }
    }
}

impl unique_ptr_4769 {
    #[inline]
    pub unsafe fn __Cr_dtor_12b82(this: *mut Self) {
        Self::reset_vector_unique_ptr_ResolvedBreakpoint_ptr(
            this,
            std::ptr::null_mut::<vector_unique_ptr_ResolvedBreakpoint>(),
        );
    }

    #[inline]
    pub unsafe fn reset_vector_unique_ptr_ResolvedBreakpoint_ptr(
        this: *mut Self,
        __p: *mut vector_unique_ptr_ResolvedBreakpoint,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<vector_unique_ptr_ResolvedBreakpoint> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_vector_unique_ptr_ResolvedBreakpoint_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter> {
    #[inline]
    pub unsafe fn __Cr_dtor_90d56(this: *mut Self) { Self::__Cr_reset_u8_ptr_10b9b(this, std::ptr::null_mut::<u8>()); }

    #[inline]
    pub unsafe fn __Cr_reset_u8_ptr_10b9b(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            SandboxFreeDeleter { _empty: 0 }.call(tmp as *mut rt::c_void);
        }
    }
}

impl unique_ptr_AllocationProfile {
    #[inline]
    pub unsafe fn __Cr_dtor_451b2(this: *mut Self) {
        Self::reset_AllocationProfile_ptr(this, std::ptr::null_mut::<AllocationProfile>());
    }

    #[inline]
    pub unsafe fn reset_AllocationProfile_ptr(this: *mut Self, __p: *mut AllocationProfile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AllocationProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_AllocationProfile_ptr(tmp);
        }
    }
}

impl unique_ptr_Allocator {
    #[inline]
    pub unsafe fn __Cr_dtor_9c596(this: *mut Self) {
        Self::reset_Allocator_ptr(this, std::ptr::null_mut::<ArrayBuffer_Allocator>());
    }

    #[inline]
    pub unsafe fn reset_Allocator_ptr(this: *mut Self, __p: *mut ArrayBuffer_Allocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ArrayBuffer_Allocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_Allocator_ptr(tmp);
        }
    }
}

impl unique_ptr_CustomSpaceStatisticsReceiver {
    #[inline]
    pub unsafe fn __Cr_dtor_3b2b0(this: *mut Self) {
        Self::reset_CustomSpaceStatisticsReceiver_ptr(this, std::ptr::null_mut::<CustomSpaceStatisticsReceiver>());
    }

    #[inline]
    pub unsafe fn reset_CustomSpaceStatisticsReceiver_ptr(this: *mut Self, __p: *mut CustomSpaceStatisticsReceiver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CustomSpaceStatisticsReceiver> { _empty: 0, _of: std::marker::PhantomData }
                .call_CustomSpaceStatisticsReceiver_ptr(tmp);
        }
    }
}

impl unique_ptr_DiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn __Cr_dtor_397d2(this: *mut Self) {
        Self::reset_DiscardedSamplesDelegate_ptr(this, std::ptr::null_mut::<DiscardedSamplesDelegate>());
    }

    #[inline]
    pub unsafe fn reset_DiscardedSamplesDelegate_ptr(this: *mut Self, __p: *mut DiscardedSamplesDelegate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DiscardedSamplesDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_DiscardedSamplesDelegate_ptr(tmp);
        }
    }
}

impl unique_ptr_Node {
    #[inline]
    pub unsafe fn __Cr_dtor_af978(this: *mut Self) {
        Self::reset_Node_ptr(this, std::ptr::null_mut::<EmbedderGraph_Node>());
    }

    #[inline]
    pub unsafe fn reset_Node_ptr(this: *mut Self, __p: *mut EmbedderGraph_Node) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderGraph_Node> { _empty: 0, _of: std::marker::PhantomData }
                .call_Node_ptr(tmp);
        }
    }
}

impl unique_ptr_Extension {
    #[inline]
    pub unsafe fn __Cr_dtor_d877f(this: *mut Self) {
        Self::reset_Extension_ptr(this, std::ptr::null_mut::<Extension>());
    }

    #[inline]
    pub unsafe fn reset_Extension_ptr(this: *mut Self, __p: *mut Extension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Extension> { _empty: 0, _of: std::marker::PhantomData }.call_Extension_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_JobTask_1a2db {
    #[inline]
    pub unsafe fn __Cr_dtor_de31a(this: *mut Self) {
        Self::__Cr_reset_JobTask_ptr_ce45a(this, std::ptr::null_mut::<JobTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_JobTask_ptr_ce45a(this: *mut Self, __p: *mut JobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JobTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_JobTask_ptr_const_a0adf(tmp);
        }
    }
}

impl __Cr_unique_ptr_MeasureMemoryDelegate_1f441 {
    #[inline]
    pub unsafe fn __Cr_dtor_bd4ce(this: *mut Self) {
        Self::__Cr_reset_MeasureMemoryDelegate_ptr_d1fc9(this, std::ptr::null_mut::<MeasureMemoryDelegate>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_MeasureMemoryDelegate_ptr_d1fc9(this: *mut Self, __p: *mut MeasureMemoryDelegate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MeasureMemoryDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_MeasureMemoryDelegate_ptr_const_3ab09(tmp);
        }
    }
}

impl __Cr_unique_ptr_PropertyDescriptor_e0e2f {
    #[inline]
    pub unsafe fn __Cr_dtor_0b0f4(this: *mut Self) {
        Self::__Cr_reset_PropertyDescriptor_ptr_a30d9(this, std::ptr::null_mut::<PropertyDescriptor>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_PropertyDescriptor_ptr_a30d9(this: *mut Self, __p: *mut PropertyDescriptor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_PropertyDescriptor_ptr_const_6e225(tmp);
        }
    }
}

impl unique_ptr_ScopedBlockingCall {
    #[inline]
    pub unsafe fn __Cr_dtor_925d5(this: *mut Self) {
        Self::reset_ScopedBlockingCall_ptr(this, std::ptr::null_mut::<ScopedBlockingCall>());
    }

    #[inline]
    pub unsafe fn reset_ScopedBlockingCall_ptr(this: *mut Self, __p: *mut ScopedBlockingCall) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScopedBlockingCall> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScopedBlockingCall_ptr(tmp);
        }
    }
}

impl unique_ptr_CachedData {
    #[inline]
    pub unsafe fn __Cr_dtor_32ff3(this: *mut Self) {
        Self::reset_CachedData_ptr(this, std::ptr::null_mut::<ScriptCompiler_CachedData>());
    }

    #[inline]
    pub unsafe fn reset_CachedData_ptr(this: *mut Self, __p: *mut ScriptCompiler_CachedData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCompiler_CachedData> { _empty: 0, _of: std::marker::PhantomData }
                .call_CachedData_ptr(tmp);
        }
    }
}

impl unique_ptr_ConsumeCodeCacheTask {
    #[inline]
    pub unsafe fn __Cr_dtor_768c3(this: *mut Self) {
        Self::reset_ConsumeCodeCacheTask_ptr(this, std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>());
    }

    #[inline]
    pub unsafe fn reset_ConsumeCodeCacheTask_ptr(this: *mut Self, __p: *mut ScriptCompiler_ConsumeCodeCacheTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCompiler_ConsumeCodeCacheTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ConsumeCodeCacheTask_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalSourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_8fd8c(this: *mut Self) {
        Self::reset_ExternalSourceStream_ptr(this, std::ptr::null_mut::<ScriptCompiler_ExternalSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_ExternalSourceStream_ptr(this: *mut Self, __p: *mut ScriptCompiler_ExternalSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCompiler_ExternalSourceStream> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ExternalSourceStream_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalSourceStreamBase {
    #[inline]
    pub unsafe fn __Cr_dtor_c65b1(this: *mut Self) {
        Self::reset_ExternalSourceStreamBase_ptr(this, std::ptr::null_mut::<ScriptCompiler_ExternalSourceStreamBase>());
    }

    #[inline]
    pub unsafe fn reset_ExternalSourceStreamBase_ptr(
        this: *mut Self,
        __p: *mut ScriptCompiler_ExternalSourceStreamBase,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCompiler_ExternalSourceStreamBase> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ExternalSourceStreamBase_ptr(tmp);
        }
    }
}

impl unique_ptr_FlexibleExternalSourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_dab80(this: *mut Self) {
        Self::reset_FlexibleExternalSourceStream_ptr(
            this,
            std::ptr::null_mut::<ScriptCompiler_FlexibleExternalSourceStream>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FlexibleExternalSourceStream_ptr(
        this: *mut Self,
        __p: *mut ScriptCompiler_FlexibleExternalSourceStream,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCompiler_FlexibleExternalSourceStream> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FlexibleExternalSourceStream_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Impl_92705 {
    #[inline]
    pub unsafe fn __Cr_dtor_64122(this: *mut Self) {
        Self::__Cr_reset_Impl_ptr_e491e(this, std::ptr::null_mut::<WasmModuleCompilation_Impl>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Impl_ptr_e491e(this: *mut Self, __p: *mut WasmModuleCompilation_Impl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmModuleCompilation_Impl> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Impl_ptr_const_a2158(tmp);
        }
    }
}

impl unique_ptr_WasmStreamingImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_54072(this: *mut Self) {
        Self::reset_WasmStreamingImpl_ptr(this, std::ptr::null_mut::<WasmStreaming_WasmStreamingImpl>());
    }

    #[inline]
    pub unsafe fn reset_WasmStreamingImpl_ptr(this: *mut Self, __p: *mut WasmStreaming_WasmStreamingImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmStreaming_WasmStreamingImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmStreamingImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_EmulatedVirtualAddressSubspace {
    #[inline]
    pub unsafe fn __Cr_dtor_af593(this: *mut Self) {
        Self::reset_EmulatedVirtualAddressSubspace_ptr(this, std::ptr::null_mut::<EmulatedVirtualAddressSubspace>());
    }

    #[inline]
    pub unsafe fn reset_EmulatedVirtualAddressSubspace_ptr(this: *mut Self, __p: *mut EmulatedVirtualAddressSubspace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmulatedVirtualAddressSubspace> { _empty: 0, _of: std::marker::PhantomData }
                .call_EmulatedVirtualAddressSubspace_ptr(tmp);
        }
    }
}

impl unique_ptr_Mutex {
    #[inline]
    pub unsafe fn __Cr_dtor_902a4(this: *mut Self) { Self::reset_Mutex_ptr(this, std::ptr::null_mut::<Mutex>()); }

    #[inline]
    pub unsafe fn reset_Mutex_ptr(this: *mut Self, __p: *mut Mutex) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Mutex> { _empty: 0, _of: std::marker::PhantomData }.call_Mutex_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn __Cr_dtor_5ac86(this: *mut Self) {
        Self::reset_MemoryMappedFile_ptr(this, std::ptr::null_mut::<OS_MemoryMappedFile>());
    }

    #[inline]
    pub unsafe fn reset_MemoryMappedFile_ptr(this: *mut Self, __p: *mut OS_MemoryMappedFile) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OS_MemoryMappedFile> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryMappedFile_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_PageAllocator_59bc4 {
    #[inline]
    pub unsafe fn __Cr_dtor_d7459(this: *mut Self) {
        Self::__Cr_reset_PageAllocator_ptr_22e30(
            this,
            std::ptr::null_mut::<crate::src::base::page_allocator::PageAllocator>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_PageAllocator_ptr_22e30(
        this: *mut Self,
        __p: *mut crate::src::base::page_allocator::PageAllocator,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::src::base::page_allocator::PageAllocator> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_PageAllocator_ptr_const_5d833(tmp);
        }
    }
}

impl unique_ptr_VirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn __Cr_dtor_22542(this: *mut Self) {
        Self::reset_VirtualAddressSpacePageAllocator_ptr(
            this,
            std::ptr::null_mut::<VirtualAddressSpacePageAllocator>(),
        );
    }

    #[inline]
    pub unsafe fn reset_VirtualAddressSpacePageAllocator_ptr(
        this: *mut Self,
        __p: *mut VirtualAddressSpacePageAllocator,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_VirtualAddressSpacePageAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_RecursionLevel {
    #[inline]
    pub unsafe fn __Cr_dtor_fca85(this: *mut Self) {
        Self::reset_RecursionLevel_ptr(this, std::ptr::null_mut::<RecursionLevel>());
    }

    #[inline]
    pub unsafe fn reset_RecursionLevel_ptr(this: *mut Self, __p: *mut RecursionLevel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RecursionLevel> { _empty: 0, _of: std::marker::PhantomData }
                .call_RecursionLevel_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Platform_6668f {
    #[inline]
    pub unsafe fn __Cr_dtor_bb102(this: *mut Self) {
        Self::__Cr_reset_Platform_ptr_b3958(this, std::ptr::null_mut::<crate::src::bigint::bigint::Platform>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Platform_ptr_b3958(this: *mut Self, __p: *mut crate::src::bigint::bigint::Platform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::src::bigint::bigint::Platform> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_Platform_ptr_const_24b86(tmp);
        }
    }
}

impl unique_ptr_Storage {
    #[inline]
    pub unsafe fn __Cr_dtor_f9e16(this: *mut Self) { Self::reset_Storage_ptr(this, std::ptr::null_mut::<Storage>()); }

    #[inline]
    pub unsafe fn reset_Storage_ptr(this: *mut Self, __p: *mut Storage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Storage> { _empty: 0, _of: std::marker::PhantomData }.call_Storage_ptr(tmp);
        }
    }
}

impl unique_ptr_PropertyIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_e0e57(this: *mut Self) {
        Self::reset_PropertyIterator_ptr(this, std::ptr::null_mut::<PropertyIterator>());
    }

    #[inline]
    pub unsafe fn reset_PropertyIterator_ptr(this: *mut Self, __p: *mut PropertyIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PropertyIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_PropertyIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_StackTraceIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_0453e(this: *mut Self) {
        Self::reset_StackTraceIterator_ptr(this, std::ptr::null_mut::<StackTraceIterator>());
    }

    #[inline]
    pub unsafe fn reset_StackTraceIterator_ptr(this: *mut Self, __p: *mut StackTraceIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StackTraceIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackTraceIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncCompilationResolver {
    #[inline]
    pub unsafe fn __Cr_dtor_d67ea(this: *mut Self) {
        Self::reset_AsyncCompilationResolver_ptr(this, std::ptr::null_mut::<AsyncCompilationResolver>());
    }

    #[inline]
    pub unsafe fn reset_AsyncCompilationResolver_ptr(this: *mut Self, __p: *mut AsyncCompilationResolver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncCompilationResolver_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncGC {
    #[inline]
    pub unsafe fn __Cr_dtor_902b4(this: *mut Self) { Self::reset_AsyncGC_ptr(this, std::ptr::null_mut::<AsyncGC>()); }

    #[inline]
    pub unsafe fn reset_AsyncGC_ptr(this: *mut Self, __p: *mut AsyncGC) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncGC> { _empty: 0, _of: std::marker::PhantomData }.call_AsyncGC_ptr(tmp);
        }
    }
}

impl unique_ptr_7cfa {
    #[inline]
    pub unsafe fn __Cr_dtor_ed39c(this: *mut Self) {
        Self::reset_BackgroundCollectionInterruptTask_ptr(
            this,
            std::ptr::null_mut::<BackgroundCollectionInterruptTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_BackgroundCollectionInterruptTask_ptr(
        this: *mut Self,
        __p: *mut BackgroundCollectionInterruptTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackgroundCollectionInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_BackgroundCollectionInterruptTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelableFuncTask {
    #[inline]
    pub unsafe fn __Cr_dtor_99798(this: *mut Self) {
        Self::reset_CancelableFuncTask_ptr(this, std::ptr::null_mut::<CancelableFuncTask>());
    }

    #[inline]
    pub unsafe fn reset_CancelableFuncTask_ptr(this: *mut Self, __p: *mut CancelableFuncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CancelableFuncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CancelableFuncTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelableIdleFuncTask {
    #[inline]
    pub unsafe fn __Cr_dtor_fbcc2(this: *mut Self) {
        Self::reset_CancelableIdleFuncTask_ptr(this, std::ptr::null_mut::<CancelableIdleFuncTask>());
    }

    #[inline]
    pub unsafe fn reset_CancelableIdleFuncTask_ptr(this: *mut Self, __p: *mut CancelableIdleFuncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CancelableIdleFuncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CancelableIdleFuncTask_ptr(tmp);
        }
    }
}

impl unique_ptr_7f59 {
    #[inline]
    pub unsafe fn __Cr_dtor_cfff6(this: *mut Self) {
        Self::reset_CollectCustomSpaceStatisticsAtLastGCTask_ptr(
            this,
            std::ptr::null_mut::<CollectCustomSpaceStatisticsAtLastGCTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CollectCustomSpaceStatisticsAtLastGCTask_ptr(
        this: *mut Self,
        __p: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CollectCustomSpaceStatisticsAtLastGCTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CollectCustomSpaceStatisticsAtLastGCTask_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugWasmScopeIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_2b71c(this: *mut Self) {
        Self::reset_DebugWasmScopeIterator_ptr(this, std::ptr::null_mut::<DebugWasmScopeIterator>());
    }

    #[inline]
    pub unsafe fn reset_DebugWasmScopeIterator_ptr(this: *mut Self, __p: *mut DebugWasmScopeIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugWasmScopeIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugWasmScopeIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_DefaultAssemblerBuffer {
    #[inline]
    pub unsafe fn __Cr_dtor_3dd8f(this: *mut Self) {
        Self::reset_DefaultAssemblerBuffer_ptr(this, std::ptr::null_mut::<DefaultAssemblerBuffer>());
    }

    #[inline]
    pub unsafe fn reset_DefaultAssemblerBuffer_ptr(this: *mut Self, __p: *mut DefaultAssemblerBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DefaultAssemblerBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_DefaultAssemblerBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalAssemblerBufferImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_20215(this: *mut Self) {
        Self::reset_ExternalAssemblerBufferImpl_ptr(this, std::ptr::null_mut::<ExternalAssemblerBufferImpl>());
    }

    #[inline]
    pub unsafe fn reset_ExternalAssemblerBufferImpl_ptr(this: *mut Self, __p: *mut ExternalAssemblerBufferImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternalAssemblerBufferImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalAssemblerBufferImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_ICU4CPluralRulesBackend {
    #[inline]
    pub unsafe fn __Cr_dtor_e2c11(this: *mut Self) {
        Self::reset_ICU4CPluralRulesBackend_ptr(this, std::ptr::null_mut::<ICU4CPluralRulesBackend>());
    }

    #[inline]
    pub unsafe fn reset_ICU4CPluralRulesBackend_ptr(this: *mut Self, __p: *mut ICU4CPluralRulesBackend) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ICU4CPluralRulesBackend> { _empty: 0, _of: std::marker::PhantomData }
                .call_ICU4CPluralRulesBackend_ptr(tmp);
        }
    }
}

impl unique_ptr_InstantiateBytesResultResolver {
    #[inline]
    pub unsafe fn __Cr_dtor_d804e(this: *mut Self) {
        Self::reset_InstantiateBytesResultResolver_ptr(this, std::ptr::null_mut::<InstantiateBytesResultResolver>());
    }

    #[inline]
    pub unsafe fn reset_InstantiateBytesResultResolver_ptr(this: *mut Self, __p: *mut InstantiateBytesResultResolver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InstantiateBytesResultResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_InstantiateBytesResultResolver_ptr(tmp);
        }
    }
}

impl unique_ptr_JsonTraceValue {
    #[inline]
    pub unsafe fn __Cr_dtor_4be43(this: *mut Self) {
        Self::reset_JsonTraceValue_ptr(this, std::ptr::null_mut::<JsonTraceValue>());
    }

    #[inline]
    pub unsafe fn reset_JsonTraceValue_ptr(this: *mut Self, __p: *mut JsonTraceValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JsonTraceValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_JsonTraceValue_ptr(tmp);
        }
    }
}

impl unique_ptr_MoveListenerImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_8a67a(this: *mut Self) {
        Self::reset_MoveListenerImpl_ptr(this, std::ptr::null_mut::<MoveListenerImpl>());
    }

    #[inline]
    pub unsafe fn reset_MoveListenerImpl_ptr(this: *mut Self, __p: *mut MoveListenerImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MoveListenerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_MoveListenerImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_ParallelClearingJob {
    #[inline]
    pub unsafe fn __Cr_dtor_1c881(this: *mut Self) {
        Self::reset_ParallelClearingJob_ptr(this, std::ptr::null_mut::<ParallelClearingJob>());
    }

    #[inline]
    pub unsafe fn reset_ParallelClearingJob_ptr(this: *mut Self, __p: *mut ParallelClearingJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParallelClearingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParallelClearingJob_ptr(tmp);
        }
    }
}

impl unique_ptr_ParallelItem {
    #[inline]
    pub unsafe fn __Cr_dtor_c67f6(this: *mut Self) {
        Self::reset_ParallelItem_ptr(this, std::ptr::null_mut::<ParallelItem>());
    }

    #[inline]
    pub unsafe fn reset_ParallelItem_ptr(this: *mut Self, __p: *mut ParallelItem) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParallelItem> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParallelItem_ptr(tmp);
        }
    }
}

impl unique_ptr_RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn __Cr_dtor_96abe(this: *mut Self) {
        Self::reset_RememberedSetUpdatingItem_ptr(this, std::ptr::null_mut::<RememberedSetUpdatingItem>());
    }

    #[inline]
    pub unsafe fn reset_RememberedSetUpdatingItem_ptr(this: *mut Self, __p: *mut RememberedSetUpdatingItem) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RememberedSetUpdatingItem> { _empty: 0, _of: std::marker::PhantomData }
                .call_RememberedSetUpdatingItem_ptr(tmp);
        }
    }
}

impl unique_ptr_RunInterruptsTask {
    #[inline]
    pub unsafe fn __Cr_dtor_71802(this: *mut Self) {
        Self::reset_RunInterruptsTask_ptr(this, std::ptr::null_mut::<RunInterruptsTask>());
    }

    #[inline]
    pub unsafe fn reset_RunInterruptsTask_ptr(this: *mut Self, __p: *mut RunInterruptsTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunInterruptsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_RunInterruptsTask_ptr(tmp);
        }
    }
}

impl unique_ptr_SourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_8a5f1(this: *mut Self) {
        Self::reset_SourceStream_ptr(this, std::ptr::null_mut::<StressBackgroundCompileThread_SourceStream>());
    }

    #[inline]
    pub unsafe fn reset_SourceStream_ptr(this: *mut Self, __p: *mut StressBackgroundCompileThread_SourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StressBackgroundCompileThread_SourceStream> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SourceStream_ptr(tmp);
        }
    }
}

impl unique_ptr_14e5 {
    #[inline]
    pub unsafe fn __Cr_dtor_fcb6e(this: *mut Self) {
        Self::reset_SweepingOnMutatorThreadForGlobalHandlesObserver_ptr(
            this,
            std::ptr::null_mut::<SweepingOnMutatorThreadForGlobalHandlesObserver>(),
        );
    }

    #[inline]
    pub unsafe fn reset_SweepingOnMutatorThreadForGlobalHandlesObserver_ptr(
        this: *mut Self,
        __p: *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SweepingOnMutatorThreadForGlobalHandlesObserver> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SweepingOnMutatorThreadForGlobalHandlesObserver_ptr(tmp);
        }
    }
}

impl unique_ptr_UnifiedHeapVerificationVisitor {
    #[inline]
    pub unsafe fn __Cr_dtor_27d1a(this: *mut Self) {
        Self::reset_UnifiedHeapVerificationVisitor_ptr(this, std::ptr::null_mut::<UnifiedHeapVerificationVisitor>());
    }

    #[inline]
    pub unsafe fn reset_UnifiedHeapVerificationVisitor_ptr(this: *mut Self, __p: *mut UnifiedHeapVerificationVisitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnifiedHeapVerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnifiedHeapVerificationVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_ActivateMemoryReducerTask {
    #[inline]
    pub unsafe fn __Cr_dtor_2df17(this: *mut Self) {
        Self::reset_ActivateMemoryReducerTask_ptr(this, std::ptr::null_mut::<ActivateMemoryReducerTask>());
    }

    #[inline]
    pub unsafe fn reset_ActivateMemoryReducerTask_ptr(this: *mut Self, __p: *mut ActivateMemoryReducerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ActivateMemoryReducerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ActivateMemoryReducerTask_ptr(tmp);
        }
    }
}

impl unique_ptr_AlignedCachedData {
    #[inline]
    pub unsafe fn __Cr_dtor_ee798(this: *mut Self) {
        Self::reset_AlignedCachedData_ptr(this, std::ptr::null_mut::<AlignedCachedData>());
    }

    #[inline]
    pub unsafe fn reset_AlignedCachedData_ptr(this: *mut Self, __p: *mut AlignedCachedData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AlignedCachedData> { _empty: 0, _of: std::marker::PhantomData }
                .call_AlignedCachedData_ptr(tmp);
        }
    }
}

impl unique_ptr_AllocationObserver {
    #[inline]
    pub unsafe fn __Cr_dtor_2dc9b(this: *mut Self) {
        Self::reset_AllocationObserver_ptr(this, std::ptr::null_mut::<AllocationObserver>());
    }

    #[inline]
    pub unsafe fn reset_AllocationObserver_ptr(this: *mut Self, __p: *mut AllocationObserver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AllocationObserver> { _empty: 0, _of: std::marker::PhantomData }
                .call_AllocationObserver_ptr(tmp);
        }
    }
}

impl unique_ptr_AllocationTracker {
    #[inline]
    pub unsafe fn __Cr_dtor_f6df9(this: *mut Self) {
        Self::reset_AllocationTracker_ptr(this, std::ptr::null_mut::<AllocationTracker>());
    }

    #[inline]
    pub unsafe fn reset_AllocationTracker_ptr(this: *mut Self, __p: *mut AllocationTracker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AllocationTracker> { _empty: 0, _of: std::marker::PhantomData }
                .call_AllocationTracker_ptr(tmp);
        }
    }
}

impl unique_ptr_AllocatorPolicy {
    #[inline]
    pub unsafe fn __Cr_dtor_158c7(this: *mut Self) {
        Self::reset_AllocatorPolicy_ptr(this, std::ptr::null_mut::<AllocatorPolicy>());
    }

    #[inline]
    pub unsafe fn reset_AllocatorPolicy_ptr(this: *mut Self, __p: *mut AllocatorPolicy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AllocatorPolicy> { _empty: 0, _of: std::marker::PhantomData }
                .call_AllocatorPolicy_ptr(tmp);
        }
    }
}

impl unique_ptr_ArrayBufferSweeper {
    #[inline]
    pub unsafe fn __Cr_dtor_dc7b7(this: *mut Self) {
        Self::reset_ArrayBufferSweeper_ptr(this, std::ptr::null_mut::<ArrayBufferSweeper>());
    }

    #[inline]
    pub unsafe fn reset_ArrayBufferSweeper_ptr(this: *mut Self, __p: *mut ArrayBufferSweeper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ArrayBufferSweeper> { _empty: 0, _of: std::marker::PhantomData }
                .call_ArrayBufferSweeper_ptr(tmp);
        }
    }
}

impl unique_ptr_SweepingJob {
    #[inline]
    pub unsafe fn __Cr_dtor_cca1b(this: *mut Self) {
        Self::reset_SweepingJob_ptr(this, std::ptr::null_mut::<ArrayBufferSweeper_SweepingState_SweepingJob>());
    }

    #[inline]
    pub unsafe fn reset_SweepingJob_ptr(this: *mut Self, __p: *mut ArrayBufferSweeper_SweepingState_SweepingJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ArrayBufferSweeper_SweepingState_SweepingJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SweepingJob_ptr(tmp);
        }
    }
}

impl unique_ptr_AstValueFactory {
    #[inline]
    pub unsafe fn __Cr_dtor_085bc(this: *mut Self) {
        Self::reset_AstValueFactory_ptr(this, std::ptr::null_mut::<AstValueFactory>());
    }

    #[inline]
    pub unsafe fn reset_AstValueFactory_ptr(this: *mut Self, __p: *mut AstValueFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AstValueFactory> { _empty: 0, _of: std::marker::PhantomData }
                .call_AstValueFactory_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncWaiterTimeoutTask {
    #[inline]
    pub unsafe fn __Cr_dtor_959a0(this: *mut Self) {
        Self::reset_AsyncWaiterTimeoutTask_ptr(this, std::ptr::null_mut::<AsyncWaiterTimeoutTask>());
    }

    #[inline]
    pub unsafe fn reset_AsyncWaiterTimeoutTask_ptr(this: *mut Self, __p: *mut AsyncWaiterTimeoutTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncWaiterTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncWaiterTimeoutTask_ptr(tmp);
        }
    }
}

impl unique_ptr_BackgroundDeserializeTask {
    #[inline]
    pub unsafe fn __Cr_dtor_905f8(this: *mut Self) {
        Self::reset_BackgroundDeserializeTask_ptr(this, std::ptr::null_mut::<BackgroundDeserializeTask>());
    }

    #[inline]
    pub unsafe fn reset_BackgroundDeserializeTask_ptr(this: *mut Self, __p: *mut BackgroundDeserializeTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackgroundDeserializeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_BackgroundDeserializeTask_ptr(tmp);
        }
    }
}

impl unique_ptr_BasicBlockProfilerData {
    #[inline]
    pub unsafe fn __Cr_dtor_d8a0d(this: *mut Self) {
        Self::reset_BasicBlockProfilerData_ptr(this, std::ptr::null_mut::<BasicBlockProfilerData>());
    }

    #[inline]
    pub unsafe fn reset_BasicBlockProfilerData_ptr(this: *mut Self, __p: *mut BasicBlockProfilerData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BasicBlockProfilerData> { _empty: 0, _of: std::marker::PhantomData }
                .call_BasicBlockProfilerData_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelableIdleTask {
    #[inline]
    pub unsafe fn __Cr_dtor_f7563(this: *mut Self) {
        Self::reset_CancelableIdleTask_ptr(this, std::ptr::null_mut::<CancelableIdleTask>());
    }

    #[inline]
    pub unsafe fn reset_CancelableIdleTask_ptr(this: *mut Self, __p: *mut CancelableIdleTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CancelableIdleTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CancelableIdleTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelableTask {
    #[inline]
    pub unsafe fn __Cr_dtor_e3bfd(this: *mut Self) {
        Self::reset_CancelableTask_ptr(this, std::ptr::null_mut::<CancelableTask>());
    }

    #[inline]
    pub unsafe fn reset_CancelableTask_ptr(this: *mut Self, __p: *mut CancelableTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CancelableTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CancelableTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelableTaskManager {
    #[inline]
    pub unsafe fn __Cr_dtor_e45e4(this: *mut Self) {
        Self::reset_CancelableTaskManager_ptr(this, std::ptr::null_mut::<CancelableTaskManager>());
    }

    #[inline]
    pub unsafe fn reset_CancelableTaskManager_ptr(this: *mut Self, __p: *mut CancelableTaskManager) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CancelableTaskManager> { _empty: 0, _of: std::marker::PhantomData }
                .call_CancelableTaskManager_ptr(tmp);
        }
    }
}

impl unique_ptr_RareData {
    #[inline]
    pub unsafe fn __Cr_dtor_8f166(this: *mut Self) {
        Self::reset_RareData_ptr(this, std::ptr::null_mut::<CodeEntry_RareData>());
    }

    #[inline]
    pub unsafe fn reset_RareData_ptr(this: *mut Self, __p: *mut CodeEntry_RareData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeEntry_RareData> { _empty: 0, _of: std::marker::PhantomData }
                .call_RareData_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_16cfc(this: *mut Self) {
        Self::reset_CodeLargeObjectSpace_ptr(this, std::ptr::null_mut::<CodeLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_CodeLargeObjectSpace_ptr(this: *mut Self, __p: *mut CodeLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeRange {
    #[inline]
    pub unsafe fn __Cr_dtor_1b033(this: *mut Self) {
        Self::reset_CodeRange_ptr(this, std::ptr::null_mut::<CodeRange>());
    }

    #[inline]
    pub unsafe fn reset_CodeRange_ptr(this: *mut Self, __p: *mut CodeRange) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeRange> { _empty: 0, _of: std::marker::PhantomData }.call_CodeRange_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_61d23(this: *mut Self) {
        Self::reset_CodeSpace_ptr(this, std::ptr::null_mut::<CodeSpace>());
    }

    #[inline]
    pub unsafe fn reset_CodeSpace_ptr(this: *mut Self, __p: *mut CodeSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeSpace> { _empty: 0, _of: std::marker::PhantomData }.call_CodeSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeTracer {
    #[inline]
    pub unsafe fn __Cr_dtor_0bf77(this: *mut Self) {
        Self::reset_CodeTracer_ptr(this, std::ptr::null_mut::<CodeTracer>());
    }

    #[inline]
    pub unsafe fn reset_CodeTracer_ptr(this: *mut Self, __p: *mut CodeTracer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeTracer> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeTracer_ptr(tmp);
        }
    }
}

impl unique_ptr_CollectionBarrier {
    #[inline]
    pub unsafe fn __Cr_dtor_dafc7(this: *mut Self) {
        Self::reset_CollectionBarrier_ptr(this, std::ptr::null_mut::<CollectionBarrier>());
    }

    #[inline]
    pub unsafe fn reset_CollectionBarrier_ptr(this: *mut Self, __p: *mut CollectionBarrier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CollectionBarrier> { _empty: 0, _of: std::marker::PhantomData }
                .call_CollectionBarrier_ptr(tmp);
        }
    }
}

impl unique_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn __Cr_dtor_0062f(this: *mut Self) {
        Self::reset_CompilationStatistics_ptr(this, std::ptr::null_mut::<CompilationStatistics>());
    }

    #[inline]
    pub unsafe fn reset_CompilationStatistics_ptr(this: *mut Self, __p: *mut CompilationStatistics) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompilationStatistics> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompilationStatistics_ptr(tmp);
        }
    }
}

impl unique_ptr_ConcurrentMarking {
    #[inline]
    pub unsafe fn __Cr_dtor_b8f81(this: *mut Self) {
        Self::reset_ConcurrentMarking_ptr(this, std::ptr::null_mut::<ConcurrentMarking>());
    }

    #[inline]
    pub unsafe fn reset_ConcurrentMarking_ptr(this: *mut Self, __p: *mut ConcurrentMarking) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarking> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConcurrentMarking_ptr(tmp);
        }
    }
}

impl unique_ptr_JobTaskMajor {
    #[inline]
    pub unsafe fn __Cr_dtor_2c9f8(this: *mut Self) {
        Self::reset_JobTaskMajor_ptr(this, std::ptr::null_mut::<ConcurrentMarking_JobTaskMajor>());
    }

    #[inline]
    pub unsafe fn reset_JobTaskMajor_ptr(this: *mut Self, __p: *mut ConcurrentMarking_JobTaskMajor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarking_JobTaskMajor> { _empty: 0, _of: std::marker::PhantomData }
                .call_JobTaskMajor_ptr(tmp);
        }
    }
}

impl unique_ptr_JobTaskMinor {
    #[inline]
    pub unsafe fn __Cr_dtor_b2a2c(this: *mut Self) {
        Self::reset_JobTaskMinor_ptr(this, std::ptr::null_mut::<ConcurrentMarking_JobTaskMinor>());
    }

    #[inline]
    pub unsafe fn reset_JobTaskMinor_ptr(this: *mut Self, __p: *mut ConcurrentMarking_JobTaskMinor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarking_JobTaskMinor> { _empty: 0, _of: std::marker::PhantomData }
                .call_JobTaskMinor_ptr(tmp);
        }
    }
}

impl unique_ptr_TaskState {
    #[inline]
    pub unsafe fn __Cr_dtor_e158d(this: *mut Self) {
        Self::reset_TaskState_ptr(this, std::ptr::null_mut::<ConcurrentMarking_TaskState>());
    }

    #[inline]
    pub unsafe fn reset_TaskState_ptr(this: *mut Self, __p: *mut ConcurrentMarking_TaskState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentMarking_TaskState> { _empty: 0, _of: std::marker::PhantomData }
                .call_TaskState_ptr(tmp);
        }
    }
}

impl unique_ptr_52c8 {
    #[inline]
    pub unsafe fn __Cr_dtor_93201(this: *mut Self) {
        Self::reset_ConcurrentUnifiedHeapMarkingVisitor_ptr(
            this,
            std::ptr::null_mut::<ConcurrentUnifiedHeapMarkingVisitor>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ConcurrentUnifiedHeapMarkingVisitor_ptr(
        this: *mut Self,
        __p: *mut ConcurrentUnifiedHeapMarkingVisitor,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentUnifiedHeapMarkingVisitor> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ConcurrentUnifiedHeapMarkingVisitor_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CppHeap_84e1f {
    #[inline]
    pub unsafe fn __Cr_dtor_89a94(this: *mut Self) {
        Self::__Cr_reset_CppHeap_ptr_4337b(this, std::ptr::null_mut::<crate::src::heap::cppgc_js::cpp_heap::CppHeap>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_CppHeap_ptr_4337b(
        this: *mut Self,
        __p: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::src::heap::cppgc_js::cpp_heap::CppHeap> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_CppHeap_ptr_const_d2aa5(tmp);
        }
    }
}

impl unique_ptr_MetricRecorderAdapter {
    #[inline]
    pub unsafe fn __Cr_dtor_a6e6d(this: *mut Self) {
        Self::reset_MetricRecorderAdapter_ptr(this, std::ptr::null_mut::<CppHeap_MetricRecorderAdapter>());
    }

    #[inline]
    pub unsafe fn reset_MetricRecorderAdapter_ptr(this: *mut Self, __p: *mut CppHeap_MetricRecorderAdapter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CppHeap_MetricRecorderAdapter> { _empty: 0, _of: std::marker::PhantomData }
                .call_MetricRecorderAdapter_ptr(tmp);
        }
    }
}

impl unique_ptr_CppMarkingState {
    #[inline]
    pub unsafe fn __Cr_dtor_0a9bb(this: *mut Self) {
        Self::reset_CppMarkingState_ptr(this, std::ptr::null_mut::<CppMarkingState>());
    }

    #[inline]
    pub unsafe fn reset_CppMarkingState_ptr(this: *mut Self, __p: *mut CppMarkingState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CppMarkingState> { _empty: 0, _of: std::marker::PhantomData }
                .call_CppMarkingState_ptr(tmp);
        }
    }
}

impl unique_ptr_CpuProfileMaxSamplesCallbackTask {
    #[inline]
    pub unsafe fn __Cr_dtor_e73b4(this: *mut Self) {
        Self::reset_CpuProfileMaxSamplesCallbackTask_ptr(
            this,
            std::ptr::null_mut::<CpuProfileMaxSamplesCallbackTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CpuProfileMaxSamplesCallbackTask_ptr(
        this: *mut Self,
        __p: *mut CpuProfileMaxSamplesCallbackTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CpuProfileMaxSamplesCallbackTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CpuProfileMaxSamplesCallbackTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CpuProfiler {
    #[inline]
    pub unsafe fn __Cr_dtor_cff89(this: *mut Self) {
        Self::reset_CpuProfiler_ptr(this, std::ptr::null_mut::<CpuProfiler>());
    }

    #[inline]
    pub unsafe fn reset_CpuProfiler_ptr(this: *mut Self, __p: *mut CpuProfiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CpuProfiler> { _empty: 0, _of: std::marker::PhantomData }
                .call_CpuProfiler_ptr(tmp);
        }
    }
}

impl unique_ptr_CpuProfilesCollection {
    #[inline]
    pub unsafe fn __Cr_dtor_d7c8e(this: *mut Self) {
        Self::reset_CpuProfilesCollection_ptr(this, std::ptr::null_mut::<CpuProfilesCollection>());
    }

    #[inline]
    pub unsafe fn reset_CpuProfilesCollection_ptr(this: *mut Self, __p: *mut CpuProfilesCollection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CpuProfilesCollection> { _empty: 0, _of: std::marker::PhantomData }
                .call_CpuProfilesCollection_ptr(tmp);
        }
    }
}

impl unique_ptr_CpuTraceMarkExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_26e92(this: *mut Self) {
        Self::reset_CpuTraceMarkExtension_ptr(this, std::ptr::null_mut::<CpuTraceMarkExtension>());
    }

    #[inline]
    pub unsafe fn reset_CpuTraceMarkExtension_ptr(this: *mut Self, __p: *mut CpuTraceMarkExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CpuTraceMarkExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_CpuTraceMarkExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_TemporaryObjectsTracker {
    #[inline]
    pub unsafe fn __Cr_dtor_0da6e(this: *mut Self) {
        Self::reset_TemporaryObjectsTracker_ptr(this, std::ptr::null_mut::<Debug_TemporaryObjectsTracker>());
    }

    #[inline]
    pub unsafe fn reset_TemporaryObjectsTracker_ptr(this: *mut Self, __p: *mut Debug_TemporaryObjectsTracker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Debug_TemporaryObjectsTracker> { _empty: 0, _of: std::marker::PhantomData }
                .call_TemporaryObjectsTracker_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugPropertyIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_23c9a(this: *mut Self) {
        Self::reset_DebugPropertyIterator_ptr(this, std::ptr::null_mut::<DebugPropertyIterator>());
    }

    #[inline]
    pub unsafe fn reset_DebugPropertyIterator_ptr(this: *mut Self, __p: *mut DebugPropertyIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugPropertyIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugPropertyIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugScopeIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_39fcb(this: *mut Self) {
        Self::reset_DebugScopeIterator_ptr(this, std::ptr::null_mut::<DebugScopeIterator>());
    }

    #[inline]
    pub unsafe fn reset_DebugScopeIterator_ptr(this: *mut Self, __p: *mut DebugScopeIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugScopeIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugScopeIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_DeoptimizedFrameInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_bed9e(this: *mut Self) {
        Self::reset_DeoptimizedFrameInfo_ptr(this, std::ptr::null_mut::<DeoptimizedFrameInfo>());
    }

    #[inline]
    pub unsafe fn reset_DeoptimizedFrameInfo_ptr(this: *mut Self, __p: *mut DeoptimizedFrameInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeoptimizedFrameInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeoptimizedFrameInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_DisableBreak {
    #[inline]
    pub unsafe fn __Cr_dtor_d67dc(this: *mut Self) {
        Self::reset_DisableBreak_ptr(this, std::ptr::null_mut::<DisableBreak>());
    }

    #[inline]
    pub unsafe fn reset_DisableBreak_ptr(this: *mut Self, __p: *mut DisableBreak) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DisableBreak> { _empty: 0, _of: std::marker::PhantomData }
                .call_DisableBreak_ptr(tmp);
        }
    }
}

impl unique_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn __Cr_dtor_e9fe0(this: *mut Self) {
        Self::reset_DisplayNamesInternal_ptr(this, std::ptr::null_mut::<DisplayNamesInternal>());
    }

    #[inline]
    pub unsafe fn reset_DisplayNamesInternal_ptr(this: *mut Self, __p: *mut DisplayNamesInternal) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DisplayNamesInternal> { _empty: 0, _of: std::marker::PhantomData }
                .call_DisplayNamesInternal_ptr(tmp);
        }
    }
}

impl unique_ptr_EmbedderState {
    #[inline]
    pub unsafe fn __Cr_dtor_5ff21(this: *mut Self) {
        Self::reset_EmbedderState_ptr(this, std::ptr::null_mut::<EmbedderState>());
    }

    #[inline]
    pub unsafe fn reset_EmbedderState_ptr(this: *mut Self, __p: *mut EmbedderState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderState> { _empty: 0, _of: std::marker::PhantomData }
                .call_EmbedderState_ptr(tmp);
        }
    }
}

impl unique_ptr_EphemeronRememberedSet {
    #[inline]
    pub unsafe fn __Cr_dtor_e0889(this: *mut Self) {
        Self::reset_EphemeronRememberedSet_ptr(this, std::ptr::null_mut::<EphemeronRememberedSet>());
    }

    #[inline]
    pub unsafe fn reset_EphemeronRememberedSet_ptr(this: *mut Self, __p: *mut EphemeronRememberedSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EphemeronRememberedSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_EphemeronRememberedSet_ptr(tmp);
        }
    }
}

impl unique_ptr_Evacuator {
    #[inline]
    pub unsafe fn __Cr_dtor_c6134(this: *mut Self) {
        Self::reset_Evacuator_ptr(this, std::ptr::null_mut::<Evacuator>());
    }

    #[inline]
    pub unsafe fn reset_Evacuator_ptr(this: *mut Self, __p: *mut Evacuator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Evacuator> { _empty: 0, _of: std::marker::PhantomData }.call_Evacuator_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalizeStringExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_0cf9f(this: *mut Self) {
        Self::reset_ExternalizeStringExtension_ptr(this, std::ptr::null_mut::<ExternalizeStringExtension>());
    }

    #[inline]
    pub unsafe fn reset_ExternalizeStringExtension_ptr(this: *mut Self, __p: *mut ExternalizeStringExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternalizeStringExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalizeStringExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_FinalizationRegistryCleanupTask {
    #[inline]
    pub unsafe fn __Cr_dtor_9d41f(this: *mut Self) {
        Self::reset_FinalizationRegistryCleanupTask_ptr(this, std::ptr::null_mut::<FinalizationRegistryCleanupTask>());
    }

    #[inline]
    pub unsafe fn reset_FinalizationRegistryCleanupTask_ptr(
        this: *mut Self,
        __p: *mut FinalizationRegistryCleanupTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FinalizationRegistryCleanupTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_FinalizationRegistryCleanupTask_ptr(tmp);
        }
    }
}

impl unique_ptr_FrameInspector {
    #[inline]
    pub unsafe fn __Cr_dtor_47d80(this: *mut Self) {
        Self::reset_FrameInspector_ptr(this, std::ptr::null_mut::<FrameInspector>());
    }

    #[inline]
    pub unsafe fn reset_FrameInspector_ptr(this: *mut Self, __p: *mut FrameInspector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FrameInspector> { _empty: 0, _of: std::marker::PhantomData }
                .call_FrameInspector_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncState {
    #[inline]
    pub unsafe fn __Cr_dtor_079ba(this: *mut Self) {
        Self::reset_AsyncState_ptr(this, std::ptr::null_mut::<FutexWaitListNode_AsyncState>());
    }

    #[inline]
    pub unsafe fn reset_AsyncState_ptr(this: *mut Self, __p: *mut FutexWaitListNode_AsyncState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FutexWaitListNode_AsyncState> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncState_ptr(tmp);
        }
    }
}

impl unique_ptr_GCExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_27842(this: *mut Self) {
        Self::reset_GCExtension_ptr(this, std::ptr::null_mut::<GCExtension>());
    }

    #[inline]
    pub unsafe fn reset_GCExtension_ptr(this: *mut Self, __p: *mut GCExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GCExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_GCExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_GCTracer {
    #[inline]
    pub unsafe fn __Cr_dtor_0faf8(this: *mut Self) { Self::reset_GCTracer_ptr(this, std::ptr::null_mut::<GCTracer>()); }

    #[inline]
    pub unsafe fn reset_GCTracer_ptr(this: *mut Self, __p: *mut GCTracer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GCTracer> { _empty: 0, _of: std::marker::PhantomData }.call_GCTracer_ptr(tmp);
        }
    }
}

impl unique_ptr_NodeSpace_Node {
    #[inline]
    pub unsafe fn __Cr_dtor_fd4d2(this: *mut Self) {
        Self::reset_NodeSpace_Node_ptr(this, std::ptr::null_mut::<GlobalHandles_NodeSpace_Node>());
    }

    #[inline]
    pub unsafe fn reset_NodeSpace_Node_ptr(this: *mut Self, __p: *mut GlobalHandles_NodeSpace_Node) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GlobalHandles_NodeSpace_Node> { _empty: 0, _of: std::marker::PhantomData }
                .call_NodeSpace_Node_ptr(tmp);
        }
    }
}

impl unique_ptr_GlobalSafepointInterruptTask {
    #[inline]
    pub unsafe fn __Cr_dtor_21921(this: *mut Self) {
        Self::reset_GlobalSafepointInterruptTask_ptr(this, std::ptr::null_mut::<GlobalSafepointInterruptTask>());
    }

    #[inline]
    pub unsafe fn reset_GlobalSafepointInterruptTask_ptr(this: *mut Self, __p: *mut GlobalSafepointInterruptTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GlobalSafepointInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_GlobalSafepointInterruptTask_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapEntriesAllocator {
    #[inline]
    pub unsafe fn __Cr_dtor_dd477(this: *mut Self) {
        Self::reset_HeapEntriesAllocator_ptr(this, std::ptr::null_mut::<HeapEntriesAllocator>());
    }

    #[inline]
    pub unsafe fn reset_HeapEntriesAllocator_ptr(this: *mut Self, __p: *mut HeapEntriesAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapEntriesAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapEntriesAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapObjectsMap {
    #[inline]
    pub unsafe fn __Cr_dtor_a7f81(this: *mut Self) {
        Self::reset_HeapObjectsMap_ptr(this, std::ptr::null_mut::<HeapObjectsMap>());
    }

    #[inline]
    pub unsafe fn reset_HeapObjectsMap_ptr(this: *mut Self, __p: *mut HeapObjectsMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapObjectsMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapObjectsMap_ptr(tmp);
        }
    }
}

impl unique_ptr_HeartbeatTask {
    #[inline]
    pub unsafe fn __Cr_dtor_70537(this: *mut Self) {
        Self::reset_HeartbeatTask_ptr(this, std::ptr::null_mut::<HeartbeatTask>());
    }

    #[inline]
    pub unsafe fn reset_HeartbeatTask_ptr(this: *mut Self, __p: *mut HeartbeatTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeartbeatTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeartbeatTask_ptr(tmp);
        }
    }
}

impl unique_ptr_IncrementalMarking {
    #[inline]
    pub unsafe fn __Cr_dtor_21501(this: *mut Self) {
        Self::reset_IncrementalMarking_ptr(this, std::ptr::null_mut::<IncrementalMarking>());
    }

    #[inline]
    pub unsafe fn reset_IncrementalMarking_ptr(this: *mut Self, __p: *mut IncrementalMarking) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IncrementalMarking> { _empty: 0, _of: std::marker::PhantomData }
                .call_IncrementalMarking_ptr(tmp);
        }
    }
}

impl unique_ptr_IncrementalMarkingJob {
    #[inline]
    pub unsafe fn __Cr_dtor_b2cdf(this: *mut Self) {
        Self::reset_IncrementalMarkingJob_ptr(this, std::ptr::null_mut::<IncrementalMarkingJob>());
    }

    #[inline]
    pub unsafe fn reset_IncrementalMarkingJob_ptr(this: *mut Self, __p: *mut IncrementalMarkingJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IncrementalMarkingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_IncrementalMarkingJob_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Task_e9f22 {
    #[inline]
    pub unsafe fn __Cr_dtor_036a4(this: *mut Self) {
        Self::__Cr_reset_Task_ptr_a079e(this, std::ptr::null_mut::<IncrementalMarkingJob_Task>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Task_ptr_a079e(this: *mut Self, __p: *mut IncrementalMarkingJob_Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IncrementalMarkingJob_Task> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Task_ptr_const_1313e(tmp);
        }
    }
}

impl unique_ptr_IsolateSafepoint {
    #[inline]
    pub unsafe fn __Cr_dtor_1f832(this: *mut Self) {
        Self::reset_IsolateSafepoint_ptr(this, std::ptr::null_mut::<IsolateSafepoint>());
    }

    #[inline]
    pub unsafe fn reset_IsolateSafepoint_ptr(this: *mut Self, __p: *mut IsolateSafepoint) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IsolateSafepoint> { _empty: 0, _of: std::marker::PhantomData }
                .call_IsolateSafepoint_ptr(tmp);
        }
    }
}

impl unique_ptr_JumpOptimizationInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_1222d(this: *mut Self) {
        Self::reset_JumpOptimizationInfo_ptr(this, std::ptr::null_mut::<JumpOptimizationInfo>());
    }

    #[inline]
    pub unsafe fn reset_JumpOptimizationInfo_ptr(this: *mut Self, __p: *mut JumpOptimizationInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JumpOptimizationInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_JumpOptimizationInfo_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_JobTask_2c182 {
    #[inline]
    pub unsafe fn __Cr_dtor_d0328(this: *mut Self) {
        Self::__Cr_reset_JobTask_ptr_e0ffd(this, std::ptr::null_mut::<LazyCompileDispatcher_JobTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_JobTask_ptr_e0ffd(this: *mut Self, __p: *mut LazyCompileDispatcher_JobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LazyCompileDispatcher_JobTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_JobTask_ptr_const_64ff5(tmp);
        }
    }
}

impl unique_ptr_LimitBasedMemoryReducer {
    #[inline]
    pub unsafe fn __Cr_dtor_09dc6(this: *mut Self) {
        Self::reset_LimitBasedMemoryReducer_ptr(this, std::ptr::null_mut::<LimitBasedMemoryReducer>());
    }

    #[inline]
    pub unsafe fn reset_LimitBasedMemoryReducer_ptr(this: *mut Self, __p: *mut LimitBasedMemoryReducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LimitBasedMemoryReducer> { _empty: 0, _of: std::marker::PhantomData }
                .call_LimitBasedMemoryReducer_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_TimerTask_95446 {
    #[inline]
    pub unsafe fn __Cr_dtor_81817(this: *mut Self) {
        Self::__Cr_reset_TimerTask_ptr_6711f(this, std::ptr::null_mut::<LimitBasedMemoryReducer_TimerTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_TimerTask_ptr_6711f(this: *mut Self, __p: *mut LimitBasedMemoryReducer_TimerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LimitBasedMemoryReducer_TimerTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_TimerTask_ptr_const_b2554(tmp);
        }
    }
}

impl unique_ptr_LocalHandles {
    #[inline]
    pub unsafe fn __Cr_dtor_efc4d(this: *mut Self) {
        Self::reset_LocalHandles_ptr(this, std::ptr::null_mut::<LocalHandles>());
    }

    #[inline]
    pub unsafe fn reset_LocalHandles_ptr(this: *mut Self, __p: *mut LocalHandles) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LocalHandles> { _empty: 0, _of: std::marker::PhantomData }
                .call_LocalHandles_ptr(tmp);
        }
    }
}

impl unique_ptr_LocalIsolate {
    #[inline]
    pub unsafe fn __Cr_dtor_67d18(this: *mut Self) {
        Self::reset_LocalIsolate_ptr(this, std::ptr::null_mut::<LocalIsolate>());
    }

    #[inline]
    pub unsafe fn reset_LocalIsolate_ptr(this: *mut Self, __p: *mut LocalIsolate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LocalIsolate> { _empty: 0, _of: std::marker::PhantomData }
                .call_LocalIsolate_ptr(tmp);
        }
    }
}

impl unique_ptr_MessageBuilder {
    #[inline]
    pub unsafe fn __Cr_dtor_d5ce7(this: *mut Self) {
        Self::reset_MessageBuilder_ptr(this, std::ptr::null_mut::<LogFile_MessageBuilder>());
    }

    #[inline]
    pub unsafe fn reset_MessageBuilder_ptr(this: *mut Self, __p: *mut LogFile_MessageBuilder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LogFile_MessageBuilder> { _empty: 0, _of: std::marker::PhantomData }
                .call_MessageBuilder_ptr(tmp);
        }
    }
}

impl unique_ptr_MarkCompactCollector {
    #[inline]
    pub unsafe fn __Cr_dtor_ebf05(this: *mut Self) {
        Self::reset_MarkCompactCollector_ptr(this, std::ptr::null_mut::<MarkCompactCollector>());
    }

    #[inline]
    pub unsafe fn reset_MarkCompactCollector_ptr(this: *mut Self, __p: *mut MarkCompactCollector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MarkCompactCollector> { _empty: 0, _of: std::marker::PhantomData }
                .call_MarkCompactCollector_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_MeasureMemoryDelegate_67388 {
    #[inline]
    pub unsafe fn __Cr_dtor_94d0a(this: *mut Self) {
        Self::__Cr_reset_MeasureMemoryDelegate_ptr_1e54c(
            this,
            std::ptr::null_mut::<crate::src::heap::memory_measurement::MeasureMemoryDelegate>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_MeasureMemoryDelegate_ptr_1e54c(
        this: *mut Self,
        __p: *mut crate::src::heap::memory_measurement::MeasureMemoryDelegate,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::src::heap::memory_measurement::MeasureMemoryDelegate> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_MeasureMemoryDelegate_ptr_const_fdde7(tmp);
        }
    }
}

impl unique_ptr_MemoryAllocator {
    #[inline]
    pub unsafe fn __Cr_dtor_e009f(this: *mut Self) {
        Self::reset_MemoryAllocator_ptr(this, std::ptr::null_mut::<MemoryAllocator>());
    }

    #[inline]
    pub unsafe fn reset_MemoryAllocator_ptr(this: *mut Self, __p: *mut MemoryAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryMeasurement {
    #[inline]
    pub unsafe fn __Cr_dtor_2ae4d(this: *mut Self) {
        Self::reset_MemoryMeasurement_ptr(this, std::ptr::null_mut::<MemoryMeasurement>());
    }

    #[inline]
    pub unsafe fn reset_MemoryMeasurement_ptr(this: *mut Self, __p: *mut MemoryMeasurement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryMeasurement> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryMeasurement_ptr(tmp);
        }
    }
}

impl unique_ptr_ReleasePooledChunksTask {
    #[inline]
    pub unsafe fn __Cr_dtor_84d36(this: *mut Self) {
        Self::reset_ReleasePooledChunksTask_ptr(this, std::ptr::null_mut::<MemoryPool_ReleasePooledChunksTask>());
    }

    #[inline]
    pub unsafe fn reset_ReleasePooledChunksTask_ptr(this: *mut Self, __p: *mut MemoryPool_ReleasePooledChunksTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryPool_ReleasePooledChunksTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ReleasePooledChunksTask_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryPressureInterruptTask {
    #[inline]
    pub unsafe fn __Cr_dtor_f5835(this: *mut Self) {
        Self::reset_MemoryPressureInterruptTask_ptr(this, std::ptr::null_mut::<MemoryPressureInterruptTask>());
    }

    #[inline]
    pub unsafe fn reset_MemoryPressureInterruptTask_ptr(this: *mut Self, __p: *mut MemoryPressureInterruptTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryPressureInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryPressureInterruptTask_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryReducer {
    #[inline]
    pub unsafe fn __Cr_dtor_5941b(this: *mut Self) {
        Self::reset_MemoryReducer_ptr(this, std::ptr::null_mut::<MemoryReducer>());
    }

    #[inline]
    pub unsafe fn reset_MemoryReducer_ptr(this: *mut Self, __p: *mut MemoryReducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryReducer> { _empty: 0, _of: std::marker::PhantomData }
                .call_MemoryReducer_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_TimerTask_38cf4 {
    #[inline]
    pub unsafe fn __Cr_dtor_1ebb3(this: *mut Self) {
        Self::__Cr_reset_TimerTask_ptr_a1ee2(this, std::ptr::null_mut::<MemoryReducer_TimerTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_TimerTask_ptr_a1ee2(this: *mut Self, __p: *mut MemoryReducer_TimerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MemoryReducer_TimerTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_TimerTask_ptr_const_362f5(tmp);
        }
    }
}

impl unique_ptr_MinorGCHeapGrowing {
    #[inline]
    pub unsafe fn __Cr_dtor_283da(this: *mut Self) {
        Self::reset_MinorGCHeapGrowing_ptr(this, std::ptr::null_mut::<MinorGCHeapGrowing>());
    }

    #[inline]
    pub unsafe fn reset_MinorGCHeapGrowing_ptr(this: *mut Self, __p: *mut MinorGCHeapGrowing) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MinorGCHeapGrowing> { _empty: 0, _of: std::marker::PhantomData }
                .call_MinorGCHeapGrowing_ptr(tmp);
        }
    }
}

impl unique_ptr_MinorGCJob {
    #[inline]
    pub unsafe fn __Cr_dtor_c64c6(this: *mut Self) {
        Self::reset_MinorGCJob_ptr(this, std::ptr::null_mut::<MinorGCJob>());
    }

    #[inline]
    pub unsafe fn reset_MinorGCJob_ptr(this: *mut Self, __p: *mut MinorGCJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MinorGCJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_MinorGCJob_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Task_a41a4 {
    #[inline]
    pub unsafe fn __Cr_dtor_6808c(this: *mut Self) {
        Self::__Cr_reset_Task_ptr_8d8b8(this, std::ptr::null_mut::<MinorGCJob_Task>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Task_ptr_8d8b8(this: *mut Self, __p: *mut MinorGCJob_Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MinorGCJob_Task> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Task_ptr_const_061ef(tmp);
        }
    }
}

impl unique_ptr_MinorMarkSweepCollector {
    #[inline]
    pub unsafe fn __Cr_dtor_38a8a(this: *mut Self) {
        Self::reset_MinorMarkSweepCollector_ptr(this, std::ptr::null_mut::<MinorMarkSweepCollector>());
    }

    #[inline]
    pub unsafe fn reset_MinorMarkSweepCollector_ptr(this: *mut Self, __p: *mut MinorMarkSweepCollector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MinorMarkSweepCollector> { _empty: 0, _of: std::marker::PhantomData }
                .call_MinorMarkSweepCollector_ptr(tmp);
        }
    }
}

impl unique_ptr_NewLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_83203(this: *mut Self) {
        Self::reset_NewLargeObjectSpace_ptr(this, std::ptr::null_mut::<NewLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_NewLargeObjectSpace_ptr(this: *mut Self, __p: *mut NewLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NewLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_NewLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectStats {
    #[inline]
    pub unsafe fn __Cr_dtor_5c842(this: *mut Self) {
        Self::reset_ObjectStats_ptr(this, std::ptr::null_mut::<ObjectStats>());
    }

    #[inline]
    pub unsafe fn reset_ObjectStats_ptr(this: *mut Self, __p: *mut ObjectStats) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectStats> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectStats_ptr(tmp);
        }
    }
}

impl unique_ptr_OldLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_f423e(this: *mut Self) {
        Self::reset_OldLargeObjectSpace_ptr(this, std::ptr::null_mut::<OldLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_OldLargeObjectSpace_ptr(this: *mut Self, __p: *mut OldLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OldLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_OldLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_OldSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_ed453(this: *mut Self) { Self::reset_OldSpace_ptr(this, std::ptr::null_mut::<OldSpace>()); }

    #[inline]
    pub unsafe fn reset_OldSpace_ptr(this: *mut Self, __p: *mut OldSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OldSpace> { _empty: 0, _of: std::marker::PhantomData }.call_OldSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_OnHeapConsumedPreparseData {
    #[inline]
    pub unsafe fn __Cr_dtor_a99de(this: *mut Self) {
        Self::reset_OnHeapConsumedPreparseData_ptr(this, std::ptr::null_mut::<OnHeapConsumedPreparseData>());
    }

    #[inline]
    pub unsafe fn reset_OnHeapConsumedPreparseData_ptr(this: *mut Self, __p: *mut OnHeapConsumedPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OnHeapConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_OnHeapConsumedPreparseData_ptr(tmp);
        }
    }
}

impl unique_ptr_OptimizedCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_0c186(this: *mut Self) {
        Self::reset_OptimizedCompilationJob_ptr(this, std::ptr::null_mut::<OptimizedCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_OptimizedCompilationJob_ptr(this: *mut Self, __p: *mut OptimizedCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OptimizedCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_OptimizedCompilationJob_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CompileTask_6d514 {
    #[inline]
    pub unsafe fn __Cr_dtor_68ba3(this: *mut Self) {
        Self::__Cr_reset_CompileTask_ptr_9b1fb(this, std::ptr::null_mut::<OptimizingCompileTaskExecutor_CompileTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_CompileTask_ptr_9b1fb(
        this: *mut Self,
        __p: *mut OptimizingCompileTaskExecutor_CompileTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OptimizingCompileTaskExecutor_CompileTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_CompileTask_ptr_const_3419a(tmp);
        }
    }
}

impl unique_ptr_PageEvacuationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_994de(this: *mut Self) {
        Self::reset_PageEvacuationJob_ptr(this, std::ptr::null_mut::<PageEvacuationJob>());
    }

    #[inline]
    pub unsafe fn reset_PageEvacuationJob_ptr(this: *mut Self, __p: *mut PageEvacuationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PageEvacuationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_PageEvacuationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_PagedNewSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_94a81(this: *mut Self) {
        Self::reset_PagedNewSpace_ptr(this, std::ptr::null_mut::<PagedNewSpace>());
    }

    #[inline]
    pub unsafe fn reset_PagedNewSpace_ptr(this: *mut Self, __p: *mut PagedNewSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PagedNewSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_PagedNewSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_PagedSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn __Cr_dtor_20e26(this: *mut Self) {
        Self::reset_PagedSpaceAllocatorPolicy_ptr(this, std::ptr::null_mut::<PagedSpaceAllocatorPolicy>());
    }

    #[inline]
    pub unsafe fn reset_PagedSpaceAllocatorPolicy_ptr(this: *mut Self, __p: *mut PagedSpaceAllocatorPolicy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PagedSpaceAllocatorPolicy> { _empty: 0, _of: std::marker::PhantomData }
                .call_PagedSpaceAllocatorPolicy_ptr(tmp);
        }
    }
}

impl unique_ptr_PersistentHandlesList {
    #[inline]
    pub unsafe fn __Cr_dtor_5af07(this: *mut Self) {
        Self::reset_PersistentHandlesList_ptr(this, std::ptr::null_mut::<PersistentHandlesList>());
    }

    #[inline]
    pub unsafe fn reset_PersistentHandlesList_ptr(this: *mut Self, __p: *mut PersistentHandlesList) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PersistentHandlesList> { _empty: 0, _of: std::marker::PhantomData }
                .call_PersistentHandlesList_ptr(tmp);
        }
    }
}

impl unique_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn __Cr_dtor_1f0e5(this: *mut Self) {
        Self::reset_PluralRulesInternal_ptr(this, std::ptr::null_mut::<PluralRulesInternal>());
    }

    #[inline]
    pub unsafe fn reset_PluralRulesInternal_ptr(this: *mut Self, __p: *mut PluralRulesInternal) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PluralRulesInternal> { _empty: 0, _of: std::marker::PhantomData }
                .call_PluralRulesInternal_ptr(tmp);
        }
    }
}

impl unique_ptr_PointersUpdatingJob {
    #[inline]
    pub unsafe fn __Cr_dtor_5bccb(this: *mut Self) {
        Self::reset_PointersUpdatingJob_ptr(this, std::ptr::null_mut::<PointersUpdatingJob>());
    }

    #[inline]
    pub unsafe fn reset_PointersUpdatingJob_ptr(this: *mut Self, __p: *mut PointersUpdatingJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PointersUpdatingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_PointersUpdatingJob_ptr(tmp);
        }
    }
}

impl unique_ptr_PostponeInterruptsScope {
    #[inline]
    pub unsafe fn __Cr_dtor_a2463(this: *mut Self) {
        Self::reset_PostponeInterruptsScope_ptr(this, std::ptr::null_mut::<PostponeInterruptsScope>());
    }

    #[inline]
    pub unsafe fn reset_PostponeInterruptsScope_ptr(this: *mut Self, __p: *mut PostponeInterruptsScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PostponeInterruptsScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_PostponeInterruptsScope_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfilerCodeObserver {
    #[inline]
    pub unsafe fn __Cr_dtor_2e4b9(this: *mut Self) {
        Self::reset_ProfilerCodeObserver_ptr(this, std::ptr::null_mut::<ProfilerCodeObserver>());
    }

    #[inline]
    pub unsafe fn reset_ProfilerCodeObserver_ptr(this: *mut Self, __p: *mut ProfilerCodeObserver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfilerCodeObserver> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfilerCodeObserver_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfilerEventsProcessor {
    #[inline]
    pub unsafe fn __Cr_dtor_1a918(this: *mut Self) {
        Self::reset_ProfilerEventsProcessor_ptr(this, std::ptr::null_mut::<ProfilerEventsProcessor>());
    }

    #[inline]
    pub unsafe fn reset_ProfilerEventsProcessor_ptr(this: *mut Self, __p: *mut ProfilerEventsProcessor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfilerEventsProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfilerEventsProcessor_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfilerListener {
    #[inline]
    pub unsafe fn __Cr_dtor_c26aa(this: *mut Self) {
        Self::reset_ProfilerListener_ptr(this, std::ptr::null_mut::<ProfilerListener>());
    }

    #[inline]
    pub unsafe fn reset_ProfilerListener_ptr(this: *mut Self, __p: *mut ProfilerListener) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfilerListener> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfilerListener_ptr(tmp);
        }
    }
}

impl unique_ptr_ProfilingScope {
    #[inline]
    pub unsafe fn __Cr_dtor_16035(this: *mut Self) {
        Self::reset_ProfilingScope_ptr(this, std::ptr::null_mut::<ProfilingScope>());
    }

    #[inline]
    pub unsafe fn reset_ProfilingScope_ptr(this: *mut Self, __p: *mut ProfilingScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfilingScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfilingScope_ptr(tmp);
        }
    }
}

impl unique_ptr_ResolveAsyncWaiterPromisesTask {
    #[inline]
    pub unsafe fn __Cr_dtor_32716(this: *mut Self) {
        Self::reset_ResolveAsyncWaiterPromisesTask_ptr(this, std::ptr::null_mut::<ResolveAsyncWaiterPromisesTask>());
    }

    #[inline]
    pub unsafe fn reset_ResolveAsyncWaiterPromisesTask_ptr(this: *mut Self, __p: *mut ResolveAsyncWaiterPromisesTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ResolveAsyncWaiterPromisesTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ResolveAsyncWaiterPromisesTask_ptr(tmp);
        }
    }
}

impl unique_ptr_SafepointScope {
    #[inline]
    pub unsafe fn __Cr_dtor_22b93(this: *mut Self) {
        Self::reset_SafepointScope_ptr(this, std::ptr::null_mut::<SafepointScope>());
    }

    #[inline]
    pub unsafe fn reset_SafepointScope_ptr(this: *mut Self, __p: *mut SafepointScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SafepointScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_SafepointScope_ptr(tmp);
        }
    }
}

impl unique_ptr_SamplingHeapProfiler {
    #[inline]
    pub unsafe fn __Cr_dtor_db20d(this: *mut Self) {
        Self::reset_SamplingHeapProfiler_ptr(this, std::ptr::null_mut::<SamplingHeapProfiler>());
    }

    #[inline]
    pub unsafe fn reset_SamplingHeapProfiler_ptr(this: *mut Self, __p: *mut SamplingHeapProfiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfiler> { _empty: 0, _of: std::marker::PhantomData }
                .call_SamplingHeapProfiler_ptr(tmp);
        }
    }
}

impl unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn __Cr_dtor_ce4b5(this: *mut Self) {
        Self::reset_AllocationNode_ptr(this, std::ptr::null_mut::<SamplingHeapProfiler_AllocationNode>());
    }

    #[inline]
    pub unsafe fn reset_AllocationNode_ptr(this: *mut Self, __p: *mut SamplingHeapProfiler_AllocationNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfiler_AllocationNode> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_AllocationNode_ptr(tmp);
        }
    }
}

impl unique_ptr_Sample {
    #[inline]
    pub unsafe fn __Cr_dtor_612dd(this: *mut Self) {
        Self::reset_Sample_ptr(this, std::ptr::null_mut::<SamplingHeapProfiler_Sample>());
    }

    #[inline]
    pub unsafe fn reset_Sample_ptr(this: *mut Self, __p: *mut SamplingHeapProfiler_Sample) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingHeapProfiler_Sample> { _empty: 0, _of: std::marker::PhantomData }
                .call_Sample_ptr(tmp);
        }
    }
}

impl unique_ptr_SamplingThread {
    #[inline]
    pub unsafe fn __Cr_dtor_d4ba9(this: *mut Self) {
        Self::reset_SamplingThread_ptr(this, std::ptr::null_mut::<SamplingThread>());
    }

    #[inline]
    pub unsafe fn reset_SamplingThread_ptr(this: *mut Self, __p: *mut SamplingThread) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SamplingThread> { _empty: 0, _of: std::marker::PhantomData }
                .call_SamplingThread_ptr(tmp);
        }
    }
}

impl unique_ptr_Scavenger {
    #[inline]
    pub unsafe fn __Cr_dtor_0a329(this: *mut Self) {
        Self::reset_Scavenger_ptr(this, std::ptr::null_mut::<Scavenger>());
    }

    #[inline]
    pub unsafe fn reset_Scavenger_ptr(this: *mut Self, __p: *mut Scavenger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Scavenger> { _empty: 0, _of: std::marker::PhantomData }.call_Scavenger_ptr(tmp);
        }
    }
}

impl unique_ptr_ScavengerCollector {
    #[inline]
    pub unsafe fn __Cr_dtor_ca004(this: *mut Self) {
        Self::reset_ScavengerCollector_ptr(this, std::ptr::null_mut::<ScavengerCollector>());
    }

    #[inline]
    pub unsafe fn reset_ScavengerCollector_ptr(this: *mut Self, __p: *mut ScavengerCollector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScavengerCollector> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScavengerCollector_ptr(tmp);
        }
    }
}

impl unique_ptr_QuarantinedPageSweeper {
    #[inline]
    pub unsafe fn __Cr_dtor_f6201(this: *mut Self) {
        Self::reset_QuarantinedPageSweeper_ptr(this, std::ptr::null_mut::<ScavengerCollector_QuarantinedPageSweeper>());
    }

    #[inline]
    pub unsafe fn reset_QuarantinedPageSweeper_ptr(
        this: *mut Self,
        __p: *mut ScavengerCollector_QuarantinedPageSweeper,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScavengerCollector_QuarantinedPageSweeper> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_QuarantinedPageSweeper_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_JobTask_098f2 {
    #[inline]
    pub unsafe fn __Cr_dtor_ca36b(this: *mut Self) {
        Self::__Cr_reset_JobTask_ptr_e4ee6(
            this,
            std::ptr::null_mut::<ScavengerCollector_QuarantinedPageSweeper_JobTask>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_JobTask_ptr_e4ee6(
        this: *mut Self,
        __p: *mut ScavengerCollector_QuarantinedPageSweeper_JobTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScavengerCollector_QuarantinedPageSweeper_JobTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_JobTask_ptr_const_60b4c(tmp);
        }
    }
}

impl unique_ptr_ScavengerJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_a369e(this: *mut Self) {
        Self::reset_ScavengerJobTask_ptr(this, std::ptr::null_mut::<ScavengerJobTask>());
    }

    #[inline]
    pub unsafe fn reset_ScavengerJobTask_ptr(this: *mut Self, __p: *mut ScavengerJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScavengerJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScavengerJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_ScriptStreamingData {
    #[inline]
    pub unsafe fn __Cr_dtor_04221(this: *mut Self) {
        Self::reset_ScriptStreamingData_ptr(this, std::ptr::null_mut::<ScriptStreamingData>());
    }

    #[inline]
    pub unsafe fn reset_ScriptStreamingData_ptr(this: *mut Self, __p: *mut ScriptStreamingData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptStreamingData> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScriptStreamingData_ptr(tmp);
        }
    }
}

impl unique_ptr_SemiSpaceNewSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_399cd(this: *mut Self) {
        Self::reset_SemiSpaceNewSpace_ptr(this, std::ptr::null_mut::<SemiSpaceNewSpace>());
    }

    #[inline]
    pub unsafe fn reset_SemiSpaceNewSpace_ptr(this: *mut Self, __p: *mut SemiSpaceNewSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SemiSpaceNewSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SemiSpaceNewSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_4a5e1(this: *mut Self) {
        Self::reset_SharedLargeObjectSpace_ptr(this, std::ptr::null_mut::<SharedLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_SharedLargeObjectSpace_ptr(this: *mut Self, __p: *mut SharedLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_7e9ae(this: *mut Self) {
        Self::reset_SharedSpace_ptr(this, std::ptr::null_mut::<SharedSpace>());
    }

    #[inline]
    pub unsafe fn reset_SharedSpace_ptr(this: *mut Self, __p: *mut SharedSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedTrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_6e490(this: *mut Self) {
        Self::reset_SharedTrustedLargeObjectSpace_ptr(this, std::ptr::null_mut::<SharedTrustedLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_SharedTrustedLargeObjectSpace_ptr(this: *mut Self, __p: *mut SharedTrustedLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedTrustedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedTrustedLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_SharedTrustedSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_e9e90(this: *mut Self) {
        Self::reset_SharedTrustedSpace_ptr(this, std::ptr::null_mut::<SharedTrustedSpace>());
    }

    #[inline]
    pub unsafe fn reset_SharedTrustedSpace_ptr(this: *mut Self, __p: *mut SharedTrustedSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SharedTrustedSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_SharedTrustedSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_SourcePositionTable {
    #[inline]
    pub unsafe fn __Cr_dtor_9fe7a(this: *mut Self) {
        Self::reset_SourcePositionTable_ptr(this, std::ptr::null_mut::<SourcePositionTable>());
    }

    #[inline]
    pub unsafe fn reset_SourcePositionTable_ptr(this: *mut Self, __p: *mut SourcePositionTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SourcePositionTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_SourcePositionTable_ptr(tmp);
        }
    }
}

impl unique_ptr_Space {
    #[inline]
    pub unsafe fn __Cr_dtor_2db09(this: *mut Self) { Self::reset_Space_ptr(this, std::ptr::null_mut::<Space>()); }

    #[inline]
    pub unsafe fn reset_Space_ptr(this: *mut Self, __p: *mut Space) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Space> { _empty: 0, _of: std::marker::PhantomData }.call_Space_ptr(tmp);
        }
    }
}

impl unique_ptr_StatisticsExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_cb54a(this: *mut Self) {
        Self::reset_StatisticsExtension_ptr(this, std::ptr::null_mut::<StatisticsExtension>());
    }

    #[inline]
    pub unsafe fn reset_StatisticsExtension_ptr(this: *mut Self, __p: *mut StatisticsExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StatisticsExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_StatisticsExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_StickySpace {
    #[inline]
    pub unsafe fn __Cr_dtor_794cf(this: *mut Self) {
        Self::reset_StickySpace_ptr(this, std::ptr::null_mut::<StickySpace>());
    }

    #[inline]
    pub unsafe fn reset_StickySpace_ptr(this: *mut Self, __p: *mut StickySpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StickySpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_StickySpace_ptr(tmp);
        }
    }
}

impl unique_ptr_StressConcurrentAllocationTask {
    #[inline]
    pub unsafe fn __Cr_dtor_a7f24(this: *mut Self) {
        Self::reset_StressConcurrentAllocationTask_ptr(this, std::ptr::null_mut::<StressConcurrentAllocationTask>());
    }

    #[inline]
    pub unsafe fn reset_StressConcurrentAllocationTask_ptr(this: *mut Self, __p: *mut StressConcurrentAllocationTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StressConcurrentAllocationTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_StressConcurrentAllocationTask_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Block_7c98d {
    #[inline]
    pub unsafe fn __Cr_dtor_32e02(this: *mut Self) {
        Self::__Cr_reset_Block_ptr_80639(this, std::ptr::null_mut::<StringForwardingTable_Block>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Block_ptr_80639(this: *mut Self, __p: *mut StringForwardingTable_Block) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringForwardingTable_Block> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Block_ptr_const_49aff(tmp);
        }
    }
}

impl unique_ptr_BlockVector {
    #[inline]
    pub unsafe fn __Cr_dtor_1496a(this: *mut Self) {
        Self::reset_BlockVector_ptr(this, std::ptr::null_mut::<StringForwardingTable_BlockVector>());
    }

    #[inline]
    pub unsafe fn reset_BlockVector_ptr(this: *mut Self, __p: *mut StringForwardingTable_BlockVector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringForwardingTable_BlockVector> { _empty: 0, _of: std::marker::PhantomData }
                .call_BlockVector_ptr(tmp);
        }
    }
}

impl unique_ptr_StringsStorage {
    #[inline]
    pub unsafe fn __Cr_dtor_93d6d(this: *mut Self) {
        Self::reset_StringsStorage_ptr(this, std::ptr::null_mut::<StringsStorage>());
    }

    #[inline]
    pub unsafe fn reset_StringsStorage_ptr(this: *mut Self, __p: *mut StringsStorage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringsStorage> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringsStorage_ptr(tmp);
        }
    }
}

impl unique_ptr_Sweeper {
    #[inline]
    pub unsafe fn __Cr_dtor_79999(this: *mut Self) { Self::reset_Sweeper_ptr(this, std::ptr::null_mut::<Sweeper>()); }

    #[inline]
    pub unsafe fn reset_Sweeper_ptr(this: *mut Self, __p: *mut Sweeper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper> { _empty: 0, _of: std::marker::PhantomData }.call_Sweeper_ptr(tmp);
        }
    }
}

impl unique_ptr_MajorSweeperJob {
    #[inline]
    pub unsafe fn __Cr_dtor_8e116(this: *mut Self) {
        Self::reset_MajorSweeperJob_ptr(this, std::ptr::null_mut::<Sweeper_MajorSweeperJob>());
    }

    #[inline]
    pub unsafe fn reset_MajorSweeperJob_ptr(this: *mut Self, __p: *mut Sweeper_MajorSweeperJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper_MajorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_MajorSweeperJob_ptr(tmp);
        }
    }
}

impl unique_ptr_MinorSweeperJob {
    #[inline]
    pub unsafe fn __Cr_dtor_c2a2d(this: *mut Self) {
        Self::reset_MinorSweeperJob_ptr(this, std::ptr::null_mut::<Sweeper_MinorSweeperJob>());
    }

    #[inline]
    pub unsafe fn reset_MinorSweeperJob_ptr(this: *mut Self, __p: *mut Sweeper_MinorSweeperJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sweeper_MinorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_MinorSweeperJob_ptr(tmp);
        }
    }
}

impl unique_ptr_TaskOnContextDispose {
    #[inline]
    pub unsafe fn __Cr_dtor_b2299(this: *mut Self) {
        Self::reset_TaskOnContextDispose_ptr(this, std::ptr::null_mut::<TaskOnContextDispose>());
    }

    #[inline]
    pub unsafe fn reset_TaskOnContextDispose_ptr(this: *mut Self, __p: *mut TaskOnContextDispose) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TaskOnContextDispose> { _empty: 0, _of: std::marker::PhantomData }
                .call_TaskOnContextDispose_ptr(tmp);
        }
    }
}

impl unique_ptr_TracingCpuProfilerImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_9d44f(this: *mut Self) {
        Self::reset_TracingCpuProfilerImpl_ptr(this, std::ptr::null_mut::<TracingCpuProfilerImpl>());
    }

    #[inline]
    pub unsafe fn reset_TracingCpuProfilerImpl_ptr(this: *mut Self, __p: *mut TracingCpuProfilerImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TracingCpuProfilerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_TracingCpuProfilerImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_TriggerFailureExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_4ecbb(this: *mut Self) {
        Self::reset_TriggerFailureExtension_ptr(this, std::ptr::null_mut::<TriggerFailureExtension>());
    }

    #[inline]
    pub unsafe fn reset_TriggerFailureExtension_ptr(this: *mut Self, __p: *mut TriggerFailureExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TriggerFailureExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_TriggerFailureExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_TrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_12ec5(this: *mut Self) {
        Self::reset_TrustedLargeObjectSpace_ptr(this, std::ptr::null_mut::<TrustedLargeObjectSpace>());
    }

    #[inline]
    pub unsafe fn reset_TrustedLargeObjectSpace_ptr(this: *mut Self, __p: *mut TrustedLargeObjectSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TrustedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_TrustedLargeObjectSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_TrustedSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_bbe13(this: *mut Self) {
        Self::reset_TrustedSpace_ptr(this, std::ptr::null_mut::<TrustedSpace>());
    }

    #[inline]
    pub unsafe fn reset_TrustedSpace_ptr(this: *mut Self, __p: *mut TrustedSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TrustedSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_TrustedSpace_ptr(tmp);
        }
    }
}

impl unique_ptr_TurbofanCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_7f5f4(this: *mut Self) {
        Self::reset_TurbofanCompilationJob_ptr(this, std::ptr::null_mut::<TurbofanCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_TurbofanCompilationJob_ptr(this: *mut Self, __p: *mut TurbofanCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TurbofanCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_TurbofanCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_TypedSlots {
    #[inline]
    pub unsafe fn __Cr_dtor_d7f33(this: *mut Self) {
        Self::reset_TypedSlots_ptr(this, std::ptr::null_mut::<TypedSlots>());
    }

    #[inline]
    pub unsafe fn reset_TypedSlots_ptr(this: *mut Self, __p: *mut TypedSlots) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TypedSlots> { _empty: 0, _of: std::marker::PhantomData }
                .call_TypedSlots_ptr(tmp);
        }
    }
}

impl unique_ptr_UnifiedHeapMarker {
    #[inline]
    pub unsafe fn __Cr_dtor_1a2fc(this: *mut Self) {
        Self::reset_UnifiedHeapMarker_ptr(this, std::ptr::null_mut::<UnifiedHeapMarker>());
    }

    #[inline]
    pub unsafe fn reset_UnifiedHeapMarker_ptr(this: *mut Self, __p: *mut UnifiedHeapMarker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnifiedHeapMarker> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnifiedHeapMarker_ptr(tmp);
        }
    }
}

impl unique_ptr_UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn __Cr_dtor_d0828(this: *mut Self) {
        Self::reset_UnreachableObjectsFilter_ptr(this, std::ptr::null_mut::<UnreachableObjectsFilter>());
    }

    #[inline]
    pub unsafe fn reset_UnreachableObjectsFilter_ptr(this: *mut Self, __p: *mut UnreachableObjectsFilter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnreachableObjectsFilter> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnreachableObjectsFilter_ptr(tmp);
        }
    }
}

impl unique_ptr_UpdatingItem {
    #[inline]
    pub unsafe fn __Cr_dtor_0f6c4(this: *mut Self) {
        Self::reset_UpdatingItem_ptr(this, std::ptr::null_mut::<UpdatingItem>());
    }

    #[inline]
    pub unsafe fn reset_UpdatingItem_ptr(this: *mut Self, __p: *mut UpdatingItem) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UpdatingItem> { _empty: 0, _of: std::marker::PhantomData }
                .call_UpdatingItem_ptr(tmp);
        }
    }
}

impl unique_ptr_Utf16CharacterStream {
    #[inline]
    pub unsafe fn __Cr_dtor_fa80b(this: *mut Self) {
        Self::reset_Utf16CharacterStream_ptr(this, std::ptr::null_mut::<Utf16CharacterStream>());
    }

    #[inline]
    pub unsafe fn reset_Utf16CharacterStream_ptr(this: *mut Self, __p: *mut Utf16CharacterStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Utf16CharacterStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_Utf16CharacterStream_ptr(tmp);
        }
    }
}

impl unique_ptr_Zone {
    #[inline]
    pub unsafe fn __Cr_dtor_d2cf9(this: *mut Self) { Self::reset_Zone_ptr(this, std::ptr::null_mut::<Zone>()); }

    #[inline]
    pub unsafe fn reset_Zone_ptr(this: *mut Self, __p: *mut Zone) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Zone> { _empty: 0, _of: std::marker::PhantomData }.call_Zone_ptr(tmp);
        }
    }
}

impl unique_ptr_ZoneConsumedPreparseData {
    #[inline]
    pub unsafe fn __Cr_dtor_8a8a9(this: *mut Self) {
        Self::reset_ZoneConsumedPreparseData_ptr(this, std::ptr::null_mut::<ZoneConsumedPreparseData>());
    }

    #[inline]
    pub unsafe fn reset_ZoneConsumedPreparseData_ptr(this: *mut Self, __p: *mut ZoneConsumedPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ZoneConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_ZoneConsumedPreparseData_ptr(tmp);
        }
    }
}

impl unique_ptr_JobDispatcher {
    #[inline]
    pub unsafe fn __Cr_dtor_b7d0b(this: *mut Self) {
        Self::reset_JobDispatcher_ptr(this, std::ptr::null_mut::<ConcurrentBaselineCompiler_JobDispatcher>());
    }

    #[inline]
    pub unsafe fn reset_JobDispatcher_ptr(this: *mut Self, __p: *mut ConcurrentBaselineCompiler_JobDispatcher) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConcurrentBaselineCompiler_JobDispatcher> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_JobDispatcher_ptr(tmp);
        }
    }
}

impl unique_ptr_f3d1 {
    #[inline]
    pub unsafe fn __Cr_dtor_d2ac5(this: *mut Self) {
        Self::reset_CodeAssemblerTurboshaftCompilationJob_ptr(
            this,
            std::ptr::null_mut::<CodeAssemblerTurboshaftCompilationJob>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CodeAssemblerTurboshaftCompilationJob_ptr(
        this: *mut Self,
        __p: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeAssemblerTurboshaftCompilationJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CodeAssemblerTurboshaftCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn __Cr_dtor_e87a1(this: *mut Self) {
        Self::reset_JSHeapBroker_ptr(this, std::ptr::null_mut::<JSHeapBroker>());
    }

    #[inline]
    pub unsafe fn reset_JSHeapBroker_ptr(this: *mut Self, __p: *mut JSHeapBroker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JSHeapBroker> { _empty: 0, _of: std::marker::PhantomData }
                .call_JSHeapBroker_ptr(tmp);
        }
    }
}

impl unique_ptr_PipelineCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_1ca94(this: *mut Self) {
        Self::reset_PipelineCompilationJob_ptr(this, std::ptr::null_mut::<PipelineCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_PipelineCompilationJob_ptr(this: *mut Self, __p: *mut PipelineCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PipelineCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_PipelineCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_c277 {
    #[inline]
    pub unsafe fn __Cr_dtor_9c6f8(this: *mut Self) {
        Self::reset_TurboshaftAssemblerBuiltinCompilationJob_ptr(
            this,
            std::ptr::null_mut::<TurboshaftAssemblerBuiltinCompilationJob>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TurboshaftAssemblerBuiltinCompilationJob_ptr(
        this: *mut Self,
        __p: *mut TurboshaftAssemblerBuiltinCompilationJob,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TurboshaftAssemblerBuiltinCompilationJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TurboshaftAssemblerBuiltinCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_f13f {
    #[inline]
    pub unsafe fn __Cr_dtor_87849(this: *mut Self) {
        Self::reset_WasmTurboshaftWrapperCompilationJob_ptr(
            this,
            std::ptr::null_mut::<WasmTurboshaftWrapperCompilationJob>(),
        );
    }

    #[inline]
    pub unsafe fn reset_WasmTurboshaftWrapperCompilationJob_ptr(
        this: *mut Self,
        __p: *mut WasmTurboshaftWrapperCompilationJob,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmTurboshaftWrapperCompilationJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_WasmTurboshaftWrapperCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_StatsScope {
    #[inline]
    pub unsafe fn __Cr_dtor_bf382(this: *mut Self) {
        Self::reset_StatsScope_ptr(this, std::ptr::null_mut::<ZoneStats_StatsScope>());
    }

    #[inline]
    pub unsafe fn reset_StatsScope_ptr(this: *mut Self, __p: *mut ZoneStats_StatsScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ZoneStats_StatsScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_StatsScope_ptr(tmp);
        }
    }
}

impl unique_ptr_PipelineData {
    #[inline]
    pub unsafe fn __Cr_dtor_3d289(this: *mut Self) {
        Self::reset_PipelineData_ptr(this, std::ptr::null_mut::<PipelineData>());
    }

    #[inline]
    pub unsafe fn reset_PipelineData_ptr(this: *mut Self, __p: *mut PipelineData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PipelineData> { _empty: 0, _of: std::marker::PhantomData }
                .call_PipelineData_ptr(tmp);
        }
    }
}

impl unique_ptr_TurboshaftCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_81a0f(this: *mut Self) {
        Self::reset_TurboshaftCompilationJob_ptr(this, std::ptr::null_mut::<TurboshaftCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_TurboshaftCompilationJob_ptr(this: *mut Self, __p: *mut TurboshaftCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TurboshaftCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_TurboshaftCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_InterpreterCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_ec56f(this: *mut Self) {
        Self::reset_InterpreterCompilationJob_ptr(this, std::ptr::null_mut::<InterpreterCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_InterpreterCompilationJob_ptr(this: *mut Self, __p: *mut InterpreterCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InterpreterCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_InterpreterCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_MaglevCompilationInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_8f934(this: *mut Self) {
        Self::reset_MaglevCompilationInfo_ptr(this, std::ptr::null_mut::<MaglevCompilationInfo>());
    }

    #[inline]
    pub unsafe fn reset_MaglevCompilationInfo_ptr(this: *mut Self, __p: *mut MaglevCompilationInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevCompilationInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevCompilationInfo_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_JobTask_7b486 {
    #[inline]
    pub unsafe fn __Cr_dtor_d2d43(this: *mut Self) {
        Self::__Cr_reset_JobTask_ptr_f9bc4(this, std::ptr::null_mut::<MaglevConcurrentDispatcher_JobTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_JobTask_ptr_f9bc4(this: *mut Self, __p: *mut MaglevConcurrentDispatcher_JobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevConcurrentDispatcher_JobTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_JobTask_ptr_const_26423(tmp);
        }
    }
}

impl unique_ptr_MaglevGraphLabeller {
    #[inline]
    pub unsafe fn __Cr_dtor_ff467(this: *mut Self) {
        Self::reset_MaglevGraphLabeller_ptr(this, std::ptr::null_mut::<MaglevGraphLabeller>());
    }

    #[inline]
    pub unsafe fn reset_MaglevGraphLabeller_ptr(this: *mut Self, __p: *mut MaglevGraphLabeller) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevGraphLabeller> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevGraphLabeller_ptr(tmp);
        }
    }
}

impl unique_ptr_MaglevPipelineStatistics {
    #[inline]
    pub unsafe fn __Cr_dtor_51c64(this: *mut Self) {
        Self::reset_MaglevPipelineStatistics_ptr(this, std::ptr::null_mut::<MaglevPipelineStatistics>());
    }

    #[inline]
    pub unsafe fn reset_MaglevPipelineStatistics_ptr(this: *mut Self, __p: *mut MaglevPipelineStatistics) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevPipelineStatistics> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevPipelineStatistics_ptr(tmp);
        }
    }
}

impl unique_ptr_MaglevPrintingVisitor {
    #[inline]
    pub unsafe fn __Cr_dtor_18b1c(this: *mut Self) {
        Self::reset_MaglevPrintingVisitor_ptr(this, std::ptr::null_mut::<MaglevPrintingVisitor>());
    }

    #[inline]
    pub unsafe fn reset_MaglevPrintingVisitor_ptr(this: *mut Self, __p: *mut MaglevPrintingVisitor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MaglevPrintingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_MaglevPrintingVisitor_ptr(tmp);
        }
    }
}

impl unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __Cr_dtor_edc54(this: *mut Self) {
        Self::reset_DelayedEventBase_ptr(this, std::ptr::null_mut::<Recorder_DelayedEventBase>());
    }

    #[inline]
    pub unsafe fn reset_DelayedEventBase_ptr(this: *mut Self, __p: *mut Recorder_DelayedEventBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Recorder_DelayedEventBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_DelayedEventBase_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Task_7a399 {
    #[inline]
    pub unsafe fn __Cr_dtor_08475(this: *mut Self) {
        Self::__Cr_reset_Task_ptr_861d4(this, std::ptr::null_mut::<Recorder_Task>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Task_ptr_861d4(this: *mut Self, __p: *mut Recorder_Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Recorder_Task> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Task_ptr_const_a7887(tmp);
        }
    }
}

impl unique_ptr_BackgroundCompileJob {
    #[inline]
    pub unsafe fn __Cr_dtor_a1b58(this: *mut Self) {
        Self::reset_BackgroundCompileJob_ptr(this, std::ptr::null_mut::<BackgroundCompileJob>());
    }

    #[inline]
    pub unsafe fn reset_BackgroundCompileJob_ptr(this: *mut Self, __p: *mut BackgroundCompileJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackgroundCompileJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_BackgroundCompileJob_ptr(tmp);
        }
    }
}

impl unique_ptr_c729 {
    #[inline]
    pub unsafe fn __Cr_dtor_7eaa6(this: *mut Self) {
        Self::reset_CallMoreFunctionsCanBeSerializedCallback_ptr(
            this,
            std::ptr::null_mut::<CallMoreFunctionsCanBeSerializedCallback>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CallMoreFunctionsCanBeSerializedCallback_ptr(
        this: *mut Self,
        __p: *mut CallMoreFunctionsCanBeSerializedCallback,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallMoreFunctionsCanBeSerializedCallback> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CallMoreFunctionsCanBeSerializedCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_ClearWeakScriptHandleTask {
    #[inline]
    pub unsafe fn __Cr_dtor_7e1e2(this: *mut Self) {
        Self::reset_ClearWeakScriptHandleTask_ptr(this, std::ptr::null_mut::<ClearWeakScriptHandleTask>());
    }

    #[inline]
    pub unsafe fn reset_ClearWeakScriptHandleTask_ptr(this: *mut Self, __p: *mut ClearWeakScriptHandleTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ClearWeakScriptHandleTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ClearWeakScriptHandleTask_ptr(tmp);
        }
    }
}

impl unique_ptr_QueueImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_bee96(this: *mut Self) {
        Self::reset_QueueImpl_ptr(this, std::ptr::null_mut::<CompilationUnitQueues_QueueImpl>());
    }

    #[inline]
    pub unsafe fn reset_QueueImpl_ptr(this: *mut Self, __p: *mut CompilationUnitQueues_QueueImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompilationUnitQueues_QueueImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_QueueImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_ff60 {
    #[inline]
    pub unsafe fn __Cr_dtor_c278b(this: *mut Self) {
        Self::reset_TriggerCodeCachingAfterTimeoutTask_ptr(
            this,
            std::ptr::null_mut::<TriggerCodeCachingAfterTimeoutTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TriggerCodeCachingAfterTimeoutTask_ptr(
        this: *mut Self,
        __p: *mut TriggerCodeCachingAfterTimeoutTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TriggerCodeCachingAfterTimeoutTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TriggerCodeCachingAfterTimeoutTask_ptr(tmp);
        }
    }
}

impl unique_ptr_ValidateFunctionsTask {
    #[inline]
    pub unsafe fn __Cr_dtor_abfc8(this: *mut Self) {
        Self::reset_ValidateFunctionsTask_ptr(this, std::ptr::null_mut::<ValidateFunctionsTask>());
    }

    #[inline]
    pub unsafe fn reset_ValidateFunctionsTask_ptr(this: *mut Self, __p: *mut ValidateFunctionsTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ValidateFunctionsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ValidateFunctionsTask_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmGCForegroundTask {
    #[inline]
    pub unsafe fn __Cr_dtor_7555c(this: *mut Self) {
        Self::reset_WasmGCForegroundTask_ptr(this, std::ptr::null_mut::<WasmGCForegroundTask>());
    }

    #[inline]
    pub unsafe fn reset_WasmGCForegroundTask_ptr(this: *mut Self, __p: *mut WasmGCForegroundTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmGCForegroundTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmGCForegroundTask_ptr(tmp);
        }
    }
}

impl unique_ptr_WriteOutPGOTask {
    #[inline]
    pub unsafe fn __Cr_dtor_7a615(this: *mut Self) {
        Self::reset_WriteOutPGOTask_ptr(this, std::ptr::null_mut::<WriteOutPGOTask>());
    }

    #[inline]
    pub unsafe fn reset_WriteOutPGOTask_ptr(this: *mut Self, __p: *mut WriteOutPGOTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WriteOutPGOTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_WriteOutPGOTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CompilationStateCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_b019b(this: *mut Self) {
        Self::reset_CompilationStateCallback_ptr(
            this,
            std::ptr::null_mut::<AsyncCompileJob_CompilationStateCallback>(),
        );
    }

    #[inline]
    pub unsafe fn reset_CompilationStateCallback_ptr(
        this: *mut Self,
        __p: *mut AsyncCompileJob_CompilationStateCallback,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncCompileJob_CompilationStateCallback> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CompilationStateCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CompileStep {
    #[inline]
    pub unsafe fn __Cr_dtor_fb2c4(this: *mut Self) {
        Self::reset_CompileStep_ptr(this, std::ptr::null_mut::<AsyncCompileJob_CompileStep>());
    }

    #[inline]
    pub unsafe fn reset_CompileStep_ptr(this: *mut Self, __p: *mut AsyncCompileJob_CompileStep) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncCompileJob_CompileStep> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompileStep_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CompileTask_83b8e {
    #[inline]
    pub unsafe fn __Cr_dtor_65363(this: *mut Self) {
        Self::__Cr_reset_CompileTask_ptr_630d2(this, std::ptr::null_mut::<AsyncCompileJob_CompileTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_CompileTask_ptr_630d2(this: *mut Self, __p: *mut AsyncCompileJob_CompileTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncCompileJob_CompileTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_CompileTask_ptr_const_8905b(tmp);
        }
    }
}

impl unique_ptr_AsyncStreamingProcessor {
    #[inline]
    pub unsafe fn __Cr_dtor_832ff(this: *mut Self) {
        Self::reset_AsyncStreamingProcessor_ptr(this, std::ptr::null_mut::<AsyncStreamingProcessor>());
    }

    #[inline]
    pub unsafe fn reset_AsyncStreamingProcessor_ptr(this: *mut Self, __p: *mut AsyncStreamingProcessor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncStreamingProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncStreamingProcessor_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugInfoImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_72386(this: *mut Self) {
        Self::reset_DebugInfoImpl_ptr(this, std::ptr::null_mut::<DebugInfoImpl>());
    }

    #[inline]
    pub unsafe fn reset_DebugInfoImpl_ptr(this: *mut Self, __p: *mut DebugInfoImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugInfoImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugInfoImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodedNameSection {
    #[inline]
    pub unsafe fn __Cr_dtor_6ee55(this: *mut Self) {
        Self::reset_DecodedNameSection_ptr(this, std::ptr::null_mut::<DecodedNameSection>());
    }

    #[inline]
    pub unsafe fn reset_DecodedNameSection_ptr(this: *mut Self, __p: *mut DecodedNameSection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DecodedNameSection> { _empty: 0, _of: std::marker::PhantomData }
                .call_DecodedNameSection_ptr(tmp);
        }
    }
}

impl unique_ptr_DeserializeCodeTask {
    #[inline]
    pub unsafe fn __Cr_dtor_f71f4(this: *mut Self) {
        Self::reset_DeserializeCodeTask_ptr(this, std::ptr::null_mut::<DeserializeCodeTask>());
    }

    #[inline]
    pub unsafe fn reset_DeserializeCodeTask_ptr(this: *mut Self, __p: *mut DeserializeCodeTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeserializeCodeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeserializeCodeTask_ptr(tmp);
        }
    }
}

impl unique_ptr_InstantiationResultResolver {
    #[inline]
    pub unsafe fn __Cr_dtor_41bbe(this: *mut Self) {
        Self::reset_InstantiationResultResolver_ptr(this, std::ptr::null_mut::<InstantiationResultResolver>());
    }

    #[inline]
    pub unsafe fn reset_InstantiationResultResolver_ptr(this: *mut Self, __p: *mut InstantiationResultResolver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InstantiationResultResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_InstantiationResultResolver_ptr(tmp);
        }
    }
}

impl unique_ptr_ModuleDecoderImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_ee88a(this: *mut Self) {
        Self::reset_ModuleDecoderImpl_ptr(this, std::ptr::null_mut::<ModuleDecoderImpl>());
    }

    #[inline]
    pub unsafe fn reset_ModuleDecoderImpl_ptr(this: *mut Self, __p: *mut ModuleDecoderImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ModuleDecoderImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_ModuleDecoderImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_dtor_8d890(this: *mut Self) {
        Self::reset_NativeModule_ptr(this, std::ptr::null_mut::<NativeModule>());
    }

    #[inline]
    pub unsafe fn reset_NativeModule_ptr(this: *mut Self, __p: *mut NativeModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NativeModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_NativeModule_ptr(tmp);
        }
    }
}

impl unique_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn __Cr_dtor_f0a43(this: *mut Self) {
        Self::reset_StreamingDecoder_ptr(this, std::ptr::null_mut::<StreamingDecoder>());
    }

    #[inline]
    pub unsafe fn reset_StreamingDecoder_ptr(this: *mut Self, __p: *mut StreamingDecoder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder> { _empty: 0, _of: std::marker::PhantomData }
                .call_StreamingDecoder_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeFunctionBody {
    #[inline]
    pub unsafe fn __Cr_dtor_9c77c(this: *mut Self) {
        Self::reset_DecodeFunctionBody_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeFunctionBody>());
    }

    #[inline]
    pub unsafe fn reset_DecodeFunctionBody_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodeFunctionBody) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeFunctionBody> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DecodeFunctionBody_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeFunctionLength {
    #[inline]
    pub unsafe fn __Cr_dtor_b4446(this: *mut Self) {
        Self::reset_DecodeFunctionLength_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeFunctionLength>());
    }

    #[inline]
    pub unsafe fn reset_DecodeFunctionLength_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodeFunctionLength) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeFunctionLength> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DecodeFunctionLength_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeNumberOfFunctions {
    #[inline]
    pub unsafe fn __Cr_dtor_5b7ea(this: *mut Self) {
        Self::reset_DecodeNumberOfFunctions_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeNumberOfFunctions>());
    }

    #[inline]
    pub unsafe fn reset_DecodeNumberOfFunctions_ptr(
        this: *mut Self,
        __p: *mut StreamingDecoder_DecodeNumberOfFunctions,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeNumberOfFunctions> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DecodeNumberOfFunctions_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeSectionID {
    #[inline]
    pub unsafe fn __Cr_dtor_3546b(this: *mut Self) {
        Self::reset_DecodeSectionID_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeSectionID>());
    }

    #[inline]
    pub unsafe fn reset_DecodeSectionID_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodeSectionID) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeSectionID> { _empty: 0, _of: std::marker::PhantomData }
                .call_DecodeSectionID_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeSectionLength {
    #[inline]
    pub unsafe fn __Cr_dtor_9e562(this: *mut Self) {
        Self::reset_DecodeSectionLength_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeSectionLength>());
    }

    #[inline]
    pub unsafe fn reset_DecodeSectionLength_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodeSectionLength) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeSectionLength> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DecodeSectionLength_ptr(tmp);
        }
    }
}

impl unique_ptr_DecodeSectionPayload {
    #[inline]
    pub unsafe fn __Cr_dtor_20a7f(this: *mut Self) {
        Self::reset_DecodeSectionPayload_ptr(this, std::ptr::null_mut::<StreamingDecoder_DecodeSectionPayload>());
    }

    #[inline]
    pub unsafe fn reset_DecodeSectionPayload_ptr(this: *mut Self, __p: *mut StreamingDecoder_DecodeSectionPayload) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingDecoder_DecodeSectionPayload> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DecodeSectionPayload_ptr(tmp);
        }
    }
}

impl unique_ptr_ValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn __Cr_dtor_2ca95(this: *mut Self) {
        Self::reset_ValidateFunctionsStreamingJob_ptr(this, std::ptr::null_mut::<ValidateFunctionsStreamingJob>());
    }

    #[inline]
    pub unsafe fn reset_ValidateFunctionsStreamingJob_ptr(this: *mut Self, __p: *mut ValidateFunctionsStreamingJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ValidateFunctionsStreamingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_ValidateFunctionsStreamingJob_ptr(tmp);
        }
    }
}

impl unique_ptr_CurrentGCInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_47cae(this: *mut Self) {
        Self::reset_CurrentGCInfo_ptr(this, std::ptr::null_mut::<WasmEngine_CurrentGCInfo>());
    }

    #[inline]
    pub unsafe fn reset_CurrentGCInfo_ptr(this: *mut Self, __p: *mut WasmEngine_CurrentGCInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmEngine_CurrentGCInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_CurrentGCInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_IsolateInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_81a4e(this: *mut Self) {
        Self::reset_IsolateInfo_ptr(this, std::ptr::null_mut::<WasmEngine_IsolateInfo>());
    }

    #[inline]
    pub unsafe fn reset_IsolateInfo_ptr(this: *mut Self, __p: *mut WasmEngine_IsolateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmEngine_IsolateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_IsolateInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_LogCodesTask {
    #[inline]
    pub unsafe fn __Cr_dtor_b39f0(this: *mut Self) {
        Self::reset_LogCodesTask_ptr(this, std::ptr::null_mut::<WasmEngine_LogCodesTask>());
    }

    #[inline]
    pub unsafe fn reset_LogCodesTask_ptr(this: *mut Self, __p: *mut WasmEngine_LogCodesTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmEngine_LogCodesTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_LogCodesTask_ptr(tmp);
        }
    }
}

impl unique_ptr_NativeModuleInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_0a5f7(this: *mut Self) {
        Self::reset_NativeModuleInfo_ptr(this, std::ptr::null_mut::<WasmEngine_NativeModuleInfo>());
    }

    #[inline]
    pub unsafe fn reset_NativeModuleInfo_ptr(this: *mut Self, __p: *mut WasmEngine_NativeModuleInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmEngine_NativeModuleInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_NativeModuleInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_DefaultJobHandle {
    #[inline]
    pub unsafe fn __Cr_dtor_fa3ea(this: *mut Self) {
        Self::reset_DefaultJobHandle_ptr(this, std::ptr::null_mut::<DefaultJobHandle>());
    }

    #[inline]
    pub unsafe fn reset_DefaultJobHandle_ptr(this: *mut Self, __p: *mut DefaultJobHandle) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DefaultJobHandle> { _empty: 0, _of: std::marker::PhantomData }
                .call_DefaultJobHandle_ptr(tmp);
        }
    }
}

impl unique_ptr_DefaultJobWorker {
    #[inline]
    pub unsafe fn __Cr_dtor_118c4(this: *mut Self) {
        Self::reset_DefaultJobWorker_ptr(this, std::ptr::null_mut::<DefaultJobWorker>());
    }

    #[inline]
    pub unsafe fn reset_DefaultJobWorker_ptr(this: *mut Self, __p: *mut DefaultJobWorker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DefaultJobWorker> { _empty: 0, _of: std::marker::PhantomData }
                .call_DefaultJobWorker_ptr(tmp);
        }
    }
}

impl unique_ptr_DefaultPlatform {
    #[inline]
    pub unsafe fn __Cr_dtor_b0729(this: *mut Self) {
        Self::reset_DefaultPlatform_ptr(this, std::ptr::null_mut::<DefaultPlatform>());
    }

    #[inline]
    pub unsafe fn reset_DefaultPlatform_ptr(this: *mut Self, __p: *mut DefaultPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DefaultPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_DefaultPlatform_ptr(tmp);
        }
    }
}

impl unique_ptr_WorkerThread {
    #[inline]
    pub unsafe fn __Cr_dtor_88923(this: *mut Self) {
        Self::reset_WorkerThread_ptr(this, std::ptr::null_mut::<DefaultWorkerThreadsTaskRunner_WorkerThread>());
    }

    #[inline]
    pub unsafe fn reset_WorkerThread_ptr(this: *mut Self, __p: *mut DefaultWorkerThreadsTaskRunner_WorkerThread) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DefaultWorkerThreadsTaskRunner_WorkerThread> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_WorkerThread_ptr(tmp);
        }
    }
}

impl unique_ptr_TraceBuffer {
    #[inline]
    pub unsafe fn __Cr_dtor_b5e06(this: *mut Self) {
        Self::reset_TraceBuffer_ptr(this, std::ptr::null_mut::<TraceBuffer>());
    }

    #[inline]
    pub unsafe fn reset_TraceBuffer_ptr(this: *mut Self, __p: *mut TraceBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TraceBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_TraceBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_TraceBufferChunk {
    #[inline]
    pub unsafe fn __Cr_dtor_8a8a6(this: *mut Self) {
        Self::reset_TraceBufferChunk_ptr(this, std::ptr::null_mut::<TraceBufferChunk>());
    }

    #[inline]
    pub unsafe fn reset_TraceBufferChunk_ptr(this: *mut Self, __p: *mut TraceBufferChunk) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TraceBufferChunk> { _empty: 0, _of: std::marker::PhantomData }
                .call_TraceBufferChunk_ptr(tmp);
        }
    }
}

impl unique_ptr_TraceConfig {
    #[inline]
    pub unsafe fn __Cr_dtor_83b9c(this: *mut Self) {
        Self::reset_TraceConfig_ptr(this, std::ptr::null_mut::<TraceConfig>());
    }

    #[inline]
    pub unsafe fn reset_TraceConfig_ptr(this: *mut Self, __p: *mut TraceConfig) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TraceConfig> { _empty: 0, _of: std::marker::PhantomData }
                .call_TraceConfig_ptr(tmp);
        }
    }
}

impl unique_ptr_TraceWriter {
    #[inline]
    pub unsafe fn __Cr_dtor_fd2c6(this: *mut Self) {
        Self::reset_TraceWriter_ptr(this, std::ptr::null_mut::<TraceWriter>());
    }

    #[inline]
    pub unsafe fn reset_TraceWriter_ptr(this: *mut Self, __p: *mut TraceWriter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TraceWriter> { _empty: 0, _of: std::marker::PhantomData }
                .call_TraceWriter_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_TracingController_8df68 {
    #[inline]
    pub unsafe fn __Cr_dtor_a4425(this: *mut Self) {
        Self::__Cr_reset_TracingController_ptr_ddc13(
            this,
            std::ptr::null_mut::<crate::include::libplatform::v8_tracing::TracingController>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_TracingController_ptr_ddc13(
        this: *mut Self,
        __p: *mut crate::include::libplatform::v8_tracing::TracingController,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::include::libplatform::v8_tracing::TracingController> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_TracingController_ptr_const_6fc07(tmp);
        }
    }
}

impl unique_ptr_Sampler {
    #[inline]
    pub unsafe fn __Cr_dtor_d6fa4(this: *mut Self) { Self::reset_Sampler_ptr(this, std::ptr::null_mut::<Sampler>()); }

    #[inline]
    pub unsafe fn reset_Sampler_ptr(this: *mut Self, __p: *mut Sampler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Sampler> { _empty: 0, _of: std::marker::PhantomData }.call_Sampler_ptr(tmp);
        }
    }
}

impl unique_ptr_TracedValue {
    #[inline]
    pub unsafe fn __Cr_dtor_88377(this: *mut Self) {
        Self::reset_TracedValue_ptr(this, std::ptr::null_mut::<TracedValue>());
    }

    #[inline]
    pub unsafe fn reset_TracedValue_ptr(this: *mut Self, __p: *mut TracedValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TracedValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_TracedValue_ptr(tmp);
        }
    }
}

impl unique_ptr_Notification {
    #[inline]
    pub unsafe fn __Cr_dtor_2b7e1(this: *mut Self) {
        Self::reset_Notification_ptr(this, std::ptr::null_mut::<Notification>());
    }

    #[inline]
    pub unsafe fn reset_Notification_ptr(this: *mut Self, __p: *mut Notification) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Notification> { _empty: 0, _of: std::marker::PhantomData }
                .call_Notification_ptr(tmp);
        }
    }
}

impl unique_ptr_PreSerialized {
    #[inline]
    pub unsafe fn __Cr_dtor_ca97e(this: *mut Self) {
        Self::reset_PreSerialized_ptr(this, std::ptr::null_mut::<PreSerialized>());
    }

    #[inline]
    pub unsafe fn reset_PreSerialized_ptr(this: *mut Self, __p: *mut PreSerialized) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PreSerialized> { _empty: 0, _of: std::marker::PhantomData }
                .call_PreSerialized_ptr(tmp);
        }
    }
}

impl unique_ptr_ProtocolError {
    #[inline]
    pub unsafe fn __Cr_dtor_a85d1(this: *mut Self) {
        Self::reset_ProtocolError_ptr(this, std::ptr::null_mut::<ProtocolError>());
    }

    #[inline]
    pub unsafe fn reset_ProtocolError_ptr(this: *mut Self, __p: *mut ProtocolError) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProtocolError> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProtocolError_ptr(tmp);
        }
    }
}

impl unique_ptr_Response {
    #[inline]
    pub unsafe fn __Cr_dtor_68647(this: *mut Self) { Self::reset_Response_ptr(this, std::ptr::null_mut::<Response>()); }

    #[inline]
    pub unsafe fn reset_Response_ptr(this: *mut Self, __p: *mut Response) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Response> { _empty: 0, _of: std::marker::PhantomData }.call_Response_ptr(tmp);
        }
    }
}

impl unique_ptr_WeakPtr {
    #[inline]
    pub unsafe fn __Cr_dtor_bf022(this: *mut Self) {
        Self::reset_WeakPtr_ptr(this, std::ptr::null_mut::<DomainDispatcher_WeakPtr>());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_cfcc1(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_WeakPtr_ptr(this, std::ptr::null_mut::<DomainDispatcher_WeakPtr>());
        this
    }

    #[inline]
    pub unsafe fn reset_WeakPtr_ptr(this: *mut Self, __p: *mut DomainDispatcher_WeakPtr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DomainDispatcher_WeakPtr> { _empty: 0, _of: std::marker::PhantomData }
                .call_WeakPtr_ptr(tmp);
        }
    }
}

impl unique_ptr_IncomingDeferredMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_b8935(this: *mut Self) {
        Self::reset_IncomingDeferredMessage_ptr(this, std::ptr::null_mut::<IncomingDeferredMessage>());
    }

    #[inline]
    pub unsafe fn reset_IncomingDeferredMessage_ptr(this: *mut Self, __p: *mut IncomingDeferredMessage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IncomingDeferredMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_IncomingDeferredMessage_ptr(tmp);
        }
    }
}

impl unique_ptr_OutgoingDeferredMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_dc596(this: *mut Self) {
        Self::reset_OutgoingDeferredMessage_ptr(this, std::ptr::null_mut::<OutgoingDeferredMessage>());
    }

    #[inline]
    pub unsafe fn reset_OutgoingDeferredMessage_ptr(this: *mut Self, __p: *mut OutgoingDeferredMessage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OutgoingDeferredMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_OutgoingDeferredMessage_ptr(tmp);
        }
    }
}

impl unique_ptr_ParserHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_60eb5(this: *mut Self) {
        Self::reset_ParserHandler_ptr(this, std::ptr::null_mut::<ParserHandler>());
    }

    #[inline]
    pub unsafe fn reset_ParserHandler_ptr(this: *mut Self, __p: *mut ParserHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParserHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParserHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_BigIntMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_da542(this: *mut Self) {
        Self::reset_BigIntMirror_ptr(this, std::ptr::null_mut::<BigIntMirror>());
    }

    #[inline]
    pub unsafe fn reset_BigIntMirror_ptr(this: *mut Self, __p: *mut BigIntMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BigIntMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_BigIntMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_EmptyStringBuffer {
    #[inline]
    pub unsafe fn __Cr_dtor_1f9d0(this: *mut Self) {
        Self::reset_EmptyStringBuffer_ptr(this, std::ptr::null_mut::<EmptyStringBuffer>());
    }

    #[inline]
    pub unsafe fn reset_EmptyStringBuffer_ptr(this: *mut Self, __p: *mut EmptyStringBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmptyStringBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_EmptyStringBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_FunctionMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_aa57c(this: *mut Self) {
        Self::reset_FunctionMirror_ptr(this, std::ptr::null_mut::<FunctionMirror>());
    }

    #[inline]
    pub unsafe fn reset_FunctionMirror_ptr(this: *mut Self, __p: *mut FunctionMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FunctionMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_FunctionMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_HeapSnapshotProgress {
    #[inline]
    pub unsafe fn __Cr_dtor_f2bf5(this: *mut Self) {
        Self::reset_HeapSnapshotProgress_ptr(this, std::ptr::null_mut::<HeapSnapshotProgress>());
    }

    #[inline]
    pub unsafe fn reset_HeapSnapshotProgress_ptr(this: *mut Self, __p: *mut HeapSnapshotProgress) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<HeapSnapshotProgress> { _empty: 0, _of: std::marker::PhantomData }
                .call_HeapSnapshotProgress_ptr(tmp);
        }
    }
}

impl unique_ptr_InspectableHeapObject {
    #[inline]
    pub unsafe fn __Cr_dtor_6c764(this: *mut Self) {
        Self::reset_InspectableHeapObject_ptr(this, std::ptr::null_mut::<InspectableHeapObject>());
    }

    #[inline]
    pub unsafe fn reset_InspectableHeapObject_ptr(this: *mut Self, __p: *mut InspectableHeapObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InspectableHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_InspectableHeapObject_ptr(tmp);
        }
    }
}

impl unique_ptr_LocationMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_6e8d5(this: *mut Self) {
        Self::reset_LocationMirror_ptr(this, std::ptr::null_mut::<LocationMirror>());
    }

    #[inline]
    pub unsafe fn reset_LocationMirror_ptr(this: *mut Self, __p: *mut LocationMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LocationMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_LocationMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_NumberMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_62b6d(this: *mut Self) {
        Self::reset_NumberMirror_ptr(this, std::ptr::null_mut::<NumberMirror>());
    }

    #[inline]
    pub unsafe fn reset_NumberMirror_ptr(this: *mut Self, __p: *mut NumberMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NumberMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_NumberMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_61e4c(this: *mut Self) {
        Self::reset_ObjectMirror_ptr(this, std::ptr::null_mut::<ObjectMirror>());
    }

    #[inline]
    pub unsafe fn reset_ObjectMirror_ptr(this: *mut Self, __p: *mut ObjectMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_PrimitiveValueMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_a0a65(this: *mut Self) {
        Self::reset_PrimitiveValueMirror_ptr(this, std::ptr::null_mut::<PrimitiveValueMirror>());
    }

    #[inline]
    pub unsafe fn reset_PrimitiveValueMirror_ptr(this: *mut Self, __p: *mut PrimitiveValueMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PrimitiveValueMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_PrimitiveValueMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_StringBuffer16 {
    #[inline]
    pub unsafe fn __Cr_dtor_d1570(this: *mut Self) {
        Self::reset_StringBuffer16_ptr(this, std::ptr::null_mut::<StringBuffer16>());
    }

    #[inline]
    pub unsafe fn reset_StringBuffer16_ptr(this: *mut Self, __p: *mut StringBuffer16) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringBuffer16> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringBuffer16_ptr(tmp);
        }
    }
}

impl unique_ptr_StringBuffer8 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff610(this: *mut Self) {
        Self::reset_StringBuffer8_ptr(this, std::ptr::null_mut::<StringBuffer8>());
    }

    #[inline]
    pub unsafe fn reset_StringBuffer8_ptr(this: *mut Self, __p: *mut StringBuffer8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringBuffer8> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringBuffer8_ptr(tmp);
        }
    }
}

impl unique_ptr_SymbolMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_48445(this: *mut Self) {
        Self::reset_SymbolMirror_ptr(this, std::ptr::null_mut::<SymbolMirror>());
    }

    #[inline]
    pub unsafe fn reset_SymbolMirror_ptr(this: *mut Self, __p: *mut SymbolMirror) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SymbolMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_SymbolMirror_ptr(tmp);
        }
    }
}

impl unique_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn __Cr_dtor_46012(this: *mut Self) {
        Self::reset_AsyncStackTrace_ptr(this, std::ptr::null_mut::<AsyncStackTrace>());
    }

    #[inline]
    pub unsafe fn reset_AsyncStackTrace_ptr(this: *mut Self, __p: *mut AsyncStackTrace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AsyncStackTrace> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncStackTrace_ptr(tmp);
        }
    }
}

impl unique_ptr_DeepSerializationResult {
    #[inline]
    pub unsafe fn __Cr_dtor_a44ff(this: *mut Self) {
        Self::reset_DeepSerializationResult_ptr(this, std::ptr::null_mut::<DeepSerializationResult>());
    }

    #[inline]
    pub unsafe fn reset_DeepSerializationResult_ptr(this: *mut Self, __p: *mut DeepSerializationResult) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeepSerializationResult> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeepSerializationResult_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DeepSerializedValue_a42c1 {
    #[inline]
    pub unsafe fn __Cr_dtor_13a1d(this: *mut Self) {
        Self::__Cr_reset_DeepSerializedValue_ptr_db83a(this, std::ptr::null_mut::<DeepSerializedValue>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_DeepSerializedValue_ptr_db83a(this: *mut Self, __p: *mut DeepSerializedValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeepSerializedValue> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_DeepSerializedValue_ptr_const_81b43(tmp);
        }
    }
}

impl unique_ptr_ProtocolPromiseHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_bca00(this: *mut Self) {
        Self::reset_ProtocolPromiseHandler_ptr(this, std::ptr::null_mut::<InjectedScript_ProtocolPromiseHandler>());
    }

    #[inline]
    pub unsafe fn reset_ProtocolPromiseHandler_ptr(this: *mut Self, __p: *mut InjectedScript_ProtocolPromiseHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InjectedScript_ProtocolPromiseHandler> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ProtocolPromiseHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_InspectedContext {
    #[inline]
    pub unsafe fn __Cr_dtor_482c4(this: *mut Self) {
        Self::reset_InspectedContext_ptr(this, std::ptr::null_mut::<InspectedContext>());
    }

    #[inline]
    pub unsafe fn reset_InspectedContext_ptr(this: *mut Self, __p: *mut InspectedContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InspectedContext> { _empty: 0, _of: std::marker::PhantomData }
                .call_InspectedContext_ptr(tmp);
        }
    }
}

impl unique_ptr_ContextCollectedCallbacks {
    #[inline]
    pub unsafe fn __Cr_dtor_4c642(this: *mut Self) {
        Self::reset_ContextCollectedCallbacks_ptr(
            this,
            std::ptr::null_mut::<InspectedContext_ContextCollectedCallbacks>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ContextCollectedCallbacks_ptr(
        this: *mut Self,
        __p: *mut InspectedContext_ContextCollectedCallbacks,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InspectedContext_ContextCollectedCallbacks> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ContextCollectedCallbacks_ptr(tmp);
        }
    }
}

impl unique_ptr_CommandLineAPIScope {
    #[inline]
    pub unsafe fn __Cr_dtor_99992(this: *mut Self) {
        Self::reset_CommandLineAPIScope_ptr(this, std::ptr::null_mut::<V8Console_CommandLineAPIScope>());
    }

    #[inline]
    pub unsafe fn reset_CommandLineAPIScope_ptr(this: *mut Self, __p: *mut V8Console_CommandLineAPIScope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8Console_CommandLineAPIScope> { _empty: 0, _of: std::marker::PhantomData }
                .call_CommandLineAPIScope_ptr(tmp);
        }
    }
}

impl unique_ptr_V8ConsoleAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_0eeda(this: *mut Self) {
        Self::reset_V8ConsoleAgentImpl_ptr(this, std::ptr::null_mut::<V8ConsoleAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8ConsoleAgentImpl_ptr(this: *mut Self, __p: *mut V8ConsoleAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8ConsoleAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8ConsoleAgentImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_f7123(this: *mut Self) {
        Self::reset_V8ConsoleMessage_ptr(this, std::ptr::null_mut::<V8ConsoleMessage>());
    }

    #[inline]
    pub unsafe fn reset_V8ConsoleMessage_ptr(this: *mut Self, __p: *mut V8ConsoleMessage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8ConsoleMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8ConsoleMessage_ptr(tmp);
        }
    }
}

impl unique_ptr_V8ConsoleMessageStorage {
    #[inline]
    pub unsafe fn __Cr_dtor_176c7(this: *mut Self) {
        Self::reset_V8ConsoleMessageStorage_ptr(this, std::ptr::null_mut::<V8ConsoleMessageStorage>());
    }

    #[inline]
    pub unsafe fn reset_V8ConsoleMessageStorage_ptr(this: *mut Self, __p: *mut V8ConsoleMessageStorage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8ConsoleMessageStorage> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8ConsoleMessageStorage_ptr(tmp);
        }
    }
}

impl unique_ptr_V8Debugger {
    #[inline]
    pub unsafe fn __Cr_dtor_6a66e(this: *mut Self) {
        Self::reset_V8Debugger_ptr(this, std::ptr::null_mut::<V8Debugger>());
    }

    #[inline]
    pub unsafe fn reset_V8Debugger_ptr(this: *mut Self, __p: *mut V8Debugger) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8Debugger> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8Debugger_ptr(tmp);
        }
    }
}

impl unique_ptr_V8DebuggerAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_d9835(this: *mut Self) {
        Self::reset_V8DebuggerAgentImpl_ptr(this, std::ptr::null_mut::<V8DebuggerAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8DebuggerAgentImpl_ptr(this: *mut Self, __p: *mut V8DebuggerAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8DebuggerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8DebuggerAgentImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn __Cr_dtor_d4bac(this: *mut Self) {
        Self::reset_V8DebuggerScript_ptr(this, std::ptr::null_mut::<V8DebuggerScript>());
    }

    #[inline]
    pub unsafe fn reset_V8DebuggerScript_ptr(this: *mut Self, __p: *mut V8DebuggerScript) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8DebuggerScript> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8DebuggerScript_ptr(tmp);
        }
    }
}

impl unique_ptr_V8HeapProfilerAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_3b130(this: *mut Self) {
        Self::reset_V8HeapProfilerAgentImpl_ptr(this, std::ptr::null_mut::<V8HeapProfilerAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8HeapProfilerAgentImpl_ptr(this: *mut Self, __p: *mut V8HeapProfilerAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8HeapProfilerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8HeapProfilerAgentImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_GCTask_59481 {
    #[inline]
    pub unsafe fn __Cr_dtor_8649e(this: *mut Self) {
        Self::__Cr_reset_GCTask_ptr_6594b(this, std::ptr::null_mut::<V8HeapProfilerAgentImpl_GCTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_GCTask_ptr_6594b(this: *mut Self, __p: *mut V8HeapProfilerAgentImpl_GCTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8HeapProfilerAgentImpl_GCTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_GCTask_ptr_const_b422f(tmp);
        }
    }
}

impl unique_ptr_HeapSnapshotTask {
    #[inline]
    pub unsafe fn __Cr_dtor_e7742(this: *mut Self) {
        Self::reset_HeapSnapshotTask_ptr(this, std::ptr::null_mut::<V8HeapProfilerAgentImpl_HeapSnapshotTask>());
    }

    #[inline]
    pub unsafe fn reset_HeapSnapshotTask_ptr(this: *mut Self, __p: *mut V8HeapProfilerAgentImpl_HeapSnapshotTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8HeapProfilerAgentImpl_HeapSnapshotTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_HeapSnapshotTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CancelToken {
    #[inline]
    pub unsafe fn __Cr_dtor_c3e35(this: *mut Self) {
        Self::reset_CancelToken_ptr(this, std::ptr::null_mut::<V8InspectorImpl_EvaluateScope_CancelToken>());
    }

    #[inline]
    pub unsafe fn reset_CancelToken_ptr(this: *mut Self, __p: *mut V8InspectorImpl_EvaluateScope_CancelToken) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8InspectorImpl_EvaluateScope_CancelToken> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_CancelToken_ptr(tmp);
        }
    }
}

impl unique_ptr_TerminateTask {
    #[inline]
    pub unsafe fn __Cr_dtor_be8f8(this: *mut Self) {
        Self::reset_TerminateTask_ptr(this, std::ptr::null_mut::<V8InspectorImpl_EvaluateScope_TerminateTask>());
    }

    #[inline]
    pub unsafe fn reset_TerminateTask_ptr(this: *mut Self, __p: *mut V8InspectorImpl_EvaluateScope_TerminateTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8InspectorImpl_EvaluateScope_TerminateTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TerminateTask_ptr(tmp);
        }
    }
}

impl unique_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn __Cr_dtor_599d0(this: *mut Self) {
        Self::reset_V8InspectorSession_ptr(this, std::ptr::null_mut::<V8InspectorSession>());
    }

    #[inline]
    pub unsafe fn reset_V8InspectorSession_ptr(this: *mut Self, __p: *mut V8InspectorSession) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8InspectorSession> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8InspectorSession_ptr(tmp);
        }
    }
}

impl unique_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_2ad3a(this: *mut Self) {
        Self::reset_V8InspectorSessionImpl_ptr(this, std::ptr::null_mut::<V8InspectorSessionImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8InspectorSessionImpl_ptr(this: *mut Self, __p: *mut V8InspectorSessionImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8InspectorSessionImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8ProfilerAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_1f9d9(this: *mut Self) {
        Self::reset_V8ProfilerAgentImpl_ptr(this, std::ptr::null_mut::<V8ProfilerAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8ProfilerAgentImpl_ptr(this: *mut Self, __p: *mut V8ProfilerAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8ProfilerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8ProfilerAgentImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8RuntimeAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_6161c(this: *mut Self) {
        Self::reset_V8RuntimeAgentImpl_ptr(this, std::ptr::null_mut::<V8RuntimeAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8RuntimeAgentImpl_ptr(this: *mut Self, __p: *mut V8RuntimeAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8RuntimeAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8RuntimeAgentImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8SchemaAgentImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_e7f77(this: *mut Self) {
        Self::reset_V8SchemaAgentImpl_ptr(this, std::ptr::null_mut::<V8SchemaAgentImpl>());
    }

    #[inline]
    pub unsafe fn reset_V8SchemaAgentImpl_ptr(this: *mut Self, __p: *mut V8SchemaAgentImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8SchemaAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8SchemaAgentImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_V8StackTrace {
    #[inline]
    pub unsafe fn __Cr_dtor_fee37(this: *mut Self) {
        Self::reset_V8StackTrace_ptr(this, std::ptr::null_mut::<V8StackTrace>());
    }

    #[inline]
    pub unsafe fn reset_V8StackTrace_ptr(this: *mut Self, __p: *mut V8StackTrace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8StackTrace> { _empty: 0, _of: std::marker::PhantomData }
                .call_V8StackTrace_ptr(tmp);
        }
    }
}

impl unique_ptr_BinaryValue {
    #[inline]
    pub unsafe fn __Cr_dtor_9d61a(this: *mut Self) {
        Self::reset_BinaryValue_ptr(this, std::ptr::null_mut::<BinaryValue>());
    }

    #[inline]
    pub unsafe fn reset_BinaryValue_ptr(this: *mut Self, __p: *mut BinaryValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BinaryValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_BinaryValue_ptr(tmp);
        }
    }
}

impl unique_ptr_ConsoleMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_16c9a(this: *mut Self) {
        Self::reset_ConsoleMessage_ptr(this, std::ptr::null_mut::<ConsoleMessage>());
    }

    #[inline]
    pub unsafe fn reset_ConsoleMessage_ptr(this: *mut Self, __p: *mut ConsoleMessage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConsoleMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConsoleMessage_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_9092a {
    #[inline]
    pub unsafe fn __Cr_dtor_bd9ad(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_b5cb8(this, std::ptr::null_mut::<DomainDispatcherImpl>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_b5cb8(this: *mut Self, __p: *mut DomainDispatcherImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DomainDispatcherImpl> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_DomainDispatcherImpl_ptr_const_9f4a0(tmp);
        }
    }
}

impl unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn __Cr_dtor_aba4b(this: *mut Self) {
        Self::reset_BreakLocation_ptr(this, std::ptr::null_mut::<BreakLocation>());
    }

    #[inline]
    pub unsafe fn reset_BreakLocation_ptr(this: *mut Self, __p: *mut BreakLocation) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BreakLocation> { _empty: 0, _of: std::marker::PhantomData }
                .call_BreakLocation_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_CallFrame_bd9ae {
    #[inline]
    pub unsafe fn __Cr_dtor_e0c26(this: *mut Self) {
        Self::__Cr_reset_CallFrame_ptr_476a8(this, std::ptr::null_mut::<CallFrame>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_CallFrame_ptr_476a8(this: *mut Self, __p: *mut CallFrame) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallFrame> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_CallFrame_ptr_const_88e1f(tmp);
        }
    }
}

impl unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn __Cr_dtor_0847f(this: *mut Self) {
        Self::reset_DebugSymbols_ptr(this, std::ptr::null_mut::<DebugSymbols>());
    }

    #[inline]
    pub unsafe fn reset_DebugSymbols_ptr(this: *mut Self, __p: *mut DebugSymbols) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugSymbols> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugSymbols_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_dc3f1 {
    #[inline]
    pub unsafe fn __Cr_dtor_4950f(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_38fd0(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_38fd0(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DomainDispatcherImpl_ptr_const_61a55(tmp);
        }
    }
}

impl unique_ptr_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn __Cr_dtor_9c7f9(this: *mut Self) {
        Self::reset_ResolvedBreakpoint_ptr(this, std::ptr::null_mut::<ResolvedBreakpoint>());
    }

    #[inline]
    pub unsafe fn reset_ResolvedBreakpoint_ptr(this: *mut Self, __p: *mut ResolvedBreakpoint) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ResolvedBreakpoint> { _empty: 0, _of: std::marker::PhantomData }
                .call_ResolvedBreakpoint_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_SearchMatch_f5056 {
    #[inline]
    pub unsafe fn __Cr_dtor_55797(this: *mut Self) {
        Self::__Cr_reset_SearchMatch_ptr_352e1(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Debugger::SearchMatch>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_SearchMatch_ptr_352e1(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Debugger::SearchMatch,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Debugger::SearchMatch> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_SearchMatch_ptr_const_b4304(tmp);
        }
    }
}

impl unique_ptr_FundamentalValue {
    #[inline]
    pub unsafe fn __Cr_dtor_90028(this: *mut Self) {
        Self::reset_FundamentalValue_ptr(this, std::ptr::null_mut::<FundamentalValue>());
    }

    #[inline]
    pub unsafe fn reset_FundamentalValue_ptr(this: *mut Self, __p: *mut FundamentalValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FundamentalValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_FundamentalValue_ptr(tmp);
        }
    }
}

impl unique_ptr_CollectGarbageCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_206e7(this: *mut Self) {
        Self::reset_CollectGarbageCallback_ptr(this, std::ptr::null_mut::<Backend_CollectGarbageCallback>());
    }

    #[inline]
    pub unsafe fn reset_CollectGarbageCallback_ptr(this: *mut Self, __p: *mut Backend_CollectGarbageCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_CollectGarbageCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_CollectGarbageCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_TakeHeapSnapshotCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_290d8(this: *mut Self) {
        Self::reset_TakeHeapSnapshotCallback_ptr(this, std::ptr::null_mut::<Backend_TakeHeapSnapshotCallback>());
    }

    #[inline]
    pub unsafe fn reset_TakeHeapSnapshotCallback_ptr(this: *mut Self, __p: *mut Backend_TakeHeapSnapshotCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_TakeHeapSnapshotCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_TakeHeapSnapshotCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CollectGarbageCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_00176(this: *mut Self) {
        Self::reset_CollectGarbageCallbackImpl_ptr(this, std::ptr::null_mut::<CollectGarbageCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_CollectGarbageCallbackImpl_ptr(this: *mut Self, __p: *mut CollectGarbageCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CollectGarbageCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_CollectGarbageCallbackImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_4dfe4 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d535(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_e1082(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_e1082(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DomainDispatcherImpl_ptr_const_6bd92(tmp);
        }
    }
}

impl unique_ptr_TakeHeapSnapshotCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_98a66(this: *mut Self) {
        Self::reset_TakeHeapSnapshotCallbackImpl_ptr(this, std::ptr::null_mut::<TakeHeapSnapshotCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_TakeHeapSnapshotCallbackImpl_ptr(this: *mut Self, __p: *mut TakeHeapSnapshotCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TakeHeapSnapshotCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_TakeHeapSnapshotCallbackImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_d24ed {
    #[inline]
    pub unsafe fn __Cr_dtor_10701(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_8012f(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_8012f(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DomainDispatcherImpl_ptr_const_9c118(tmp);
        }
    }
}

impl unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn __Cr_dtor_4c9bf(this: *mut Self) {
        Self::reset_ScriptCoverage_ptr(this, std::ptr::null_mut::<ScriptCoverage>());
    }

    #[inline]
    pub unsafe fn reset_ScriptCoverage_ptr(this: *mut Self, __p: *mut ScriptCoverage) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptCoverage> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScriptCoverage_ptr(tmp);
        }
    }
}

impl unique_ptr_AwaitPromiseCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_6cada(this: *mut Self) {
        Self::reset_AwaitPromiseCallbackImpl_ptr(this, std::ptr::null_mut::<AwaitPromiseCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_AwaitPromiseCallbackImpl_ptr(this: *mut Self, __p: *mut AwaitPromiseCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AwaitPromiseCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_AwaitPromiseCallbackImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_d3ac0(this: *mut Self) {
        Self::reset_AwaitPromiseCallback_ptr(this, std::ptr::null_mut::<Backend_AwaitPromiseCallback>());
    }

    #[inline]
    pub unsafe fn reset_AwaitPromiseCallback_ptr(this: *mut Self, __p: *mut Backend_AwaitPromiseCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_AwaitPromiseCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_AwaitPromiseCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_bd513(this: *mut Self) {
        Self::reset_CallFunctionOnCallback_ptr(this, std::ptr::null_mut::<Backend_CallFunctionOnCallback>());
    }

    #[inline]
    pub unsafe fn reset_CallFunctionOnCallback_ptr(this: *mut Self, __p: *mut Backend_CallFunctionOnCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_CallFunctionOnCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallFunctionOnCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_2c63d(this: *mut Self) {
        Self::reset_EvaluateCallback_ptr(this, std::ptr::null_mut::<Backend_EvaluateCallback>());
    }

    #[inline]
    pub unsafe fn reset_EvaluateCallback_ptr(this: *mut Self, __p: *mut Backend_EvaluateCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_EvaluateCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_EvaluateCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_RunScriptCallback {
    #[inline]
    pub unsafe fn __Cr_dtor_2fac7(this: *mut Self) {
        Self::reset_RunScriptCallback_ptr(this, std::ptr::null_mut::<Backend_RunScriptCallback>());
    }

    #[inline]
    pub unsafe fn reset_RunScriptCallback_ptr(this: *mut Self, __p: *mut Backend_RunScriptCallback) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Backend_RunScriptCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_RunScriptCallback_ptr(tmp);
        }
    }
}

impl unique_ptr_CallFunctionOnCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_8e5fe(this: *mut Self) {
        Self::reset_CallFunctionOnCallbackImpl_ptr(this, std::ptr::null_mut::<CallFunctionOnCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_CallFunctionOnCallbackImpl_ptr(this: *mut Self, __p: *mut CallFunctionOnCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallFunctionOnCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallFunctionOnCallbackImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_f1857 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b2a0(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_dfc79(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_dfc79(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DomainDispatcherImpl_ptr_const_12495(tmp);
        }
    }
}

impl unique_ptr_EvaluateCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_52cca(this: *mut Self) {
        Self::reset_EvaluateCallbackImpl_ptr(this, std::ptr::null_mut::<EvaluateCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_EvaluateCallbackImpl_ptr(this: *mut Self, __p: *mut EvaluateCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EvaluateCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_EvaluateCallbackImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_ExecutionContextDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_7e8cc(this: *mut Self) {
        Self::reset_ExecutionContextDescription_ptr(this, std::ptr::null_mut::<ExecutionContextDescription>());
    }

    #[inline]
    pub unsafe fn reset_ExecutionContextDescription_ptr(this: *mut Self, __p: *mut ExecutionContextDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExecutionContextDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExecutionContextDescription_ptr(tmp);
        }
    }
}

impl unique_ptr_InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn __Cr_dtor_7ee61(this: *mut Self) {
        Self::reset_InternalPropertyDescriptor_ptr(this, std::ptr::null_mut::<InternalPropertyDescriptor>());
    }

    #[inline]
    pub unsafe fn reset_InternalPropertyDescriptor_ptr(this: *mut Self, __p: *mut InternalPropertyDescriptor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InternalPropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_InternalPropertyDescriptor_ptr(tmp);
        }
    }
}

impl unique_ptr_PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn __Cr_dtor_7cc39(this: *mut Self) {
        Self::reset_PrivatePropertyDescriptor_ptr(this, std::ptr::null_mut::<PrivatePropertyDescriptor>());
    }

    #[inline]
    pub unsafe fn reset_PrivatePropertyDescriptor_ptr(this: *mut Self, __p: *mut PrivatePropertyDescriptor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PrivatePropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_PrivatePropertyDescriptor_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_PropertyDescriptor_dfb65 {
    #[inline]
    pub unsafe fn __Cr_dtor_c4f12(this: *mut Self) {
        Self::__Cr_reset_PropertyDescriptor_ptr_b7fbe(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Runtime::PropertyDescriptor>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_PropertyDescriptor_ptr_b7fbe(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Runtime::PropertyDescriptor,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Runtime::PropertyDescriptor> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_PropertyDescriptor_ptr_const_ef003(tmp);
        }
    }
}

impl unique_ptr_RunScriptCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_f2798(this: *mut Self) {
        Self::reset_RunScriptCallbackImpl_ptr(this, std::ptr::null_mut::<RunScriptCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_RunScriptCallbackImpl_ptr(this: *mut Self, __p: *mut RunScriptCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunScriptCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_RunScriptCallbackImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_TerminateExecutionCallbackImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_f0333(this: *mut Self) {
        Self::reset_TerminateExecutionCallbackImpl_ptr(this, std::ptr::null_mut::<TerminateExecutionCallbackImpl>());
    }

    #[inline]
    pub unsafe fn reset_TerminateExecutionCallbackImpl_ptr(this: *mut Self, __p: *mut TerminateExecutionCallbackImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TerminateExecutionCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_TerminateExecutionCallbackImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Domain_886c1 {
    #[inline]
    pub unsafe fn __Cr_dtor_71474(this: *mut Self) {
        Self::__Cr_reset_Domain_ptr_a61f8(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Schema::Domain>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_Domain_ptr_a61f8(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Schema::Domain,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Schema::Domain> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_Domain_ptr_const_5ca49(tmp);
        }
    }
}

impl __Cr_unique_ptr_DomainDispatcherImpl_4747e {
    #[inline]
    pub unsafe fn __Cr_dtor_b7d9e(this: *mut Self) {
        Self::__Cr_reset_DomainDispatcherImpl_ptr_88d9c(
            this,
            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_DomainDispatcherImpl_ptr_88d9c(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_DomainDispatcherImpl_ptr_const_5939e(tmp);
        }
    }
}

impl unique_ptr_StringValue {
    #[inline]
    pub unsafe fn __Cr_dtor_56d73(this: *mut Self) {
        Self::reset_StringValue_ptr(this, std::ptr::null_mut::<StringValue>());
    }

    #[inline]
    pub unsafe fn reset_StringValue_ptr(this: *mut Self, __p: *mut StringValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringValue_ptr(tmp);
        }
    }
}

impl rt::Destroy for __Cr_unique_ptr_i8_ptr_array_36965 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_i8_ptr_array_36965) {
        __Cr_unique_ptr_i8_ptr_array_36965::__Cr_dtor_1d923(this)
    }
}

impl rt::Destroy for unique_ptr_u16_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u16_array) { unique_ptr_u16_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for __Cr_unique_ptr_i8_ptr_array_deb9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_i8_ptr_array_deb9d) {
        __Cr_unique_ptr_i8_ptr_array_deb9d::__Cr_dtor_1d923(this)
    }
}

impl rt::Destroy for unique_ptr_const_i8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_const_i8_array) { unique_ptr_const_i8_array::__Cr_dtor_a338f(this) }
}

impl rt::Destroy for unique_ptr_u8_ptr_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u8_ptr_array) { unique_ptr_u8_ptr_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_const_u8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_const_u8_array) { unique_ptr_const_u8_array::__Cr_dtor_a338f(this) }
}

impl rt::Destroy for unique_ptr_i32_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i32_array) { unique_ptr_i32_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_atomic_bool_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_atomic_bool_array) { unique_ptr_atomic_bool_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_atomic_u32_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_atomic_u32_array) { unique_ptr_atomic_u32_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_atomic_WellKnownImport_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_atomic_WellKnownImport_array) {
        unique_ptr_atomic_WellKnownImport_array::__Cr_dtor_1d923(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_55b7_f55b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_55b7_f55b7) { __Cr_unique_ptr_55b7_f55b7::__Cr_dtor_67e15(this) }
}

impl rt::Destroy for unique_ptr_u8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u8_array) { unique_ptr_u8_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_u32_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u32_array) { unique_ptr_u32_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for __Cr_unique_ptr_5c72d<Platform_Deleter, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_5c72d<Platform_Deleter, usize>) {
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(this)
    }
}

impl rt::Destroy for unique_ptr_Label_ptr_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Label_ptr_array) { unique_ptr_Label_ptr_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_OptimizingCompileTaskState_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OptimizingCompileTaskState_array) {
        unique_ptr_OptimizingCompileTaskState_array::__Cr_dtor_2006b(this)
    }
}

impl rt::Destroy for unique_ptr_WasmCodePointer_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmCodePointer_array) {
        unique_ptr_WasmCodePointer_array::__Cr_dtor_1d923(this)
    }
}

impl rt::Destroy for unique_ptr_CallSiteFeedback_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallSiteFeedback_array) {
        unique_ptr_CallSiteFeedback_array::__Cr_dtor_67e15(this)
    }
}

impl rt::Destroy for unique_ptr_Value_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Value_array) { unique_ptr_Value_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_Unit_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Unit_array) { unique_ptr_Unit_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_ValueType_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ValueType_array) { unique_ptr_ValueType_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_WasmCode_ptr_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmCode_ptr_array) { unique_ptr_WasmCode_ptr_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_WasmCodeRange_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmCodeRange_array) {
        unique_ptr_WasmCodeRange_array::__Cr_dtor_1d923(this)
    }
}

impl rt::Destroy for unique_ptr_WasmDeoptEntry_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmDeoptEntry_array) {
        unique_ptr_WasmDeoptEntry_array::__Cr_dtor_1d923(this)
    }
}

impl unique_ptr_i8_array {
    #[inline]
    pub unsafe fn new_default_delete_i8_array_0(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<i8>(), _of: std::marker::PhantomData }
    }
}

impl __Cr_unique_ptr_5c72d<Platform_Deleter, usize> {
    #[inline]
    pub unsafe fn new_Deleter_0(p1: *mut rt::c_void, __deleter: Platform_Deleter) -> Self {
        Self { __ptr_: std::ptr::null_mut::<usize>(), __deleter_: __deleter }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b0c75(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_0855b(this, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }

    #[inline]
    pub unsafe fn reset_usize_ptr_0(this: *mut Self, __ptr: *mut usize) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            (*this).__deleter_.call(tmp);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_0855b(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<usize>();
        if !tmp.is_null() {
            (*this).__deleter_.call(tmp);
        }
    }
}

impl unique_ptr_3449 {
    #[inline]
    pub unsafe fn new_unique_ptr_3449_ref(__u: *mut Self) -> Self {
        Self { __ptr_: Self::release(__u), __deleter_: __bucket_list_deallocator_417e::new(Self::get_deleter(__u)) }
    }
}

impl unique_ptr_OptimizingCompileTaskState_array {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_OptimizingCompileTaskState_array_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        Self::reset_OptimizingCompileTaskState_ptr_0(this, Self::__Cr_release_abd2b(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2006b(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_9479c(this, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn reset_OptimizingCompileTaskState_ptr_0(this: *mut Self, __ptr: *mut OptimizingCompileTaskState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __Cr_default_delete_c09b7::<[OptimizingCompileTaskState; 0]> { _empty: 0, _of: std::marker::PhantomData }
                .call_OptimizingCompileTaskState_0(tmp);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_9479c(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<OptimizingCompileTaskState>();
        if !tmp.is_null() {
            __Cr_default_delete_c09b7::<[OptimizingCompileTaskState; 0]> { _empty: 0, _of: std::marker::PhantomData }
                .call_OptimizingCompileTaskState_0(tmp);
        }
    }
}

impl unique_ptr_const_u8_array {
    #[inline]
    pub unsafe fn new_u8_array_4f44(__u: *mut unique_ptr_u8_array) -> Self {
        let this = Self { __ptr_: unique_ptr_u8_array::__Cr_release_abd2b(__u), _of: std::marker::PhantomData };
        _ = __Cr_default_delete_c09b7::<[u8; 0]>::new_u8_0(*unique_ptr_u8_array::get_deleter(__u));
        this
    }
}

#[inline]
pub unsafe fn op_eq_DictionaryValue_1c20(__x: unique_ptr_DictionaryValue, __y: unique_ptr_DictionaryValue) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_i8_array_default_delete_i8_array(__x: unique_ptr_i8_array, p2: *mut rt::c_void) -> bool {
    !__x.__Cr_to_bool_const_66439()
}

#[inline]
pub unsafe fn make_unique_ClassNameAsHeapObjectNameScope_0(
    heap: *mut HeapBase,
) -> unique_ptr_ClassNameAsHeapObjectNameScope {
    let p_1 = rt::operator_new(size_of::<ClassNameAsHeapObjectNameScope>()) as *mut ClassNameAsHeapObjectNameScope;
    ClassNameAsHeapObjectNameScope::ctor(p_1, heap);
    unique_ptr_ClassNameAsHeapObjectNameScope::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CompactionWorklists_0() -> unique_ptr_CompactionWorklists {
    let p_1 = rt::operator_new(size_of::<CompactionWorklists>()) as *mut CompactionWorklists;
    *p_1 = rt::zeroed!(CompactionWorklists);
    CompactionWorklists::ctor(p_1);
    unique_ptr_CompactionWorklists::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ConcurrentMarkingVisitor_0(
    p1: *mut HeapBase,
    p2: *mut ConcurrentMarkingState,
) -> unique_ptr_ConcurrentMarkingVisitor {
    let p_1 = rt::operator_new(size_of::<ConcurrentMarkingVisitor>()) as *mut ConcurrentMarkingVisitor;
    ConcurrentMarkingVisitor::ctor(p_1, p1, p2);
    unique_ptr_ConcurrentMarkingVisitor::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_GCInvokerImpl_0(
    collector: *mut GarbageCollector,
    platform: *mut crate::include::cppgc::platform::Platform,
    stack_support: Heap_StackSupport,
) -> unique_ptr_GCInvokerImpl {
    let p_1 = rt::operator_new(size_of::<GCInvoker_GCInvokerImpl>()) as *mut GCInvoker_GCInvokerImpl;
    GCInvoker_GCInvokerImpl::ctor(p_1, collector, platform, stack_support);
    unique_ptr_GCInvokerImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Heap_4c63(
    __args: *mut shared_ptr<crate::include::cppgc::platform::Platform>,
    __args_2: *mut Heap_HeapOptions,
) -> __Cr_unique_ptr_Heap_aa969 {
    rt::temp!(t_2, Heap_HeapOptions);
    let p_1 = rt::operator_new(size_of::<crate::src::heap::cppgc_internal::heap::Heap>())
        as *mut crate::src::heap::cppgc_internal::heap::Heap;
    crate::src::heap::cppgc_internal::heap::Heap::ctor(
        p_1,
        <shared_ptr<crate::include::cppgc::platform::Platform>>::__Cr_new_T_8c1f9(__args),
        {
            *t_2.p() = Heap_HeapOptions::new_HeapOptions_ref(__args_2);
            t_2.live()
        },
    );
    __Cr_unique_ptr_Heap_aa969::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_HeapGrowingImpl_0(
    collector: *mut GarbageCollector,
    stats_collector: *mut StatsCollector,
    constraints: Heap_ResourceConstraints,
    marking_support: Heap_MarkingType,
    sweeping_support: Heap_SweepingType,
) -> unique_ptr_HeapGrowingImpl {
    let p_1 = rt::operator_new(size_of::<HeapGrowing_HeapGrowingImpl>()) as *mut HeapGrowing_HeapGrowingImpl;
    HeapGrowing_HeapGrowingImpl::ctor(p_1, collector, stats_collector, constraints, marking_support, sweeping_support);
    unique_ptr_HeapGrowingImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LargePageSpace_0(heap: *mut RawHeap, index: usize) -> unique_ptr_LargePageSpace {
    let p_1 = rt::operator_new(size_of::<LargePageSpace>()) as *mut LargePageSpace;
    LargePageSpace::ctor(p_1, heap, index);
    unique_ptr_LargePageSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Marker_0(
    p1: *mut HeapBase,
    p2: *mut crate::include::cppgc::platform::Platform,
    p3: MarkingConfig,
) -> unique_ptr_Marker {
    let p_1 = rt::operator_new(size_of::<Marker>()) as *mut Marker;
    Marker::ctor(p_1, p1, p2, p3);
    unique_ptr_Marker::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_IncrementalMarkingTask_0(
    marker: *mut MarkerBase,
    stack_state: EmbedderStackState,
) -> unique_ptr_IncrementalMarkingTask {
    let p_1 =
        rt::operator_new(size_of::<MarkerBase_IncrementalMarkingTask>()) as *mut MarkerBase_IncrementalMarkingTask;
    MarkerBase_IncrementalMarkingTask::ctor(p_1, marker, stack_state);
    unique_ptr_IncrementalMarkingTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NormalPageSpace_0(
    heap: *mut RawHeap,
    index: usize,
    is_compactable: bool,
) -> unique_ptr_NormalPageSpace {
    let p_1 = rt::operator_new(size_of::<NormalPageSpace>()) as *mut NormalPageSpace;
    NormalPageSpace::ctor(p_1, heap, index, is_compactable);
    unique_ptr_NormalPageSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PageBackend_0(
    normal_page_allocator: *mut PageAllocator,
    large_page_allocator: *mut PageAllocator,
) -> unique_ptr_PageBackend {
    let p_1 = rt::operator_new(size_of::<PageBackend>()) as *mut PageBackend;
    PageBackend::ctor(p_1, normal_page_allocator, large_page_allocator);
    unique_ptr_PageBackend::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PreFinalizerHandler_0(heap: *mut HeapBase) -> unique_ptr_PreFinalizerHandler {
    let p_1 = rt::operator_new(size_of::<PreFinalizerHandler>()) as *mut PreFinalizerHandler;
    PreFinalizerHandler::ctor(p_1, heap);
    unique_ptr_PreFinalizerHandler::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StatsCollector_0(
    p1: *mut crate::include::cppgc::platform::Platform,
) -> unique_ptr_StatsCollector {
    let p_1 = rt::operator_new(size_of::<StatsCollector>()) as *mut StatsCollector;
    StatsCollector::ctor(p_1, p1);
    unique_ptr_StatsCollector::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SweeperImpl_0(heap: *mut HeapBase) -> unique_ptr_SweeperImpl {
    let p_1 = rt::operator_new(size_of::<Sweeper_SweeperImpl>()) as *mut Sweeper_SweeperImpl;
    Sweeper_SweeperImpl::ctor(p_1, heap);
    unique_ptr_SweeperImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Stack_0() -> unique_ptr_Stack {
    let p_1 = rt::operator_new(size_of::<Stack>()) as *mut Stack;
    *p_1 = rt::zeroed!(Stack);
    Stack::ctor(p_1);
    unique_ptr_Stack::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_array_PersistentNode_256_0() -> unique_ptr_array_PersistentNode_256 {
    let p_1 = rt::operator_new(size_of::<__Cr_array_b7f31<PersistentNode, 256>>())
        as *mut __Cr_array_b7f31<PersistentNode, 256>;
    *p_1 = rt::zeroed!(__Cr_array_b7f31<PersistentNode, 256>);
    __Cr_array_b7f31::<PersistentNode, 256>::__Cr_ctor_2ce0b(p_1);
    unique_ptr_array_PersistentNode_256::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Impl_3691(
    __args: WasmEnabledFeatures,
    __args_2: *mut CompileTimeImports,
) -> __Cr_unique_ptr_Impl_92705 {
    rt::temp!(t_2, CompileTimeImports);
    let p_1 = rt::operator_new(size_of::<WasmModuleCompilation_Impl>()) as *mut WasmModuleCompilation_Impl;
    WasmModuleCompilation_Impl::ctor(p_1, __args, {
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), __args_2);
        t_2.live()
    });
    __Cr_unique_ptr_Impl_92705::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WasmStreaming_8004(__args: *mut unique_ptr_WasmStreamingImpl) -> unique_ptr_WasmStreaming {
    let p_1 = rt::operator_new(size_of::<WasmStreaming>()) as *mut WasmStreaming;
    WasmStreaming::ctor(p_1, unique_ptr_WasmStreamingImpl::new(__args));
    unique_ptr_WasmStreaming::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_0679(
    __args: *mut Isolate,
    __args_2: *const [i8; 25],
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> unique_ptr_WasmStreamingImpl {
    rt::temp!(t_2, CompileTimeImports);
    unique_ptr_WasmStreamingImpl::new_165(rt::new_at(
        rt::operator_new(size_of::<WasmStreaming_WasmStreamingImpl>()) as *mut WasmStreaming_WasmStreamingImpl,
        WasmStreaming_WasmStreamingImpl::new(
            __args,
            __args_2 as *const i8,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), __args_3);
                t_2.live()
            },
            <shared_ptr<CompilationResultResolver>>::__Cr_new_T_d58d3(*__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_d337(
    __args: *mut Isolate,
    __args_2: *const i8,
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> unique_ptr_WasmStreamingImpl {
    rt::temp!(t_2, CompileTimeImports);
    unique_ptr_WasmStreamingImpl::new_165(rt::new_at(
        rt::operator_new(size_of::<WasmStreaming_WasmStreamingImpl>()) as *mut WasmStreaming_WasmStreamingImpl,
        WasmStreaming_WasmStreamingImpl::new(
            __args,
            __args_2,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), __args_3);
                t_2.live()
            },
            <shared_ptr<CompilationResultResolver>>::__Cr_new_T_d58d3(*__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_BoundedPageAllocator_0(
    page_allocator: *mut PageAllocator,
    start: usize,
    size: usize,
    allocate_page_size: usize,
    page_initialization_mode: PageInitializationMode,
    page_freeing_mode: PageFreeingMode,
) -> unique_ptr_BoundedPageAllocator {
    let p_1 = rt::operator_new(size_of::<BoundedPageAllocator>()) as *mut BoundedPageAllocator;
    BoundedPageAllocator::ctor(
        p_1,
        page_allocator,
        start,
        size,
        allocate_page_size,
        page_initialization_mode,
        page_freeing_mode,
    );
    unique_ptr_BoundedPageAllocator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_EmulatedVirtualAddressSubspace_0(
    parent_space: *mut VirtualAddressSpace,
    base: usize,
    mapped_size: usize,
    total_size: usize,
) -> unique_ptr_EmulatedVirtualAddressSubspace {
    let p_1 = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>()) as *mut EmulatedVirtualAddressSubspace;
    EmulatedVirtualAddressSubspace::ctor(p_1, parent_space, base, mapped_size, total_size);
    unique_ptr_EmulatedVirtualAddressSubspace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PageAllocator_0() -> __Cr_unique_ptr_PageAllocator_59bc4 {
    let p_1 = rt::operator_new(size_of::<crate::src::base::page_allocator::PageAllocator>())
        as *mut crate::src::base::page_allocator::PageAllocator;
    crate::src::base::page_allocator::PageAllocator::ctor(p_1);
    __Cr_unique_ptr_PageAllocator_59bc4::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_RegionAllocator_0(
    address: usize,
    size: usize,
    page_size: usize,
) -> unique_ptr_RegionAllocator {
    let p_1 = rt::operator_new(size_of::<RegionAllocator>()) as *mut RegionAllocator;
    RegionAllocator::ctor(p_1, address, size, page_size);
    unique_ptr_RegionAllocator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_d878(vas: *mut VirtualAddressSpace) -> unique_ptr_VirtualAddressSpacePageAllocator {
    let p_1 = rt::operator_new(size_of::<VirtualAddressSpacePageAllocator>()) as *mut VirtualAddressSpacePageAllocator;
    VirtualAddressSpacePageAllocator::ctor(p_1, vas);
    unique_ptr_VirtualAddressSpacePageAllocator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AsyncGC_54d8(
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_2: Local<Promise_Resolver>,
    __args_3: *mut GCOptions,
) -> unique_ptr_AsyncGC {
    rt::temp!(t_2, GCOptions);
    let p_1 = rt::operator_new(size_of::<AsyncGC>()) as *mut AsyncGC;
    AsyncGC::ctor(p_1, __args, __args_2, {
        GCOptions::local_ctor_GCOptions_ref_336c7(t_2.p(), __args_3);
        t_2.live()
    });
    unique_ptr_AsyncGC::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_b823(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_7cfa {
    let p_1 =
        rt::operator_new(size_of::<BackgroundCollectionInterruptTask>()) as *mut BackgroundCollectionInterruptTask;
    BackgroundCollectionInterruptTask::ctor(p_1, heap);
    unique_ptr_7cfa::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_58f3(
    __args: *mut CancelableTaskManager,
    __args_2: *mut __Cr_function_fn_d0930,
) -> unique_ptr_CancelableFuncTask {
    rt::temp!(t_2, __Cr_function_fn_d0930);
    let p_1 = rt::operator_new(size_of::<CancelableFuncTask>()) as *mut CancelableFuncTask;
    CancelableFuncTask::ctor_CancelableTaskManager_ptr(p_1, __args, {
        *t_2.p() = __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(__args_2);
        t_2.live()
    });
    unique_ptr_CancelableFuncTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_92fa(
    __args: *mut Isolate,
    __args_2: *mut __Cr_function_fn_d0930,
) -> unique_ptr_CancelableFuncTask {
    rt::temp!(t_2, __Cr_function_fn_d0930);
    let p_1 = rt::operator_new(size_of::<CancelableFuncTask>()) as *mut CancelableFuncTask;
    CancelableFuncTask::ctor(p_1, __args, {
        *t_2.p() = __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(__args_2);
        t_2.live()
    });
    unique_ptr_CancelableFuncTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_8c21(
    __args: *mut CancelableTaskManager,
    __args_2: *mut __Cr_function_703b7<*const __policy_storage, f64>,
) -> unique_ptr_CancelableIdleFuncTask {
    rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, f64>);
    let p_1 = rt::operator_new(size_of::<CancelableIdleFuncTask>()) as *mut CancelableIdleFuncTask;
    CancelableIdleFuncTask::ctor_CancelableTaskManager_ptr(p_1, __args, {
        *t_2.p() = __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_function_fn_ref_ad4a7(__args_2);
        t_2.live()
    });
    unique_ptr_CancelableIdleFuncTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_8850(
    __args: *mut Isolate,
    __args_2: *mut __Cr_function_703b7<*const __policy_storage, f64>,
) -> unique_ptr_CancelableIdleFuncTask {
    rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, f64>);
    let p_1 = rt::operator_new(size_of::<CancelableIdleFuncTask>()) as *mut CancelableIdleFuncTask;
    CancelableIdleFuncTask::ctor(p_1, __args, {
        *t_2.p() = __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_function_fn_ref_ad4a7(__args_2);
        t_2.live()
    });
    unique_ptr_CancelableIdleFuncTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_6ee1(
    __args: *mut HeapBase,
    __args_2: *mut vector_CustomSpaceIndex,
    __args_3: *mut unique_ptr_CustomSpaceStatisticsReceiver,
) -> unique_ptr_7f59 {
    unique_ptr_7f59::new_165(rt::new_at(
        rt::operator_new(size_of::<CollectCustomSpaceStatisticsAtLastGCTask>())
            as *mut CollectCustomSpaceStatisticsAtLastGCTask,
        CollectCustomSpaceStatisticsAtLastGCTask::new(
            __args,
            &mut rt::scoped(vector_CustomSpaceIndex::__Cr_new_T_8c437(__args_2)).0,
            unique_ptr_CustomSpaceStatisticsReceiver::new(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_3972(__args: *mut u8, __args_2: i32) -> unique_ptr_ExternalAssemblerBufferImpl {
    unique_ptr_ExternalAssemblerBufferImpl::new_165(rt::new_at(
        ExternalAssemblerBufferImpl::op_new(size_of::<ExternalAssemblerBufferImpl>())
            as *mut ExternalAssemblerBufferImpl,
        ExternalAssemblerBufferImpl::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_0fa0(
    __args: *mut unique_ptr_PluralRules,
    __args_2: *mut LocalizedNumberFormatter,
) -> unique_ptr_ICU4CPluralRulesBackend {
    rt::temp!(t_2, LocalizedNumberFormatter);
    let p_1 = rt::operator_new(size_of::<ICU4CPluralRulesBackend>()) as *mut ICU4CPluralRulesBackend;
    ICU4CPluralRulesBackend::ctor(p_1, unique_ptr_PluralRules::new(__args), {
        number_ctor_LocalizedNumberFormatter_ref_998b0(t_2.p(), __args_2);
        t_2.live()
    });
    unique_ptr_ICU4CPluralRulesBackend::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_InstantiateBytesResultResolver_0(
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<Promise_Resolver>,
    module: Local<crate::include::v8_value::Value>,
) -> unique_ptr_InstantiateBytesResultResolver {
    let p_1 = rt::operator_new(size_of::<InstantiateBytesResultResolver>()) as *mut InstantiateBytesResultResolver;
    InstantiateBytesResultResolver::ctor(p_1, isolate, context, promise_resolver, module);
    unique_ptr_InstantiateBytesResultResolver::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ParallelClearingJob_0(
    collector: *mut MarkCompactCollector,
) -> unique_ptr_ParallelClearingJob {
    let p_1 = rt::operator_new(size_of::<ParallelClearingJob>()) as *mut ParallelClearingJob;
    ParallelClearingJob::ctor(p_1, collector);
    unique_ptr_ParallelClearingJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ParallelItem_18c2(
    __args: *const i8,
    __args_2: *mut __Cr_function_fn_06830,
    __args_3: *mut base_SmallVector_fb147<*mut ParallelItem, 4>,
) -> unique_ptr_ParallelItem {
    rt::temp!(t_3, __Cr_function_fn_06830);
    rt::temp!(t_2, base_SmallVector_fb147<*mut ParallelItem, 4>);
    let p_1 = rt::operator_new(size_of::<ParallelItem>()) as *mut ParallelItem;
    ParallelItem::ctor(
        p_1,
        __args,
        {
            *t_3.p() = __Cr_function_fn_06830::__Cr_new_function_fn_ref_2a9e5(__args_2);
            t_3.live()
        },
        {
            <base_SmallVector_fb147<*mut ParallelItem, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 32>(
                t_2.p(),
                __args_3,
            );
            t_2.live()
        },
    );
    unique_ptr_ParallelItem::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SourceStream_0(
    source: DirectHandle<String_>,
    isolate: *mut Isolate,
) -> unique_ptr_SourceStream {
    let p_1 = rt::operator_new(size_of::<StressBackgroundCompileThread_SourceStream>())
        as *mut StressBackgroundCompileThread_SourceStream;
    StressBackgroundCompileThread_SourceStream::ctor(p_1, source, isolate);
    unique_ptr_SourceStream::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_b8a0(
    cpp_heap: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap,
    isolate: *mut Isolate,
) -> unique_ptr_14e5 {
    let p_1 = rt::operator_new(size_of::<SweepingOnMutatorThreadForGlobalHandlesObserver>())
        as *mut SweepingOnMutatorThreadForGlobalHandlesObserver;
    SweepingOnMutatorThreadForGlobalHandlesObserver::ctor(p_1, cpp_heap, isolate);
    unique_ptr_14e5::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ActivateMemoryReducerTask_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_ActivateMemoryReducerTask {
    let p_1 = rt::operator_new(size_of::<ActivateMemoryReducerTask>()) as *mut ActivateMemoryReducerTask;
    ActivateMemoryReducerTask::ctor(p_1, heap);
    unique_ptr_ActivateMemoryReducerTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AlignedCachedData_0(data: *const u8, length: i32) -> unique_ptr_AlignedCachedData {
    let p_1 = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
    AlignedCachedData::ctor(p_1, data, length);
    unique_ptr_AlignedCachedData::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SweepingState_0(
    heap: *mut crate::src::heap::heap::Heap,
    young: ArrayBufferList,
    old: ArrayBufferList,
    type_: ArrayBufferSweeper_SweepingType,
    treat_all_young_as_promoted: ArrayBufferSweeper_TreatAllYoungAsPromoted,
    trace_id: usize,
) -> unique_ptr_SweepingState {
    let p_1 = rt::operator_new(size_of::<ArrayBufferSweeper_SweepingState>()) as *mut ArrayBufferSweeper_SweepingState;
    ArrayBufferSweeper_SweepingState::ctor(p_1, heap, young, old, type_, treat_all_young_as_promoted, trace_id);
    unique_ptr_SweepingState::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AsyncWaiterTimeoutTask_0(
    cancelable_task_manager: *mut CancelableTaskManager,
    node: *mut FutexWaitListNode,
) -> unique_ptr_AsyncWaiterTimeoutTask {
    let p_1 = rt::operator_new(size_of::<AsyncWaiterTimeoutTask>()) as *mut AsyncWaiterTimeoutTask;
    AsyncWaiterTimeoutTask::ctor(p_1, cancelable_task_manager, node);
    unique_ptr_AsyncWaiterTimeoutTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BackgroundCompileTask_0(
    data: *mut ScriptStreamingData,
    isolate: *mut Isolate,
    type_: ScriptType,
    options: ScriptCompiler_CompileOptions,
    compilation_details: *mut ScriptCompiler_CompilationDetails,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> unique_ptr_BackgroundCompileTask {
    let p_1 = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::ctor_ScriptStreamingData_ptr(
        p_1,
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    unique_ptr_BackgroundCompileTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_4f3a(
    __args: *mut Isolate,
    __args_2: Handle<SharedFunctionInfo>,
    __args_3: *mut unique_ptr_Utf16CharacterStream,
    __args_4: *mut *mut WorkerThreadRuntimeCallStats,
    __args_5: *mut *mut TimedHistogram,
    __args_6: *mut i32,
) -> unique_ptr_BackgroundCompileTask {
    let p_1 = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::ctor(
        p_1,
        __args,
        __args_2,
        unique_ptr_Utf16CharacterStream::new(__args_3),
        *__args_4,
        *__args_5,
        *__args_6,
    );
    unique_ptr_BackgroundCompileTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_4c5a(
    __args: *mut Isolate,
    __args_2: *mut unique_ptr_CachedData,
) -> unique_ptr_BackgroundDeserializeTask {
    let p_1 = rt::operator_new(size_of::<BackgroundDeserializeTask>()) as *mut BackgroundDeserializeTask;
    BackgroundDeserializeTask::ctor(p_1, __args, unique_ptr_CachedData::new(__args_2));
    unique_ptr_BackgroundDeserializeTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BasicBlockProfilerData_0(n_blocks: usize) -> unique_ptr_BasicBlockProfilerData {
    let p_1 = rt::operator_new(size_of::<BasicBlockProfilerData>()) as *mut BasicBlockProfilerData;
    BasicBlockProfilerData::ctor(p_1, n_blocks);
    unique_ptr_BasicBlockProfilerData::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CancelableTaskManager_0() -> unique_ptr_CancelableTaskManager {
    let p_1 = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
    CancelableTaskManager::ctor(p_1);
    unique_ptr_CancelableTaskManager::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CodeAddressMap_0(isolate: *mut Isolate) -> unique_ptr_CodeAddressMap {
    let p_1 = rt::operator_new(size_of::<CodeAddressMap>()) as *mut CodeAddressMap;
    CodeAddressMap::ctor(p_1, isolate);
    unique_ptr_CodeAddressMap::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NameBuffer_0() -> unique_ptr_NameBuffer {
    let p_1 = rt::operator_new(size_of::<CodeEventLogger_NameBuffer>()) as *mut CodeEventLogger_NameBuffer;
    CodeEventLogger_NameBuffer::ctor(p_1);
    unique_ptr_NameBuffer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CodeLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_CodeLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<CodeLargeObjectSpace>()) as *mut CodeLargeObjectSpace;
    CodeLargeObjectSpace::ctor(p_1, heap);
    unique_ptr_CodeLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CodeSpace_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_CodeSpace {
    let p_1 = Malloced::op_new(size_of::<CodeSpace>()) as *mut CodeSpace;
    CodeSpace::ctor(p_1, heap);
    unique_ptr_CodeSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TaskState_0() -> unique_ptr_TaskState {
    let p_1 = rt::operator_new(size_of::<ConcurrentMarking_TaskState>()) as *mut ConcurrentMarking_TaskState;
    ConcurrentMarking_TaskState::ctor(p_1);
    unique_ptr_TaskState::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_6348(
    p1: *mut HeapBase,
    p2: *mut crate::src::heap::heap::Heap,
    p3: *mut ConcurrentMarkingState,
    p4: CollectionType,
) -> unique_ptr_52c8 {
    let p_1 =
        rt::operator_new(size_of::<ConcurrentUnifiedHeapMarkingVisitor>()) as *mut ConcurrentUnifiedHeapMarkingVisitor;
    ConcurrentUnifiedHeapMarkingVisitor::ctor(p_1, p1, p2, p3, p4);
    unique_ptr_52c8::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_6d0b(
    p1: *mut crate::src::heap::heap::Heap,
    p2: *mut MarkingWorklists_Local,
    p3: CollectionType,
) -> unique_ptr_7166 {
    let p_1 = rt::operator_new(size_of::<ConservativeTracedHandlesMarkingVisitor>())
        as *mut ConservativeTracedHandlesMarkingVisitor;
    ConservativeTracedHandlesMarkingVisitor::ctor(p_1, p1, p2, p3);
    unique_ptr_7166::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CppHeap_0(
    platform: *mut Platform,
    custom_spaces: *const vector_unique_ptr_CustomSpaceBase,
    marking_support: Heap_MarkingType,
    sweeping_support: Heap_SweepingType,
    stack_start_marker: __Cr_optional_15d95<StackStartMarker>,
    allocation_sampler: *mut AllocationSampler,
) -> __Cr_unique_ptr_CppHeap_84e1f {
    let p_1 = rt::operator_new(size_of::<crate::src::heap::cppgc_js::cpp_heap::CppHeap>())
        as *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap;
    crate::src::heap::cppgc_js::cpp_heap::CppHeap::ctor(
        p_1,
        platform,
        custom_spaces,
        marking_support,
        sweeping_support,
        stack_start_marker,
        allocation_sampler,
    );
    __Cr_unique_ptr_CppHeap_84e1f::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MetricRecorderAdapter_0(
    cpp_heap: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap,
) -> unique_ptr_MetricRecorderAdapter {
    let p_1 = rt::operator_new(size_of::<CppHeap_MetricRecorderAdapter>()) as *mut CppHeap_MetricRecorderAdapter;
    CppHeap_MetricRecorderAdapter::ctor(p_1, cpp_heap);
    unique_ptr_MetricRecorderAdapter::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CppMarkingState_9d47(__args: *mut unique_ptr_MarkingStateBase) -> unique_ptr_CppMarkingState {
    unique_ptr_CppMarkingState::new_165(rt::new_at(
        rt::operator_new(size_of::<CppMarkingState>()) as *mut CppMarkingState,
        CppMarkingState::new_unique_ptr_MarkingStateBase(unique_ptr_MarkingStateBase::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_e2b0(
    __args: *mut unique_ptr_DiscardedSamplesDelegate,
) -> unique_ptr_CpuProfileMaxSamplesCallbackTask {
    unique_ptr_CpuProfileMaxSamplesCallbackTask::new_165(rt::new_at(
        rt::operator_new(size_of::<CpuProfileMaxSamplesCallbackTask>()) as *mut CpuProfileMaxSamplesCallbackTask,
        CpuProfileMaxSamplesCallbackTask::new(unique_ptr_DiscardedSamplesDelegate::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_CpuTraceMarkExtension_0(fun_name: *const i8) -> unique_ptr_CpuTraceMarkExtension {
    let p_1 = rt::operator_new(size_of::<CpuTraceMarkExtension>()) as *mut CpuTraceMarkExtension;
    CpuTraceMarkExtension::ctor(p_1, fun_name);
    unique_ptr_CpuTraceMarkExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DebugScopeIterator_0(
    isolate: *mut Isolate,
    frame_inspector: *mut FrameInspector,
) -> unique_ptr_DebugScopeIterator {
    let p_1 = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
    DebugScopeIterator::ctor(p_1, isolate, frame_inspector);
    unique_ptr_DebugScopeIterator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_EmbedderStackStateScope_0(
    heap: *mut crate::src::heap::heap::Heap,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> unique_ptr_EmbedderStackStateScope {
    let p_1 = rt::operator_new(size_of::<EmbedderStackStateScope>()) as *mut EmbedderStackStateScope;
    EmbedderStackStateScope::ctor(p_1, heap, origin, stack_state);
    unique_ptr_EmbedderStackStateScope::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Evacuator_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_Evacuator {
    let p_1 = Malloced::op_new(size_of::<Evacuator>()) as *mut Evacuator;
    Evacuator::ctor(p_1, heap);
    unique_ptr_Evacuator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExternalizeStringExtension_0() -> unique_ptr_ExternalizeStringExtension {
    let p_1 = rt::operator_new(size_of::<ExternalizeStringExtension>()) as *mut ExternalizeStringExtension;
    ExternalizeStringExtension::ctor(p_1);
    unique_ptr_ExternalizeStringExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_640f(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_FinalizationRegistryCleanupTask {
    let p_1 = rt::operator_new(size_of::<FinalizationRegistryCleanupTask>()) as *mut FinalizationRegistryCleanupTask;
    FinalizationRegistryCleanupTask::ctor(p_1, heap);
    unique_ptr_FinalizationRegistryCleanupTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FreeList_0(small_blocks_mode: FreeList_SmallBlocksMode) -> unique_ptr_FreeList {
    let p_1 = rt::operator_new(size_of::<FreeList>()) as *mut FreeList;
    FreeList::ctor(p_1, small_blocks_mode);
    unique_ptr_FreeList::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AsyncState_094c(
    __args: *mut Isolate,
    __args_2: *mut shared_ptr<TaskRunner>,
    __args_3: *mut weak_ptr<BackingStore>,
    __args_4: *mut Global<Promise>,
    __args_5: *mut Global<Context>,
) -> unique_ptr_AsyncState {
    rt::temp!(t_2, Global<Promise>);
    rt::temp!(t_3, Global<Context>);
    let p_1 = rt::operator_new(size_of::<FutexWaitListNode_AsyncState>()) as *mut FutexWaitListNode_AsyncState;
    FutexWaitListNode_AsyncState::ctor(
        p_1,
        __args,
        <shared_ptr<TaskRunner>>::__Cr_new_T_8c1f9(__args_2),
        weak_ptr::<BackingStore>::__Cr_new_T_c68df(__args_3),
        {
            Global::<Promise>::ctor(t_2.p(), __args_4);
            t_2.live()
        },
        {
            Global::<Context>::ctor(t_3.p(), __args_5);
            t_3.live()
        },
    );
    unique_ptr_AsyncState::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_GCExtension_0(fun_name: *const i8) -> unique_ptr_GCExtension {
    let p_1 = rt::operator_new(size_of::<GCExtension>()) as *mut GCExtension;
    GCExtension::ctor(p_1, fun_name);
    unique_ptr_GCExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_GlobalSafepoint_0(group: *mut IsolateGroup) -> unique_ptr_GlobalSafepoint {
    let p_1 = rt::operator_new(size_of::<GlobalSafepoint>()) as *mut GlobalSafepoint;
    GlobalSafepoint::ctor(p_1, group);
    unique_ptr_GlobalSafepoint::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_GlobalSafepointInterruptTask_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_GlobalSafepointInterruptTask {
    let p_1 = rt::operator_new(size_of::<GlobalSafepointInterruptTask>()) as *mut GlobalSafepointInterruptTask;
    GlobalSafepointInterruptTask::ctor(p_1, heap);
    unique_ptr_GlobalSafepointInterruptTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AllocationTrackerForDebugging_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_AllocationTrackerForDebugging {
    let p_1 =
        rt::operator_new(size_of::<Heap_AllocationTrackerForDebugging>()) as *mut Heap_AllocationTrackerForDebugging;
    Heap_AllocationTrackerForDebugging::ctor(p_1, heap);
    unique_ptr_AllocationTrackerForDebugging::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_HeapProfiler_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_HeapProfiler {
    let p_1 = rt::operator_new(size_of::<HeapProfiler>()) as *mut HeapProfiler;
    HeapProfiler::ctor(p_1, heap);
    unique_ptr_HeapProfiler::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_HeartbeatTask_0(isolate: *mut Isolate, mb: *mut MemoryBalancer) -> unique_ptr_HeartbeatTask {
    let p_1 = rt::operator_new(size_of::<HeartbeatTask>()) as *mut HeartbeatTask;
    HeartbeatTask::ctor(p_1, isolate, mb);
    unique_ptr_HeartbeatTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_IncrementalMarkingJob_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_IncrementalMarkingJob {
    let p_1 = rt::operator_new(size_of::<IncrementalMarkingJob>()) as *mut IncrementalMarkingJob;
    IncrementalMarkingJob::ctor(p_1, heap);
    unique_ptr_IncrementalMarkingJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Task_0_IncrementalMarkingJob_ptr(
    isolate: *mut Isolate,
    job: *mut IncrementalMarkingJob,
    stack_state: EmbedderStackState,
) -> __Cr_unique_ptr_Task_e9f22 {
    let p_1 = rt::operator_new(size_of::<IncrementalMarkingJob_Task>()) as *mut IncrementalMarkingJob_Task;
    IncrementalMarkingJob_Task::ctor(p_1, isolate, job, stack_state);
    __Cr_unique_ptr_Task_e9f22::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_IsolateSafepoint_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_IsolateSafepoint {
    let p_1 = rt::operator_new(size_of::<IsolateSafepoint>()) as *mut IsolateSafepoint;
    IsolateSafepoint::ctor(p_1, heap);
    unique_ptr_IsolateSafepoint::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_JitLogger_0(
    isolate: *mut Isolate,
    code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
) -> unique_ptr_JitLogger {
    let p_1 = rt::operator_new(size_of::<JitLogger>()) as *mut JitLogger;
    JitLogger::ctor(p_1, isolate, code_event_handler);
    unique_ptr_JitLogger::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LazyCompileDispatcher_0(
    isolate: *mut Isolate,
    platform: *mut Platform,
    max_stack_size: usize,
) -> unique_ptr_LazyCompileDispatcher {
    let p_1 = rt::operator_new(size_of::<LazyCompileDispatcher>()) as *mut LazyCompileDispatcher;
    LazyCompileDispatcher::ctor(p_1, isolate, platform, max_stack_size);
    unique_ptr_LazyCompileDispatcher::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LimitBasedMemoryReducer_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_LimitBasedMemoryReducer {
    let p_1 = rt::operator_new(size_of::<LimitBasedMemoryReducer>()) as *mut LimitBasedMemoryReducer;
    LimitBasedMemoryReducer::ctor(p_1, heap);
    unique_ptr_LimitBasedMemoryReducer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TimerTask_0_LimitBasedMemoryReducer_ptr(
    memory_reducer: *mut LimitBasedMemoryReducer,
) -> __Cr_unique_ptr_TimerTask_95446 {
    let p_1 =
        rt::operator_new(size_of::<LimitBasedMemoryReducer_TimerTask>()) as *mut LimitBasedMemoryReducer_TimerTask;
    LimitBasedMemoryReducer_TimerTask::ctor(p_1, memory_reducer);
    __Cr_unique_ptr_TimerTask_95446::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LogFile_41ad(
    __args: *mut V8FileLogger,
    __args_2: *mut basic_string<i8>,
) -> unique_ptr_LogFile {
    rt::temp!(t_2, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<LogFile>()) as *mut LogFile;
    LogFile::ctor(p_1, __args, {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
        t_2.live()
    });
    unique_ptr_LogFile::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LowLevelLogger_0(isolate: *mut Isolate, name: *const i8) -> unique_ptr_LowLevelLogger {
    let p_1 = rt::operator_new(size_of::<LowLevelLogger>()) as *mut LowLevelLogger;
    LowLevelLogger::ctor(p_1, isolate, name);
    unique_ptr_LowLevelLogger::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MainMarkingVisitor_0(
    local_marking_worklists: *mut MarkingWorklists_Local,
    local_weak_objects: *mut WeakObjects_Local,
    heap: *mut crate::src::heap::heap::Heap,
    mark_compact_epoch: u32,
    code_flush_mode: EnumSet<i32>,
    should_keep_ages_unchanged: bool,
    code_flushing_increase: u16,
) -> unique_ptr_MainMarkingVisitor {
    let p_1 = rt::operator_new(size_of::<MainMarkingVisitor>()) as *mut MainMarkingVisitor;
    MainMarkingVisitor::ctor(
        p_1,
        local_marking_worklists,
        local_weak_objects,
        heap,
        mark_compact_epoch,
        code_flush_mode,
        should_keep_ages_unchanged,
        code_flushing_increase,
    );
    unique_ptr_MainMarkingVisitor::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MarkingBarrier_0(p1: *mut LocalHeap) -> unique_ptr_MarkingBarrier {
    let p_1 = rt::operator_new(size_of::<MarkingBarrier>()) as *mut MarkingBarrier;
    MarkingBarrier::ctor(p_1, p1);
    unique_ptr_MarkingBarrier::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MarkingWorklists_0() -> unique_ptr_MarkingWorklists {
    let p_1 = rt::operator_new(size_of::<MarkingWorklists>()) as *mut MarkingWorklists;
    *p_1 = rt::zeroed!(MarkingWorklists);
    MarkingWorklists::ctor(p_1);
    unique_ptr_MarkingWorklists::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Local_da1e(
    __args: *mut MarkingWorklists,
    __args_2: *mut unique_ptr_CppMarkingState,
) -> __Cr_unique_ptr_Local_3566e {
    let p_1 = rt::operator_new(size_of::<MarkingWorklists_Local>()) as *mut MarkingWorklists_Local;
    MarkingWorklists_Local::ctor(p_1, __args, unique_ptr_CppMarkingState::new(__args_2));
    __Cr_unique_ptr_Local_3566e::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MeasureMemoryDelegate_0(
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    promise: Local<Promise_Resolver>,
    mode: MeasureMemoryMode,
) -> __Cr_unique_ptr_MeasureMemoryDelegate_67388 {
    let p_1 = rt::operator_new(size_of::<crate::src::heap::memory_measurement::MeasureMemoryDelegate>())
        as *mut crate::src::heap::memory_measurement::MeasureMemoryDelegate;
    crate::src::heap::memory_measurement::MeasureMemoryDelegate::ctor(p_1, isolate, context, promise, mode);
    __Cr_unique_ptr_MeasureMemoryDelegate_67388::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MemoryPool_0(p1: *mut IsolateGroup, p2: MemoryPool_Config) -> unique_ptr_MemoryPool {
    let p_1 = rt::operator_new(size_of::<MemoryPool>()) as *mut MemoryPool;
    MemoryPool::ctor(p_1, p1, p2);
    unique_ptr_MemoryPool::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ReleasePooledChunksTask_0(
    config: MemoryPool_Config,
    isolate: *mut Isolate,
    pool: *mut MemoryPool,
    release_epoch: usize,
) -> unique_ptr_ReleasePooledChunksTask {
    let p_1 =
        rt::operator_new(size_of::<MemoryPool_ReleasePooledChunksTask>()) as *mut MemoryPool_ReleasePooledChunksTask;
    MemoryPool_ReleasePooledChunksTask::ctor(p_1, config, isolate, pool, release_epoch);
    unique_ptr_ReleasePooledChunksTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MemoryPressureInterruptTask_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_MemoryPressureInterruptTask {
    let p_1 = rt::operator_new(size_of::<MemoryPressureInterruptTask>()) as *mut MemoryPressureInterruptTask;
    MemoryPressureInterruptTask::ctor(p_1, heap);
    unique_ptr_MemoryPressureInterruptTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MemoryReducer_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_MemoryReducer {
    let p_1 = rt::operator_new(size_of::<MemoryReducer>()) as *mut MemoryReducer;
    MemoryReducer::ctor(p_1, heap);
    unique_ptr_MemoryReducer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TimerTask_0(memory_reducer: *mut MemoryReducer) -> __Cr_unique_ptr_TimerTask_38cf4 {
    let p_1 = rt::operator_new(size_of::<MemoryReducer_TimerTask>()) as *mut MemoryReducer_TimerTask;
    MemoryReducer_TimerTask::ctor(p_1, memory_reducer);
    __Cr_unique_ptr_TimerTask_38cf4::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MinorGCHeapGrowing_0(stats_collector: *mut StatsCollector) -> unique_ptr_MinorGCHeapGrowing {
    let p_1 = rt::operator_new(size_of::<MinorGCHeapGrowing>()) as *mut MinorGCHeapGrowing;
    MinorGCHeapGrowing::ctor(p_1, stats_collector);
    unique_ptr_MinorGCHeapGrowing::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Task_0(isolate: *mut Isolate, job: *mut MinorGCJob) -> __Cr_unique_ptr_Task_a41a4 {
    let p_1 = rt::operator_new(size_of::<MinorGCJob_Task>()) as *mut MinorGCJob_Task;
    MinorGCJob_Task::ctor(p_1, isolate, job);
    __Cr_unique_ptr_Task_a41a4::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NewLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
    capacity: usize,
) -> unique_ptr_NewLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<NewLargeObjectSpace>()) as *mut NewLargeObjectSpace;
    NewLargeObjectSpace::ctor(p_1, heap, capacity);
    unique_ptr_NewLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OldLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_OldLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<OldLargeObjectSpace>()) as *mut OldLargeObjectSpace;
    OldLargeObjectSpace::ctor(p_1, heap);
    unique_ptr_OldLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OldSpace_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_OldSpace {
    let p_1 = Malloced::op_new(size_of::<OldSpace>()) as *mut OldSpace;
    OldSpace::ctor(p_1, heap);
    unique_ptr_OldSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OnHeapConsumedPreparseData_0(
    isolate: *mut LocalIsolate,
    data: Handle<PreparseData>,
) -> unique_ptr_OnHeapConsumedPreparseData {
    let p_1 = rt::operator_new(size_of::<OnHeapConsumedPreparseData>()) as *mut OnHeapConsumedPreparseData;
    OnHeapConsumedPreparseData::ctor(p_1, isolate, data);
    unique_ptr_OnHeapConsumedPreparseData::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OptimizingCompileTaskExecutor_0() -> unique_ptr_OptimizingCompileTaskExecutor {
    let p_1 = rt::operator_new(size_of::<OptimizingCompileTaskExecutor>()) as *mut OptimizingCompileTaskExecutor;
    OptimizingCompileTaskExecutor::ctor(p_1);
    unique_ptr_OptimizingCompileTaskExecutor::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_10e4(
    __args: *mut Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut vector_unique_ptr_Evacuator,
    __args_4: *mut vector_b750,
) -> unique_ptr_PageEvacuationJob {
    rt::temp!(t_2, vector_b750);
    let p_1 = rt::operator_new(size_of::<PageEvacuationJob>()) as *mut PageEvacuationJob;
    PageEvacuationJob::ctor(p_1, __args, __args_2, __args_3, {
        *t_2.p() = vector_b750::__Cr_new_T_8c437(__args_4);
        t_2.live()
    });
    unique_ptr_PageEvacuationJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PagedNewSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
    initial_capacity: usize,
    min_capacity: usize,
    max_capacity: usize,
) -> unique_ptr_PagedNewSpace {
    let p_1 = Malloced::op_new(size_of::<PagedNewSpace>()) as *mut PagedNewSpace;
    PagedNewSpace::ctor(p_1, heap, initial_capacity, min_capacity, max_capacity);
    unique_ptr_PagedNewSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PerfBasicLogger_0(isolate: *mut Isolate) -> unique_ptr_PerfBasicLogger {
    let p_1 = rt::operator_new(size_of::<PerfBasicLogger>()) as *mut PerfBasicLogger;
    PerfBasicLogger::ctor(p_1, isolate);
    unique_ptr_PerfBasicLogger::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PerfJitLogger_0(isolate: *mut Isolate) -> unique_ptr_PerfJitLogger {
    let p_1 = rt::operator_new(size_of::<PerfJitLogger>()) as *mut PerfJitLogger;
    PerfJitLogger::ctor(p_1, isolate);
    unique_ptr_PerfJitLogger::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PersistentHandles_0(isolate: *mut Isolate) -> unique_ptr_PersistentHandles {
    let p_1 = rt::operator_new(size_of::<PersistentHandles>()) as *mut PersistentHandles;
    PersistentHandles::ctor(p_1, isolate);
    unique_ptr_PersistentHandles::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_5c65(
    __args: *mut Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut vector_unique_ptr_UpdatingItem,
) -> unique_ptr_PointersUpdatingJob {
    rt::temp!(t_2, vector_unique_ptr_UpdatingItem);
    let p_1 = rt::operator_new(size_of::<PointersUpdatingJob>()) as *mut PointersUpdatingJob;
    PointersUpdatingJob::ctor(p_1, __args, __args_2, {
        *t_2.p() = vector_unique_ptr_UpdatingItem::__Cr_new_T_8c437(__args_3);
        t_2.live()
    });
    unique_ptr_PointersUpdatingJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Profiler_0(isolate: *mut Isolate) -> unique_ptr_Profiler {
    let p_1 = rt::operator_new(size_of::<Profiler>()) as *mut Profiler;
    Profiler::ctor(p_1, isolate);
    unique_ptr_Profiler::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ReadOnlyArtifacts_0() -> unique_ptr_ReadOnlyArtifacts {
    let p_1 = rt::operator_new(size_of::<ReadOnlyArtifacts>()) as *mut ReadOnlyArtifacts;
    *p_1 = rt::zeroed!(ReadOnlyArtifacts);
    ReadOnlyArtifacts::ctor(p_1);
    unique_ptr_ReadOnlyArtifacts::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ResolveAsyncWaiterPromisesTask_0(
    isolate: *mut Isolate,
) -> unique_ptr_ResolveAsyncWaiterPromisesTask {
    let p_1 = rt::operator_new(size_of::<ResolveAsyncWaiterPromisesTask>()) as *mut ResolveAsyncWaiterPromisesTask;
    ResolveAsyncWaiterPromisesTask::ctor(p_1, isolate);
    unique_ptr_ResolveAsyncWaiterPromisesTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SafepointScope_0(initiator: *mut Isolate, kind: SafepointKind) -> unique_ptr_SafepointScope {
    let p_1 = rt::operator_new(size_of::<SafepointScope>()) as *mut SafepointScope;
    SafepointScope::ctor(p_1, initiator, kind);
    unique_ptr_SafepointScope::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AllocationNode_0(
    parent: *mut SamplingHeapProfiler_AllocationNode,
    name: *const i8,
    script_id: i32,
    start_position: i32,
    id: u32,
) -> unique_ptr_AllocationNode {
    let p_1 =
        rt::operator_new(size_of::<SamplingHeapProfiler_AllocationNode>()) as *mut SamplingHeapProfiler_AllocationNode;
    SamplingHeapProfiler_AllocationNode::ctor(p_1, parent, name, script_id, start_position, id);
    unique_ptr_AllocationNode::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SamplingThread_0(
    sampler: *mut Sampler,
    interval_microseconds: i32,
) -> unique_ptr_SamplingThread {
    let p_1 = rt::operator_new(size_of::<SamplingThread>()) as *mut SamplingThread;
    SamplingThread::ctor(p_1, sampler, interval_microseconds);
    unique_ptr_SamplingThread::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Scavenger_0(
    heap: *mut crate::src::heap::heap::Heap,
    is_logging: bool,
    empty_chunks: *mut Worklist<*mut MutablePage, 64>,
    copied_list: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    promoted_list: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128,
    js_weak_refs_list: *mut Worklist_Tagged_JSWeakRef_64,
    weak_cells_list: *mut Worklist_Tagged_WeakCell_64,
    should_handle_weak_objects_weakly: bool,
    promote_all_young_objects: bool,
) -> unique_ptr_Scavenger {
    let p_1 = rt::operator_new(size_of::<Scavenger>()) as *mut Scavenger;
    Scavenger::ctor(
        p_1,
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
    unique_ptr_Scavenger::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_JobTask_0(
    heap: *mut crate::src::heap::heap::Heap,
    pinned_objects: *const PinnedObjects,
) -> __Cr_unique_ptr_JobTask_098f2 {
    let p_1 = rt::operator_new(size_of::<ScavengerCollector_QuarantinedPageSweeper_JobTask>())
        as *mut ScavengerCollector_QuarantinedPageSweeper_JobTask;
    ScavengerCollector_QuarantinedPageSweeper_JobTask::ctor(p_1, heap, pinned_objects);
    __Cr_unique_ptr_JobTask_098f2::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ScavengerJobTask_8024(
    __args: *mut crate::src::heap::heap::Heap,
    __args_2: *mut vector_unique_ptr_Scavenger,
    __args_3: *mut vector_b750,
    __args_4: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    __args_5: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    __args_6: *mut atomic_usize,
) -> unique_ptr_ScavengerJobTask {
    rt::temp!(t_2, vector_b750);
    let p_1 = rt::operator_new(size_of::<ScavengerJobTask>()) as *mut ScavengerJobTask;
    ScavengerJobTask::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_2.p() = vector_b750::__Cr_new_T_8c437(__args_3);
            t_2.live()
        },
        __args_4,
        __args_5,
        __args_6,
    );
    unique_ptr_ScavengerJobTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SemiSpaceNewSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
    initial_semispace_capacity: usize,
    min_semispace_capacity_: usize,
    max_semispace_capacity: usize,
) -> unique_ptr_SemiSpaceNewSpace {
    let p_1 = Malloced::op_new(size_of::<SemiSpaceNewSpace>()) as *mut SemiSpaceNewSpace;
    SemiSpaceNewSpace::ctor(p_1, heap, initial_semispace_capacity, min_semispace_capacity_, max_semispace_capacity);
    unique_ptr_SemiSpaceNewSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_SharedLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<SharedLargeObjectSpace>()) as *mut SharedLargeObjectSpace;
    SharedLargeObjectSpace::ctor(p_1, heap);
    unique_ptr_SharedLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedObjectConveyorHandles_0(
    isolate: *mut Isolate,
) -> unique_ptr_SharedObjectConveyorHandles {
    let p_1 = rt::operator_new(size_of::<SharedObjectConveyorHandles>()) as *mut SharedObjectConveyorHandles;
    SharedObjectConveyorHandles::ctor(p_1, isolate);
    unique_ptr_SharedObjectConveyorHandles::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedReadOnlySpace_0(
    heap: *mut crate::src::heap::heap::Heap,
    artifacts: *mut ReadOnlyArtifacts,
) -> unique_ptr_SharedReadOnlySpace {
    let p_1 = Malloced::op_new(size_of::<SharedReadOnlySpace>()) as *mut SharedReadOnlySpace;
    SharedReadOnlySpace::ctor_ReadOnlyArtifacts_ptr(p_1, heap, artifacts);
    unique_ptr_SharedReadOnlySpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedSpace_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_SharedSpace {
    let p_1 = Malloced::op_new(size_of::<SharedSpace>()) as *mut SharedSpace;
    SharedSpace::ctor(p_1, heap);
    unique_ptr_SharedSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedTrustedLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_SharedTrustedLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<SharedTrustedLargeObjectSpace>()) as *mut SharedTrustedLargeObjectSpace;
    SharedTrustedLargeObjectSpace::ctor(p_1, heap);
    unique_ptr_SharedTrustedLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SharedTrustedSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_SharedTrustedSpace {
    let p_1 = Malloced::op_new(size_of::<SharedTrustedSpace>()) as *mut SharedTrustedSpace;
    SharedTrustedSpace::ctor(p_1, heap);
    unique_ptr_SharedTrustedSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StatisticsExtension_0() -> unique_ptr_StatisticsExtension {
    let p_1 = rt::operator_new(size_of::<StatisticsExtension>()) as *mut StatisticsExtension;
    StatisticsExtension::ctor(p_1);
    unique_ptr_StatisticsExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StickySpace_0(p1: *mut crate::src::heap::heap::Heap) -> unique_ptr_StickySpace {
    let p_1 = Malloced::op_new(size_of::<StickySpace>()) as *mut StickySpace;
    StickySpace::ctor(p_1, p1);
    unique_ptr_StickySpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StressConcurrentAllocationTask_0(
    isolate: *mut Isolate,
) -> unique_ptr_StressConcurrentAllocationTask {
    let p_1 = rt::operator_new(size_of::<StressConcurrentAllocationTask>()) as *mut StressConcurrentAllocationTask;
    StressConcurrentAllocationTask::ctor(p_1, isolate);
    unique_ptr_StressConcurrentAllocationTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StringForwardingTable_0(isolate: *mut Isolate) -> unique_ptr_StringForwardingTable {
    let p_1 = rt::operator_new(size_of::<StringForwardingTable>()) as *mut StringForwardingTable;
    StringForwardingTable::ctor(p_1, isolate);
    unique_ptr_StringForwardingTable::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BlockVector_0(capacity: usize) -> unique_ptr_BlockVector {
    let p_1 =
        rt::operator_new(size_of::<StringForwardingTable_BlockVector>()) as *mut StringForwardingTable_BlockVector;
    StringForwardingTable_BlockVector::ctor(p_1, capacity);
    unique_ptr_BlockVector::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StringTable_0(isolate: *mut Isolate) -> unique_ptr_StringTable {
    let p_1 = rt::operator_new(size_of::<StringTable>()) as *mut StringTable;
    StringTable::ctor(p_1, isolate);
    unique_ptr_StringTable::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Symbolizer_0(instruction_stream_map: *mut InstructionStreamMap) -> unique_ptr_Symbolizer {
    let p_1 = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(p_1, instruction_stream_map);
    unique_ptr_Symbolizer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TaskOnContextDispose_0(
    isolate: *mut Isolate,
    stack_state: EmbedderStackState,
    id: usize,
    gc_count: StrongAlias<GCEpochTag, u32>,
) -> unique_ptr_TaskOnContextDispose {
    let p_1 = rt::operator_new(size_of::<TaskOnContextDispose>()) as *mut TaskOnContextDispose;
    TaskOnContextDispose::ctor(p_1, isolate, stack_state, id, gc_count);
    unique_ptr_TaskOnContextDispose::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Ticker_0(isolate: *mut Isolate, interval_microseconds: i32) -> unique_ptr_Ticker {
    let p_1 = rt::operator_new(size_of::<Ticker>()) as *mut Ticker;
    Ticker::ctor(p_1, isolate, interval_microseconds);
    unique_ptr_Ticker::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TriggerFailureExtension_0() -> unique_ptr_TriggerFailureExtension {
    let p_1 = rt::operator_new(size_of::<TriggerFailureExtension>()) as *mut TriggerFailureExtension;
    TriggerFailureExtension::ctor(p_1);
    unique_ptr_TriggerFailureExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TrustedLargeObjectSpace_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_TrustedLargeObjectSpace {
    let p_1 = Malloced::op_new(size_of::<TrustedLargeObjectSpace>()) as *mut TrustedLargeObjectSpace;
    TrustedLargeObjectSpace::ctor(p_1, heap);
    unique_ptr_TrustedLargeObjectSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TrustedSpace_0(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_TrustedSpace {
    let p_1 = Malloced::op_new(size_of::<TrustedSpace>()) as *mut TrustedSpace;
    TrustedSpace::ctor(p_1, heap);
    unique_ptr_TrustedSpace::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_740a(
    __args: *mut crate::src::heap::heap::Heap,
    __args_2: *mut HeapBase,
    __args_3: shared_ptr<IncrementalMarkingSchedule>,
    __args_4: *mut *mut crate::include::cppgc::platform::Platform,
    __args_5: *const MarkingConfig,
) -> unique_ptr_UnifiedHeapMarker {
    let p_1 = rt::operator_new(size_of::<UnifiedHeapMarker>()) as *mut UnifiedHeapMarker;
    UnifiedHeapMarker::ctor(
        p_1,
        __args,
        __args_2,
        <shared_ptr<IncrementalMarkingSchedule>>::__Cr_new_T_d58d3(__args_3),
        *__args_4,
        *__args_5,
    );
    unique_ptr_UnifiedHeapMarker::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_UnreachableObjectsFilter_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_UnreachableObjectsFilter {
    let p_1 = rt::operator_new(size_of::<UnreachableObjectsFilter>()) as *mut UnreachableObjectsFilter;
    UnreachableObjectsFilter::ctor(p_1, heap);
    unique_ptr_UnreachableObjectsFilter::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Local_0(weak_objects: *mut WeakObjects) -> __Cr_unique_ptr_Local_e0e41 {
    let p_1 = rt::operator_new(size_of::<WeakObjects_Local>()) as *mut WeakObjects_Local;
    WeakObjects_Local::ctor(p_1, weak_objects);
    __Cr_unique_ptr_Local_e0e41::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_d908(heap: *mut crate::src::heap::heap::Heap) -> unique_ptr_YoungGenerationMarkingVisitor_0 {
    let p_1 = rt::operator_new(size_of::<YoungGenerationMarkingVisitor<0>>()) as *mut YoungGenerationMarkingVisitor<0>;
    YoungGenerationMarkingVisitor::<0>::internal_ctor_Heap_ptr_96bfe(p_1, heap);
    unique_ptr_YoungGenerationMarkingVisitor_0::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_38ac(heap: *mut crate::src::heap::heap::Heap) -> __Cr_unique_ptr_7f51_77f51 {
    let p_1 = rt::operator_new(size_of::<YoungGenerationRememberedSetsMarkingWorklist>())
        as *mut YoungGenerationRememberedSetsMarkingWorklist;
    YoungGenerationRememberedSetsMarkingWorklist::ctor(p_1, heap);
    __Cr_unique_ptr_7f51_77f51::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_YoungPendingAllocations_0(
    heap: *mut crate::src::heap::heap::Heap,
) -> unique_ptr_YoungPendingAllocations {
    let p_1 = rt::operator_new(size_of::<YoungPendingAllocations>()) as *mut YoungPendingAllocations;
    YoungPendingAllocations::ctor(p_1, heap);
    unique_ptr_YoungPendingAllocations::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ZoneConsumedPreparseData_0(
    zone: *mut Zone,
    data: *mut ZonePreparseData,
) -> unique_ptr_ZoneConsumedPreparseData {
    let p_1 = rt::operator_new(size_of::<ZoneConsumedPreparseData>()) as *mut ZoneConsumedPreparseData;
    ZoneConsumedPreparseData::ctor(p_1, zone, data);
    unique_ptr_ZoneConsumedPreparseData::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BaselineBatchCompilerJob_0(
    isolate: *mut Isolate,
    task_queue: DirectHandle<WeakFixedArray>,
    batch_size: i32,
) -> unique_ptr_BaselineBatchCompilerJob {
    let p_1 = rt::operator_new(size_of::<BaselineBatchCompilerJob>()) as *mut BaselineBatchCompilerJob;
    BaselineBatchCompilerJob::ctor(p_1, isolate, task_queue, batch_size);
    unique_ptr_BaselineBatchCompilerJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BytecodeOffsetIterator_0(
    mapping_table: Handle<TrustedByteArray>,
    bytecodes: Handle<BytecodeArray>,
) -> unique_ptr_BytecodeOffsetIterator {
    let p_1 = rt::operator_new(size_of::<BytecodeOffsetIterator>()) as *mut BytecodeOffsetIterator;
    BytecodeOffsetIterator::ctor(p_1, mapping_table, bytecodes);
    unique_ptr_BytecodeOffsetIterator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ConcurrentBaselineCompiler_0(isolate: *mut Isolate) -> unique_ptr_ConcurrentBaselineCompiler {
    let p_1 = rt::operator_new(size_of::<ConcurrentBaselineCompiler>()) as *mut ConcurrentBaselineCompiler;
    ConcurrentBaselineCompiler::ctor(p_1, isolate);
    unique_ptr_ConcurrentBaselineCompiler::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_fb45(
    assembler: *mut CodeAssembler,
    type_: CodeAssemblerLabel_Type,
) -> __Cr_unique_ptr_8f9f_18f9f {
    let p_1 =
        rt::operator_new(size_of::<CodeAssemblerExceptionHandlerLabel>()) as *mut CodeAssemblerExceptionHandlerLabel;
    CodeAssemblerExceptionHandlerLabel::ctor(p_1, assembler, type_);
    __Cr_unique_ptr_8f9f_18f9f::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_77d7(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut __Cr_function_fn_101aa,
    __args_5: *const AssemblerOptions,
    __args_6: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *const ProfileDataFromFile,
    __args_10: *mut i32,
) -> unique_ptr_f3d1 {
    rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_4, __Cr_function_fn_101aa);
    rt::temp!(t_2, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
    let p_1 = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_3.p() =
                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                    __args_3,
                );
            t_3.live()
        },
        {
            *t_4.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(__args_4);
            t_4.live()
        },
        __args_5,
        {
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_1b15b(
                t_2.p(),
                *__args_6,
            );
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr_f3d1::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ba0c(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut __Cr_function_fn_101aa,
    __args_5: *const AssemblerOptions,
    __args_6: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *const ProfileDataFromFile,
    __args_10: *mut i32,
) -> unique_ptr_f3d1 {
    rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_4, __Cr_function_fn_101aa);
    rt::temp!(t_2, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
    let p_1 = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_3.p() =
                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                    __args_3,
                );
            t_3.live()
        },
        {
            *t_4.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(__args_4);
            t_4.live()
        },
        __args_5,
        {
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_3f45a(
                t_2.p(),
                *__args_6,
            );
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr_f3d1::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_9fc2(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut __Cr_function_fn_101aa,
    __args_5: *const AssemblerOptions,
    __args_6: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *const ProfileDataFromFile,
    __args_10: *mut i32,
) -> unique_ptr_f3d1 {
    rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_4, __Cr_function_fn_101aa);
    rt::temp!(t_2, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
    let p_1 = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_3.p() =
                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                    __args_3,
                );
            t_3.live()
        },
        {
            *t_4.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(__args_4);
            t_4.live()
        },
        __args_5,
        {
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_ccb8e(
                t_2.p(),
                *__args_6,
            );
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr_f3d1::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_1c52(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut __Cr_function_fn_101aa,
    __args_5: *mut AssemblerOptions,
    __args_6: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *mut rt::c_void,
    __args_10: *mut i32,
) -> unique_ptr_f3d1 {
    rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_3, __Cr_function_fn_101aa);
    rt::temp!(t_4, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
    let p_1 = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_2.p() =
                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                    __args_3,
                );
            t_2.live()
        },
        {
            *t_3.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(__args_4);
            t_3.live()
        },
        __args_5,
        {
            *t_4.p() = __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_new_function_fn_ref_ed6b6(__args_6);
            t_4.live()
        },
        *__args_7,
        *__args_8,
        std::ptr::null::<ProfileDataFromFile>(),
        *__args_10,
    );
    unique_ptr_f3d1::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CodeGenerator_0(
    codegen_zone: *mut Zone,
    frame: *mut Frame,
    linkage: *mut Linkage,
    instructions: *mut InstructionSequence,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    osr_helper: __Cr_optional_15d95<OsrHelper>,
    start_source_position: i32,
    jump_opt: *mut JumpOptimizationInfo,
    options: *const AssemblerOptions,
    builtin: Builtin,
    max_unoptimized_frame_height: usize,
    max_pushed_argument_count: usize,
    debug_name: *const i8,
) -> unique_ptr_CodeGenerator {
    let p_1 = rt::operator_new(size_of::<CodeGenerator>()) as *mut CodeGenerator;
    CodeGenerator::ctor(
        p_1,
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
    unique_ptr_CodeGenerator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PipelineCompilationJob_0(
    isolate: *mut Isolate,
    shared_info: Handle<SharedFunctionInfo>,
    function: Handle<JSFunction>,
    osr_offset: BytecodeOffset,
    code_kind: CodeKind,
) -> unique_ptr_PipelineCompilationJob {
    let p_1 = rt::operator_new(size_of::<PipelineCompilationJob>()) as *mut PipelineCompilationJob;
    PipelineCompilationJob::ctor(p_1, isolate, shared_info, function, osr_offset, code_kind);
    unique_ptr_PipelineCompilationJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_0a6f(
    __args: *mut OptimizedCompilationInfo,
    __args_2: *mut shared_ptr<CompilationStatistics>,
    __args_3: *mut *mut ZoneStats,
) -> unique_ptr_TurbofanPipelineStatistics {
    let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
    TurbofanPipelineStatistics::ctor(
        p_1,
        __args,
        <shared_ptr<CompilationStatistics>>::__Cr_new_T_8c1f9(__args_2),
        *__args_3,
    );
    unique_ptr_TurbofanPipelineStatistics::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_16fa(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut __Cr_function_fn_a4d7b,
    __args_4: *mut __Cr_function_fn_101aa,
    __args_5: *const AssemblerOptions,
    __args_6: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut BytecodeHandlerData,
    __args_10: *mut *const ProfileDataFromFile,
    __args_11: *mut i32,
) -> unique_ptr_c277 {
    rt::temp!(t_3, __Cr_function_fn_a4d7b);
    rt::temp!(t_4, __Cr_function_fn_101aa);
    rt::temp!(t_2, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
    let p_1 = rt::operator_new(size_of::<TurboshaftAssemblerBuiltinCompilationJob>())
        as *mut TurboshaftAssemblerBuiltinCompilationJob;
    TurboshaftAssemblerBuiltinCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        {
            *t_3.p() = __Cr_function_fn_a4d7b::__Cr_new_function_fn_ref_98821(__args_3);
            t_3.live()
        },
        {
            *t_4.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(__args_4);
            t_4.live()
        },
        __args_5,
        {
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_0f66c(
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
    unique_ptr_c277::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_f293(
    __args: *mut Isolate,
    __args_2: *const CanonicalSig,
    __args_3: WrapperCompilationInfo,
    __args_4: *mut unique_ptr_i8_array,
    __args_5: *const AssemblerOptions,
) -> unique_ptr_f13f {
    let p_1 =
        rt::operator_new(size_of::<WasmTurboshaftWrapperCompilationJob>()) as *mut WasmTurboshaftWrapperCompilationJob;
    WasmTurboshaftWrapperCompilationJob::ctor(
        p_1,
        __args,
        __args_2,
        __args_3,
        unique_ptr_i8_array::__Cr_new_T_79e49(__args_4),
        __args_5,
    );
    unique_ptr_f13f::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_InterpreterCompilationJob_0(
    parse_info: *mut ParseInfo,
    literal: *mut FunctionLiteral,
    script: Handle<crate::src::objects::script::Script>,
    allocator: *mut AccountingAllocator,
    eager_inner_literals: *mut vector_FunctionLiteral_ptr,
    local_isolate: *mut LocalIsolate,
) -> unique_ptr_InterpreterCompilationJob {
    let p_1 = rt::operator_new(size_of::<InterpreterCompilationJob>()) as *mut InterpreterCompilationJob;
    InterpreterCompilationJob::ctor(p_1, parse_info, literal, script, allocator, eager_inner_literals, local_isolate);
    unique_ptr_InterpreterCompilationJob::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_c0e0(
    __args: *mut Variable,
    __args_2: HoleCheckMode,
    __args_3: *mut ZoneVector_379b,
) -> unique_ptr_PrototypeAssignments {
    let p_1 = rt::operator_new(size_of::<PrototypeAssignments>()) as *mut PrototypeAssignments;
    (*p_1).var = __args;
    (*p_1).hole_check_mode = __args_2;
    ZoneVector_379b::internal_ctor_T_526a1(&raw mut (*p_1).properties, __args_3);
    (*p_1).duplicates = flat_hash_set_edcb::absl_new_5aaa5();
    unique_ptr_PrototypeAssignments::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_MaglevCodeGenerator_0(
    isolate: *mut LocalIsolate,
    compilation_info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
) -> unique_ptr_MaglevCodeGenerator {
    let p_1 = rt::operator_new(size_of::<MaglevCodeGenerator>()) as *mut MaglevCodeGenerator;
    MaglevCodeGenerator::ctor(p_1, isolate, compilation_info, graph);
    unique_ptr_MaglevCodeGenerator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_BytecodeSequenceNode_0(bytecode: __Cr_optional_15d95<u8>) -> unique_ptr_BytecodeSequenceNode {
    let p_1 = rt::operator_new(size_of::<BytecodeSequenceNode>()) as *mut BytecodeSequenceNode;
    BytecodeSequenceNode::ctor(p_1, bytecode);
    unique_ptr_BytecodeSequenceNode::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_8162(
    __args: weak_ptr<NativeModule>,
    __args_2: *mut CompilationPhase,
    __args_3: *mut *mut IsolateGroup,
) -> unique_ptr_BackgroundCompileJob {
    unique_ptr_BackgroundCompileJob::new_165(rt::new_at(
        rt::operator_new(size_of::<BackgroundCompileJob>()) as *mut BackgroundCompileJob,
        BackgroundCompileJob::new(weak_ptr::<NativeModule>::__Cr_new_T_fe45d(__args), *__args_2, *__args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_ffc0(
    __args: shared_ptr<NativeModule>,
    __args_2: *mut __Cr_function_fn_7a52a,
) -> unique_ptr_c729 {
    rt::temp!(t_2, __Cr_function_fn_7a52a);
    let p_1 = rt::operator_new(size_of::<CallMoreFunctionsCanBeSerializedCallback>())
        as *mut CallMoreFunctionsCanBeSerializedCallback;
    CallMoreFunctionsCanBeSerializedCallback::ctor(p_1, weak_ptr::<NativeModule>::new_T_1172(__args), {
        *t_2.p() = __Cr_function_fn_7a52a::__Cr_new_function_fn_ref_c3a29(__args_2);
        t_2.live()
    });
    unique_ptr_c729::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_a945(
    __args: *mut Isolate,
    __args_2: *mut unique_ptr_usize_ptr,
) -> unique_ptr_ClearWeakScriptHandleTask {
    let p_1 = rt::operator_new(size_of::<ClearWeakScriptHandleTask>()) as *mut ClearWeakScriptHandleTask;
    ClearWeakScriptHandleTask::ctor(p_1, __args, unique_ptr_usize_ptr::new(__args_2));
    unique_ptr_ClearWeakScriptHandleTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_QueueImpl_0(next_steal_task_id: i32) -> unique_ptr_QueueImpl {
    let p_1 = rt::operator_new(size_of::<CompilationUnitQueues_QueueImpl>()) as *mut CompilationUnitQueues_QueueImpl;
    CompilationUnitQueues_QueueImpl::ctor(p_1, next_steal_task_id);
    unique_ptr_QueueImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DebugSideTableBuilder_0() -> unique_ptr_DebugSideTableBuilder {
    let p_1 = rt::operator_new(size_of::<DebugSideTableBuilder>()) as *mut DebugSideTableBuilder;
    DebugSideTableBuilder::ctor(p_1);
    unique_ptr_DebugSideTableBuilder::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_8200(__args: weak_ptr<NativeModule>) -> unique_ptr_ff60 {
    unique_ptr_ff60::new_165(rt::new_at(
        rt::operator_new(size_of::<TriggerCodeCachingAfterTimeoutTask>()) as *mut TriggerCodeCachingAfterTimeoutTask,
        TriggerCodeCachingAfterTimeoutTask::new(weak_ptr::<NativeModule>::__Cr_new_T_fe45d(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_ValidateFunctionsTask_0(
    wire_bytes: base_Vector_d161b<u8>,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    error_out: *mut WasmError,
    detected_features: *mut __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>,
) -> unique_ptr_ValidateFunctionsTask {
    let p_1 = rt::operator_new(size_of::<ValidateFunctionsTask>()) as *mut ValidateFunctionsTask;
    ValidateFunctionsTask::ctor(p_1, wire_bytes, module, enabled_features, error_out, detected_features);
    unique_ptr_ValidateFunctionsTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WasmGCForegroundTask_0(isolate: *mut Isolate) -> unique_ptr_WasmGCForegroundTask {
    let p_1 = rt::operator_new(size_of::<WasmGCForegroundTask>()) as *mut WasmGCForegroundTask;
    WasmGCForegroundTask::ctor(p_1, isolate);
    unique_ptr_WasmGCForegroundTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WriteOutPGOTask_c1e9(__args: *mut weak_ptr<NativeModule>) -> unique_ptr_WriteOutPGOTask {
    unique_ptr_WriteOutPGOTask::new_165(rt::new_at(
        rt::operator_new(size_of::<WriteOutPGOTask>()) as *mut WriteOutPGOTask,
        WriteOutPGOTask::new(weak_ptr::<NativeModule>::__Cr_new_T_c68df(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_CompileTask_0(
    job: *mut AsyncCompileJob,
    on_foreground: bool,
) -> __Cr_unique_ptr_CompileTask_83b8e {
    let p_1 = rt::operator_new(size_of::<AsyncCompileJob_CompileTask>()) as *mut AsyncCompileJob_CompileTask;
    AsyncCompileJob_CompileTask::ctor(p_1, job, on_foreground);
    __Cr_unique_ptr_CompileTask_83b8e::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AsyncStreamingProcessor_0(job: *mut AsyncCompileJob) -> unique_ptr_AsyncStreamingProcessor {
    let p_1 = rt::operator_new(size_of::<AsyncStreamingProcessor>()) as *mut AsyncStreamingProcessor;
    AsyncStreamingProcessor::ctor(p_1, job);
    unique_ptr_AsyncStreamingProcessor::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DebugInfo_0(p1: *mut NativeModule) -> unique_ptr_DebugInfo {
    let p_1 = rt::operator_new(size_of::<DebugInfo>()) as *mut DebugInfo;
    DebugInfo::ctor(p_1, p1);
    unique_ptr_DebugInfo::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DebugInfoImpl_0(native_module: *mut NativeModule) -> unique_ptr_DebugInfoImpl {
    let p_1 = rt::operator_new(size_of::<DebugInfoImpl>()) as *mut DebugInfoImpl;
    DebugInfoImpl::ctor(p_1, native_module);
    unique_ptr_DebugInfoImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DebugSideTable_4c67(
    __args: i32,
    __args_2: *mut __Cr_vector_Entry_37bb5,
) -> unique_ptr_DebugSideTable {
    unique_ptr_DebugSideTable::new_165(rt::new_at(
        rt::operator_new(size_of::<DebugSideTable>()) as *mut DebugSideTable,
        DebugSideTable::new(__args, &mut rt::scoped(__Cr_vector_Entry_37bb5::__Cr_new_T_8c437(__args_2)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_DeserializeCodeTask_0(
    deserializer: *mut NativeModuleDeserializer,
    reloc_queue: *mut DeserializationQueue,
) -> unique_ptr_DeserializeCodeTask {
    let p_1 = rt::operator_new(size_of::<DeserializeCodeTask>()) as *mut DeserializeCodeTask;
    DeserializeCodeTask::ctor(p_1, deserializer, reloc_queue);
    unique_ptr_DeserializeCodeTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ModuleDecoderImpl_0(
    enabled_features: WasmEnabledFeatures,
    wire_bytes: base_Vector_d161b<u8>,
    detected_features: *mut WasmDetectedFeatures,
    tracer: *mut ITracer,
) -> unique_ptr_ModuleDecoderImpl {
    let p_1 = rt::operator_new(size_of::<ModuleDecoderImpl>()) as *mut ModuleDecoderImpl;
    ModuleDecoderImpl::ctor(p_1, enabled_features, wire_bytes, detected_features, tracer);
    unique_ptr_ModuleDecoderImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NamesProvider_0(
    module: *const WasmModule,
    wire_bytes: base_Vector_d161b<u8>,
) -> unique_ptr_NamesProvider {
    let p_1 = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
    NamesProvider::ctor(p_1, module, wire_bytes);
    unique_ptr_NamesProvider::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OffsetsProvider_0() -> unique_ptr_OffsetsProvider {
    let p_1 = rt::operator_new(size_of::<OffsetsProvider>()) as *mut OffsetsProvider;
    OffsetsProvider::ctor(p_1);
    unique_ptr_OffsetsProvider::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_06ba(__args: *mut vector_BigO, __args_2: *mut vector_BigO) -> unique_ptr_ProfileInformation {
    unique_ptr_ProfileInformation::new_165(rt::new_at(
        rt::operator_new(size_of::<ProfileInformation>()) as *mut ProfileInformation,
        ProfileInformation::new(
            &mut rt::scoped(vector_BigO::__Cr_new_T_8c437(__args)).0,
            &mut rt::scoped(vector_BigO::__Cr_new_T_8c437(__args_2)).0,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_StreamingDecoder_65a8(
    __args: *mut unique_ptr_StreamingProcessor,
) -> unique_ptr_StreamingDecoder {
    let p_1 = rt::operator_new(size_of::<StreamingDecoder>()) as *mut StreamingDecoder;
    StreamingDecoder::ctor(p_1, unique_ptr_StreamingProcessor::new(__args));
    unique_ptr_StreamingDecoder::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DecodeFunctionLength_0(
    section_buffer: *mut StreamingDecoder_SectionBuffer,
    buffer_offset: usize,
    num_remaining_functions: usize,
) -> unique_ptr_DecodeFunctionLength {
    let p_1 = rt::operator_new(size_of::<StreamingDecoder_DecodeFunctionLength>())
        as *mut StreamingDecoder_DecodeFunctionLength;
    StreamingDecoder_DecodeFunctionLength::ctor(p_1, section_buffer, buffer_offset, num_remaining_functions);
    unique_ptr_DecodeFunctionLength::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_IsolateInfo_0(isolate: *mut Isolate, log_code: bool) -> unique_ptr_IsolateInfo {
    let p_1 = rt::operator_new(size_of::<WasmEngine_IsolateInfo>()) as *mut WasmEngine_IsolateInfo;
    WasmEngine_IsolateInfo::ctor(p_1, isolate, log_code);
    unique_ptr_IsolateInfo::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_LogCodesTask_0(isolate: *mut Isolate) -> unique_ptr_LogCodesTask {
    let p_1 = rt::operator_new(size_of::<WasmEngine_LogCodesTask>()) as *mut WasmEngine_LogCodesTask;
    WasmEngine_LogCodesTask::ctor(p_1, isolate);
    unique_ptr_LogCodesTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NativeModuleInfo_4697(__args: shared_ptr<NativeModule>) -> unique_ptr_NativeModuleInfo {
    unique_ptr_NativeModuleInfo::new_165(rt::new_at(
        rt::operator_new(size_of::<WasmEngine_NativeModuleInfo>()) as *mut WasmEngine_NativeModuleInfo,
        WasmEngine_NativeModuleInfo::new(weak_ptr::<NativeModule>::new_T_1172(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_WasmFunctionCoverageData_0(
    code_ranges: base_Vector_d161b<WasmCodeRange>,
) -> unique_ptr_WasmFunctionCoverageData {
    let p_1 = rt::operator_new(size_of::<WasmFunctionCoverageData>()) as *mut WasmFunctionCoverageData;
    WasmFunctionCoverageData::ctor(p_1, code_ranges);
    unique_ptr_WasmFunctionCoverageData::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WasmModuleSourceMap_0(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    src_map_str: Local<crate::include::v8_primitive::String_>,
) -> unique_ptr_WasmModuleSourceMap {
    let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
    WasmModuleSourceMap::ctor(p_1, v8_isolate, src_map_str);
    unique_ptr_WasmModuleSourceMap::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DefaultJobHandle_09ce(
    __args: *mut shared_ptr<DefaultJobState>,
) -> unique_ptr_DefaultJobHandle {
    let p_1 = rt::operator_new(size_of::<DefaultJobHandle>()) as *mut DefaultJobHandle;
    DefaultJobHandle::ctor(p_1, <shared_ptr<DefaultJobState>>::__Cr_new_T_8c1f9(__args));
    unique_ptr_DefaultJobHandle::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DefaultJobWorker_c68e(
    __args: shared_ptr<DefaultJobState>,
    __args_2: *mut *mut JobTask,
) -> unique_ptr_DefaultJobWorker {
    unique_ptr_DefaultJobWorker::new_165(rt::new_at(
        rt::operator_new(size_of::<DefaultJobWorker>()) as *mut DefaultJobWorker,
        DefaultJobWorker::new(weak_ptr::<DefaultJobState>::new_T_1172(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_DefaultPlatform_09e8(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut __Cr_unique_ptr_TracingController_f7ec3,
    __args_4: *mut PriorityMode,
) -> unique_ptr_DefaultPlatform {
    let p_1 = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::ctor(p_1, __args, __args_2, __Cr_unique_ptr_TracingController_f7ec3::new(__args_3), *__args_4);
    unique_ptr_DefaultPlatform::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DefaultPlatform_e7f2(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut __Cr_unique_ptr_TracingController_f7ec3,
) -> unique_ptr_DefaultPlatform {
    let p_1 = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::ctor(
        p_1,
        __args,
        __args_2,
        __Cr_unique_ptr_TracingController_f7ec3::new(__args_3),
        priority_mode::kDontApply,
    );
    unique_ptr_DefaultPlatform::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WorkerThread_0(
    runner: *mut DefaultWorkerThreadsTaskRunner,
    priority: Thread_Priority,
) -> unique_ptr_WorkerThread {
    let p_1 = rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunner_WorkerThread>())
        as *mut DefaultWorkerThreadsTaskRunner_WorkerThread;
    DefaultWorkerThreadsTaskRunner_WorkerThread::ctor(p_1, runner, priority);
    unique_ptr_WorkerThread::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_TracingController_0() -> __Cr_unique_ptr_TracingController_8df68 {
    let p_1 = rt::operator_new(size_of::<crate::include::libplatform::v8_tracing::TracingController>())
        as *mut crate::include::libplatform::v8_tracing::TracingController;
    crate::include::libplatform::v8_tracing::TracingController::ctor(p_1);
    __Cr_unique_ptr_TracingController_8df68::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Notification_d77c(
    __args: *const i8,
    __args_2: *mut unique_ptr_Serializable,
) -> unique_ptr_Notification {
    unique_ptr_Notification::new_165(rt::new_at(
        rt::operator_new(size_of::<Notification>()) as *mut Notification,
        Notification::new(__args, unique_ptr_Serializable::new(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_PreSerialized_vector_u8_0(__args: *mut vector_JsType) -> unique_ptr_PreSerialized {
    unique_ptr_PreSerialized::new_165(rt::new_at(
        rt::operator_new(size_of::<PreSerialized>()) as *mut PreSerialized,
        PreSerialized::new(&mut rt::scoped(vector_JsType::__Cr_new_T_8c437(__args)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_ProtocolError_DispatchResponse_0(__args: *mut DispatchResponse) -> unique_ptr_ProtocolError {
    rt::temp!(t_2, DispatchResponse);
    let p_1 = rt::operator_new(size_of::<ProtocolError>()) as *mut ProtocolError;
    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(t_2.p(), __args);
    ProtocolError::ctor(p_1, t_2.live());
    unique_ptr_ProtocolError::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Response_i32_ref_dadf(
    __args: i32,
    __args_2: *mut unique_ptr_Serializable,
) -> unique_ptr_Response {
    unique_ptr_Response::new_165(rt::new_at(
        rt::operator_new(size_of::<Response>()) as *mut Response,
        Response::new(__args, unique_ptr_Serializable::new(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_WeakPtr_0(dispatcher: *mut DomainDispatcher) -> unique_ptr_WeakPtr {
    let p_1 = rt::operator_new(size_of::<DomainDispatcher_WeakPtr>()) as *mut DomainDispatcher_WeakPtr;
    DomainDispatcher_WeakPtr::ctor(p_1, dispatcher);
    unique_ptr_WeakPtr::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_72f4(
    __args: shared_ptr<vector_JsType, *const vector_JsType>,
    __args_2: *mut __Cr_span_af3c9<u8, *const u8>,
) -> unique_ptr_IncomingDeferredMessage {
    unique_ptr_IncomingDeferredMessage::new_165(rt::new_at(
        rt::operator_new(size_of::<IncomingDeferredMessage>()) as *mut IncomingDeferredMessage,
        IncomingDeferredMessage::new(
            shared_ptr::<vector_JsType, *const vector_JsType>::__Cr_new_T_d58d3(__args),
            *__args_2,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_5151(
    __args: *mut *mut rt::c_void,
    __args_2: *mut __Cr_span_af3c9<u8, *const u8>,
) -> unique_ptr_IncomingDeferredMessage {
    unique_ptr_IncomingDeferredMessage::new_165(rt::new_at(
        rt::operator_new(size_of::<IncomingDeferredMessage>()) as *mut IncomingDeferredMessage,
        IncomingDeferredMessage::new(
            shared_ptr::<vector_JsType, *const vector_JsType>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<
                rt::c_void,
            >()),
            *__args_2,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_1a11(__args: *mut unique_ptr_Serializable) -> unique_ptr_OutgoingDeferredMessage {
    unique_ptr_OutgoingDeferredMessage::new_165(rt::new_at(
        rt::operator_new(size_of::<OutgoingDeferredMessage>()) as *mut OutgoingDeferredMessage,
        OutgoingDeferredMessage::new(unique_ptr_Serializable::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_ObjectMirror_0(
    value: Local<crate::include::v8_object::Object>,
    description: *const String16,
) -> unique_ptr_ObjectMirror {
    let p_1 = rt::operator_new(size_of::<ObjectMirror>()) as *mut ObjectMirror;
    ObjectMirror::ctor(p_1, value, description);
    unique_ptr_ObjectMirror::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectMirror_0_String16_ref(
    value: Local<crate::include::v8_object::Object>,
    subtype: *const String16,
    description: *const String16,
) -> unique_ptr_ObjectMirror {
    let p_1 = rt::operator_new(size_of::<ObjectMirror>()) as *mut ObjectMirror;
    ObjectMirror::ctor_String16_ref(p_1, value, subtype, description);
    unique_ptr_ObjectMirror::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_fe31(
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_2: Local<Primitive>,
    __args_3: *const i8,
) -> unique_ptr_PrimitiveValueMirror {
    rt::temp!(t_2, String16);
    let p_1 = rt::operator_new(size_of::<PrimitiveValueMirror>()) as *mut PrimitiveValueMirror;
    PrimitiveValueMirror::ctor(p_1, __args, __args_2, {
        String16::ctor_i8_ptr(t_2.p(), __args_3);
        t_2.live()
    });
    unique_ptr_PrimitiveValueMirror::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StringBuffer16_String16_0(__args: *mut String16) -> unique_ptr_StringBuffer16 {
    rt::temp!(t_2, String16);
    let p_1 = rt::operator_new(size_of::<StringBuffer16>()) as *mut StringBuffer16;
    String16::v8_inspector_ctor_String16_ref_63135(t_2.p(), __args);
    StringBuffer16::ctor(p_1, t_2.live());
    unique_ptr_StringBuffer16::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StringBuffer8_vector_u8_0(__args: *mut vector_JsType) -> unique_ptr_StringBuffer8 {
    unique_ptr_StringBuffer8::new_165(rt::new_at(
        rt::operator_new(size_of::<StringBuffer8>()) as *mut StringBuffer8,
        StringBuffer8::new(&mut rt::scoped(vector_JsType::__Cr_new_T_8c437(__args)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_ContextCollectedCallbacks_0(
    data: *mut InspectedContext_WeakCallbackData,
) -> unique_ptr_ContextCollectedCallbacks {
    let p_1 = rt::operator_new(size_of::<InspectedContext_ContextCollectedCallbacks>())
        as *mut InspectedContext_ContextCollectedCallbacks;
    InspectedContext_ContextCollectedCallbacks::ctor(p_1, data);
    unique_ptr_ContextCollectedCallbacks::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_V8DebuggerScript_0(
    isolate: *mut crate::include::v8_isolate::Isolate,
    script: Local<crate::src::debug::debug_interface::Script>,
    hadCompileError: bool,
    executionContextId: i32,
    agent: *mut V8DebuggerAgentImpl,
    client: *mut V8InspectorClient,
) -> unique_ptr_V8DebuggerScript {
    let p_1 = rt::operator_new(size_of::<V8DebuggerScript>()) as *mut V8DebuggerScript;
    V8DebuggerScript::ctor(p_1, isolate, script, hadCompileError, executionContextId, agent, client);
    unique_ptr_V8DebuggerScript::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_GCTask_94a7(
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_2: shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
) -> __Cr_unique_ptr_GCTask_59481 {
    __Cr_unique_ptr_GCTask_59481::new_165(rt::new_at(
        rt::operator_new(size_of::<V8HeapProfilerAgentImpl_GCTask>()) as *mut V8HeapProfilerAgentImpl_GCTask,
        V8HeapProfilerAgentImpl_GCTask::new(
            __args,
            <shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>>::__Cr_new_T_d58d3(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_HeapSnapshotTask_e8db(
    __args: *mut V8HeapProfilerAgentImpl,
    __args_2: shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
    __args_3: *mut V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions,
    __args_4: *mut unique_ptr_TakeHeapSnapshotCallback,
) -> unique_ptr_HeapSnapshotTask {
    unique_ptr_HeapSnapshotTask::new_165(rt::new_at(
        rt::operator_new(size_of::<V8HeapProfilerAgentImpl_HeapSnapshotTask>())
            as *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
        V8HeapProfilerAgentImpl_HeapSnapshotTask::new(
            __args,
            <shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>>::__Cr_new_T_d58d3(__args_2),
            *__args_3,
            unique_ptr_TakeHeapSnapshotCallback::new(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_TerminateTask_eea2(
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_2: shared_ptr<V8InspectorImpl_EvaluateScope_CancelToken>,
) -> unique_ptr_TerminateTask {
    unique_ptr_TerminateTask::new_165(rt::new_at(
        rt::operator_new(size_of::<V8InspectorImpl_EvaluateScope_TerminateTask>())
            as *mut V8InspectorImpl_EvaluateScope_TerminateTask,
        V8InspectorImpl_EvaluateScope_TerminateTask::new(
            __args,
            <shared_ptr<V8InspectorImpl_EvaluateScope_CancelToken>>::__Cr_new_T_d58d3(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_V8Regex_0(
    p1: *mut V8InspectorImpl,
    p2: *const String16,
    caseSensitive: bool,
    multiline: bool,
) -> unique_ptr_V8Regex {
    let p_1 = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
    V8Regex::ctor(p_1, p1, p2, caseSensitive, multiline);
    unique_ptr_V8Regex::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WrapOptions_0(p1: *mut WrapOptions) -> unique_ptr_WrapOptions {
    let p_1 = rt::operator_new(size_of::<WrapOptions>()) as *mut WrapOptions;
    WrapOptions::ctor(p_1, p1);
    unique_ptr_WrapOptions::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b6910(
    frontendChannel: *mut FrontendChannel,
    backend: *mut Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_9092a {
    let p_1 = rt::operator_new(size_of::<DomainDispatcherImpl>()) as *mut DomainDispatcherImpl;
    DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_9092a::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_e436d(
    frontendChannel: *mut FrontendChannel,
    backend: *mut crate::gen_::src::inspector::protocol::Debugger::Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_dc3f1 {
    let p_1 = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl>())
        as *mut crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl;
    crate::gen_::src::inspector::protocol::Debugger::DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_dc3f1::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_0c9d(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_CollectGarbageCallbackImpl {
    let p_1 = rt::operator_new(size_of::<CollectGarbageCallbackImpl>()) as *mut CollectGarbageCallbackImpl;
    CollectGarbageCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_CollectGarbageCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_3176e(
    frontendChannel: *mut FrontendChannel,
    backend: *mut crate::gen_::src::inspector::protocol::HeapProfiler::Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_4dfe4 {
    let p_1 = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl>())
        as *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl;
    crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_4dfe4::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_07cb(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_TakeHeapSnapshotCallbackImpl {
    let p_1 = rt::operator_new(size_of::<TakeHeapSnapshotCallbackImpl>()) as *mut TakeHeapSnapshotCallbackImpl;
    TakeHeapSnapshotCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_TakeHeapSnapshotCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Object_1baf(__args: *mut unique_ptr_DictionaryValue) -> unique_ptr_Object {
    let p_1 = rt::operator_new(size_of::<Object>()) as *mut Object;
    Object::ctor(p_1, unique_ptr_DictionaryValue::new(__args));
    unique_ptr_Object::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b12b2(
    frontendChannel: *mut FrontendChannel,
    backend: *mut crate::gen_::src::inspector::protocol::Profiler::Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_d24ed {
    let p_1 = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl>())
        as *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl;
    crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_d24ed::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_dfe4(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_AwaitPromiseCallbackImpl {
    let p_1 = rt::operator_new(size_of::<AwaitPromiseCallbackImpl>()) as *mut AwaitPromiseCallbackImpl;
    AwaitPromiseCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_AwaitPromiseCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_0440(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_CallFunctionOnCallbackImpl {
    let p_1 = rt::operator_new(size_of::<CallFunctionOnCallbackImpl>()) as *mut CallFunctionOnCallbackImpl;
    CallFunctionOnCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_CallFunctionOnCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_99914(
    frontendChannel: *mut FrontendChannel,
    backend: *mut crate::gen_::src::inspector::protocol::Runtime::Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_f1857 {
    let p_1 = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl>())
        as *mut crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl;
    crate::gen_::src::inspector::protocol::Runtime::DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_f1857::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_055d(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_EvaluateCallbackImpl {
    let p_1 = rt::operator_new(size_of::<EvaluateCallbackImpl>()) as *mut EvaluateCallbackImpl;
    EvaluateCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_EvaluateCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_e9f3(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_RunScriptCallbackImpl {
    let p_1 = rt::operator_new(size_of::<RunScriptCallbackImpl>()) as *mut RunScriptCallbackImpl;
    RunScriptCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_RunScriptCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_2b0f(
    __args: *mut unique_ptr_WeakPtr,
    __args_2: *mut Dispatchable,
) -> unique_ptr_TerminateExecutionCallbackImpl {
    let p_1 = rt::operator_new(size_of::<TerminateExecutionCallbackImpl>()) as *mut TerminateExecutionCallbackImpl;
    TerminateExecutionCallbackImpl::ctor(p_1, unique_ptr_WeakPtr::new(__args), __args_2);
    unique_ptr_TerminateExecutionCallbackImpl::new_165(p_1)
}

#[inline]
pub unsafe fn __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_f574c(
    frontendChannel: *mut FrontendChannel,
    backend: *mut crate::gen_::src::inspector::protocol::Schema::Backend,
) -> __Cr_unique_ptr_DomainDispatcherImpl_4747e {
    let p_1 = rt::operator_new(size_of::<crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl>())
        as *mut crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl;
    crate::gen_::src::inspector::protocol::Schema::DomainDispatcherImpl::ctor(p_1, frontendChannel, backend);
    __Cr_unique_ptr_DomainDispatcherImpl_4747e::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_atomic_bool_array_0(__n: usize) -> unique_ptr_atomic_bool_array {
    let p_1 = rt::operator_new(rt::array_size::<__Cr_atomic_d82f7<bool>>(__n, 0)) as *mut __Cr_atomic_d82f7<bool>;
    rt::construct_array(p_1, __n, |e_2| *e_2 = <__Cr_atomic_d82f7<bool>>::__Cr_new_19f88());
    unique_ptr_atomic_bool_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

#[inline]
pub unsafe fn make_unique_atomic_u32_array_0(__n: usize) -> unique_ptr_atomic_u32_array {
    let p_1 = rt::operator_new(rt::array_size::<atomic_u32>(__n, 0)) as *mut atomic_u32;
    rt::construct_array(p_1, __n, |e_2| *e_2 = atomic_u32::__Cr_new_4bc4e());
    unique_ptr_atomic_u32_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

#[inline]
pub unsafe fn make_unique_atomic_WellKnownImport_array_0(__n: usize) -> unique_ptr_atomic_WellKnownImport_array {
    let p_1 = rt::operator_new(rt::array_size::<__Cr_atomic_d82f7<u8>>(__n, 0)) as *mut __Cr_atomic_d82f7<u8>;
    rt::construct_array(p_1, __n, |e_2| *e_2 = <__Cr_atomic_d82f7<u8>>::__Cr_new_dc3fc());
    unique_ptr_atomic_WellKnownImport_array::new___private_constructor_tag(
        rt::zeroed!(__private_constructor_tag),
        p_1,
        __n,
    )
}

#[inline]
pub unsafe fn make_unique_a40d(__n: usize) -> __Cr_unique_ptr_55b7_f55b7 {
    let p_1 = rt::start_array::<unique_ptr_WasmFunctionCoverageData, _>(
        rt::operator_new(rt::array_size::<unique_ptr_WasmFunctionCoverageData>(
            __n,
            rt::array_cookie::<unique_ptr_WasmFunctionCoverageData>(),
        )),
        __n,
    );
    rt::construct_array(p_1, __n, |e_2| *e_2 = unique_ptr_WasmFunctionCoverageData::new_157());
    __Cr_unique_ptr_55b7_f55b7::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

#[inline]
pub unsafe fn make_unique_18cf(__n: usize) -> unique_ptr_OptimizingCompileTaskState_array {
    let p_1 = rt::operator_new_aligned(rt::array_size::<OptimizingCompileTaskState>(__n, 0), 64usize)
        as *mut OptimizingCompileTaskState;
    p_1.write_bytes(0, __n);
    unique_ptr_OptimizingCompileTaskState_array::new___private_constructor_tag(
        rt::zeroed!(__private_constructor_tag),
        p_1,
        __n,
    )
}

#[inline]
pub unsafe fn make_unique_WasmCodePointer_array_0(__n: usize) -> unique_ptr_WasmCodePointer_array {
    let p_1 = rt::operator_new(rt::array_size::<WasmCodePointer>(__n, 0)) as *mut WasmCodePointer;
    rt::construct_array(p_1, __n, |e_2| *e_2 = WasmCodePointer::new());
    unique_ptr_WasmCodePointer_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

#[inline]
pub unsafe fn make_unique_WasmDeoptEntry_array_0(__n: usize) -> unique_ptr_WasmDeoptEntry_array {
    let p_1 = rt::operator_new(rt::array_size::<WasmDeoptEntry>(__n, 0)) as *mut WasmDeoptEntry;
    rt::construct_array(p_1, __n, |e_2| *e_2 = WasmDeoptEntry::new());
    unique_ptr_WasmDeoptEntry_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

pub unsafe fn make_unique_for_overwrite_CallSiteFeedback_array_0(__n: usize) -> unique_ptr_CallSiteFeedback_array {
    let p_1 = rt::start_array::<CallSiteFeedback, _>(
        rt::operator_new(rt::array_size::<CallSiteFeedback>(__n, rt::array_cookie::<CallSiteFeedback>())),
        __n,
    );
    rt::construct_array(p_1, __n, |e_2| *e_2 = CallSiteFeedback::new());
    unique_ptr_CallSiteFeedback_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

pub unsafe fn make_unique_for_overwrite_Value_array_0(__n: usize) -> unique_ptr_Value_array {
    let p_1 = rt::operator_new(rt::array_size::<DebugSideTable_Entry_Value>(__n, 0)) as *mut DebugSideTable_Entry_Value;
    rt::construct_array(p_1, __n, |e_2| *e_2 = DebugSideTable_Entry_Value::new());
    unique_ptr_Value_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

pub unsafe fn make_unique_for_overwrite_Unit_array_0(__n: usize) -> unique_ptr_Unit_array {
    let p_1 = rt::operator_new(rt::array_size::<ValidateFunctionsStreamingJobData_Unit>(__n, 0))
        as *mut ValidateFunctionsStreamingJobData_Unit;
    rt::construct_array(p_1, __n, |e_2| *e_2 = ValidateFunctionsStreamingJobData_Unit::new());
    unique_ptr_Unit_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

pub unsafe fn make_unique_for_overwrite_ValueType_array_0(__n: usize) -> unique_ptr_ValueType_array {
    let p_1 = rt::operator_new(rt::array_size::<ValueType>(__n, 0)) as *mut ValueType;
    rt::construct_array(p_1, __n, |e_2| *e_2 = ValueType::new());
    unique_ptr_ValueType_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

pub unsafe fn make_unique_for_overwrite_WasmCodeRange_array_0(__n: usize) -> unique_ptr_WasmCodeRange_array {
    let p_1 = rt::operator_new(rt::array_size::<WasmCodeRange>(__n, 0)) as *mut WasmCodeRange;
    rt::construct_array(p_1, __n, |e_2| *e_2 = WasmCodeRange::new());
    unique_ptr_WasmCodeRange_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}

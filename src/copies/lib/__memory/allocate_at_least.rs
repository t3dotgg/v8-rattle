//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId};
use crate::include::v8_local_handle::{
    LocalUnchecked_Array, LocalUnchecked_Context, LocalUnchecked_Message, LocalUnchecked_Module, LocalUnchecked_Name,
    LocalUnchecked_Value, Local_Value,
};
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object, Global_String_, v8_Global_Script_12db9};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNode_LineTick, HeapStatsUpdate,
};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__memory::allocate_at_least::{
    __allocation_result_i8_ptr, __allocation_result_pair_string_string_ptr, __allocation_result_string_ptr,
    __allocation_result_usize_ptr,
};
use crate::lib::__memory::allocator::{allocator_i8, allocator_pair_string_string, allocator_string};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __Cr_shared_ptr_BackingStore_e6e27, shared_ptr_AsyncStackTrace,
    shared_ptr_Global_Value, shared_ptr_NativeModule, shared_ptr_SectionBuffer, shared_ptr_StackFrame,
    shared_ptr_V8DebuggerScript, weak_ptr_NativeModule,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::regex::{__state_i8, csub_match, ssub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::small_vector::SmallVector_OpIndex_2;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::Vector_const_i8;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35, SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    SnapshotTableEntry_OpIndex_VariableData, SnapshotTableEntry_Type_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_NoKeyData, SnapshotTableEntry_ValueNode_ptr_ObjectField,
    SnapshotTableEntry_ValueType_NoKeyData, SnapshotTableEntry_bool_NoKeyData,
    SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_SnapshotData,
    SnapshotTable_MapMaskAndOr_SnapshotData, SnapshotTable_OpIndex_VariableData_SnapshotData,
    SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_BasicBlock_ptr_573b6, __Cr_allocator_BasicBlock_ptr_c2c1c, __Cr_allocator_BreakLocation_33438,
    __Cr_allocator_BreakLocation_c2df6, __Cr_allocator_CallbackData_92c6a, __Cr_allocator_CallbackData_b32e3,
    __Cr_allocator_Chunk_1ecb3, __Cr_allocator_Chunk_35e99, __Cr_allocator_Chunk_3b87f, __Cr_allocator_Chunk_8f89b,
    __Cr_allocator_Declaration_6afc9, __Cr_allocator_Declaration_7de0e, __Cr_allocator_Edge_0b36a,
    __Cr_allocator_Edge_78ffc, __Cr_allocator_Entry_2fd08, __Cr_allocator_Entry_6c963, __Cr_allocator_Entry_e4865,
    __Cr_allocator_Entry_f5b9f, __Cr_allocator_JsonContinuation_113fc, __Cr_allocator_JsonContinuation_82d90,
    __Cr_allocator_Node_ptr_1afdd, __Cr_allocator_Node_ptr_44b5c, __Cr_allocator_Node_ptr_7b282,
    __Cr_allocator_Node_ptr_b265c, __Cr_allocator_NormalPage_ptr_7e188, __Cr_allocator_NormalPage_ptr_d561b,
    __Cr_allocator_Segment_030b8, __Cr_allocator_Segment_15938, __Cr_allocator_Segment_396e8,
    __Cr_allocator_Segment_87a5c, __Cr_allocator_Segment_d2fd7, __Cr_allocator_State_ptr_7441a,
    __Cr_allocator_State_ptr_7c41a, __Cr_allocator_Type_a33b9, __Cr_allocator_UnresolvedForwardRef_700a2,
    __Cr_allocator_UnresolvedForwardRef_e51f5, __Cr_allocator_Value_dfcb7, __Cr_allocator_Variable_ptr_247c4,
    __Cr_allocator_Variable_ptr_3c9eb, __Cr_allocator_pair_fn_void_ptr_54781, __Cr_allocator_pair_fn_void_ptr_ae888,
    __Cr_allocator_pair_fn_void_ptr_c5b6e, __Cr_allocator_pair_span_const_u8_member_342fa,
    __Cr_allocator_pair_span_const_u8_member_5e32e, __Cr_allocator_pair_span_const_u8_member_652cf,
    __Cr_allocator_pair_span_const_u8_member_c6b1d, __Cr_allocator_pair_span_const_u8_member_d22bc,
    __Cr_allocator_pair_span_const_u8_member_e9219, __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6,
    __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90, __Cr_allocator_shared_ptr_BackingStore_47487,
    __Cr_allocator_shared_ptr_BackingStore_65a1d, __Cr_allocator_u16_52d2b, __Cr_allocator_u16_bd7c8,
    __Cr_allocator_unique_ptr_CallFrame_5d0d1, __Cr_allocator_unique_ptr_CallFrame_f9716,
    __Cr_allocator_unique_ptr_Domain_955a0, __Cr_allocator_unique_ptr_Domain_d0fea,
    __Cr_allocator_unique_ptr_SearchMatch_33610, __Cr_allocator_unique_ptr_SearchMatch_4d78a, allocator_0743,
    allocator_0d07, allocator_0fb7, allocator_146d, allocator_1e21, allocator_1e5e, allocator_1ee2, allocator_1fb8,
    allocator_20af, allocator_27b1, allocator_2dfd, allocator_2eef, allocator_3177, allocator_33a1, allocator_3b7b,
    allocator_47f1, allocator_49c8, allocator_49d4, allocator_5010, allocator_5d48, allocator_69af, allocator_70da,
    allocator_772a, allocator_788d, allocator_7958, allocator_7b3a, allocator_8015, allocator_8103, allocator_9153,
    allocator_92dc, allocator_93ac, allocator_9892, allocator_9a7d, allocator_9b49, allocator_9d6e,
    allocator_AddressRegion, allocator_Allocation, allocator_AllocationObserverCounter,
    allocator_AllocationObserver_ptr, allocator_AllocationTraceNode_ptr, allocator_BackrefLocation,
    allocator_BasePage_ptr, allocator_BaselineCompilerTask, allocator_BigUnit, allocator_Block, allocator_Builtin,
    allocator_BuiltinDensitySlot, allocator_BuiltinLookupEntry, allocator_BytecodeArgument,
    allocator_BytecodeArgumentCheck, allocator_BytecodeArgumentMapping, allocator_CachedDebuggingCode,
    allocator_CachedScript_ptr, allocator_CanonicalTypeIndex, allocator_CaseInfo, allocator_Cluster_ptr,
    allocator_CodeCommentEntry, allocator_CodeEntryAndPosition, allocator_CodeEntry_ptr, allocator_CodeSpaceData,
    allocator_CompiledWasmModule, allocator_ConcurrentMajorSweeper, allocator_ConcurrentMinorSweeper,
    allocator_ContainerState, allocator_ContextChainElement, allocator_ContextWorklistPair, allocator_CoverageBlock,
    allocator_CoverageFunction, allocator_CoverageScript, allocator_CpuProfileDeoptFrame,
    allocator_CpuProfileDeoptInfo, allocator_CustomSectionOffset, allocator_DebugSymbols,
    allocator_DeferredCodeInfo_ptr, allocator_DeferredFinalizationJobData, allocator_DelayedEntry,
    allocator_DeoptimizationLiteral, allocator_DeserializationUnit, allocator_DictionaryValue_ptr,
    allocator_DirectHandleUnchecked_BigInt, allocator_DirectHandleUnchecked_HeapObject,
    allocator_DirectHandleUnchecked_JSPromise, allocator_DirectHandleUnchecked_JSReceiver,
    allocator_DirectHandleUnchecked_Map, allocator_DirectHandleUnchecked_Object,
    allocator_DirectHandleUnchecked_Script, allocator_DirectHandleUnchecked_String_, allocator_DisassemblyChunk,
    allocator_EagerDeoptInfo_ptr, allocator_ElementsKind, allocator_EntryBuilder, allocator_EntryInfo,
    allocator_EntryMirror, allocator_EntrySourceLocation, allocator_EnvelopeEncoder, allocator_ExportData,
    allocator_ExternalPointerRegistryEntry, allocator_ExternalPointerSlot, allocator_Flag, allocator_Flag_ptr,
    allocator_FunctionInfo_ptr, allocator_FunctionLiteral_ptr, allocator_GeneratorSplitEdge,
    allocator_GlobalTraceEntry, allocator_Global_ArrayBuffer, allocator_Global_Object, allocator_Global_Script,
    allocator_Global_String_, allocator_Handle_BytecodeArray, allocator_Handle_Code, allocator_Handle_HeapObject,
    allocator_Handle_JSFunction, allocator_Handle_JSObject, allocator_Handle_JSTypedArray,
    allocator_Handle_NativeContext, allocator_Handle_Object, allocator_Handle_PrototypeInfo,
    allocator_Handle_ScopeInfo, allocator_Handle_Script, allocator_Handle_SharedFunctionInfo, allocator_HeapBase_ptr,
    allocator_HeapEntry_ptr, allocator_HeapGraphEdge_ptr, allocator_HeapObjectAllocationTracker_ptr,
    allocator_HeapSnapshotTask_ptr, allocator_HeapStatsUpdate, allocator_ICInfo, allocator_InlinedFunctionHolder,
    allocator_InliningTree_ptr, allocator_InternalPropertyMirror, allocator_IsCompiledScope, allocator_Isolate_ptr,
    allocator_JSDispatchHandle, allocator_Job_ptr, allocator_JumpInfo, allocator_JumpTableInfoEntry,
    allocator_LabelInfo, allocator_LargePage_ptr, allocator_LayoutDescription, allocator_LazyDeoptInfo_ptr,
    allocator_LiftoffVarState, allocator_Line, allocator_LineTick, allocator_Local, allocator_LocalUnchecked_Array,
    allocator_LocalUnchecked_Context, allocator_LocalUnchecked_Message, allocator_LocalUnchecked_Module,
    allocator_LocalUnchecked_Name, allocator_LocalUnchecked_Value, allocator_Local_Value, allocator_Locale,
    allocator_LogEventListener_ptr, allocator_LoopHeader, allocator_LoopUsedNodes, allocator_MachineRepresentation,
    allocator_MachineType, allocator_MarkingItem, allocator_MeasureUnit, allocator_MemoryRange,
    allocator_MemoryTraceEntry, allocator_MigrationObserver_ptr, allocator_ModuleTypeIndex, allocator_MoveListener_ptr,
    allocator_MoveOperands_ptr, allocator_MutablePage_ptr, allocator_NameMap, allocator_NewCompiledDataForCachedSfi,
    allocator_NodeBase_ptr, allocator_Node_ptr_ptr, allocator_NonblockingPriorityUnit, allocator_NormalPageSpace_ptr,
    allocator_NumberFormatSpan, allocator_ObjectData, allocator_ObjectPosition, allocator_ObjectStatsEntry,
    allocator_PageMemoryRegion_ptr, allocator_PageStatistics, allocator_ParallelItem_ptr, allocator_Part,
    allocator_PatternData, allocator_PatternItem, allocator_PatternMap, allocator_PendingPhantomCallback,
    allocator_PerClientSafepointData, allocator_PinnedObjectEntry, allocator_PooledPage, allocator_PooledVirtualMemory,
    allocator_Position, allocator_PreFinalizer, allocator_PrivateMember, allocator_PrivatePropertyMirror,
    allocator_ProfileDescriptor, allocator_ProfileNode_ptr, allocator_PropertyDescriptor, allocator_PropertyMirror,
    allocator_ReadOnlyPage_ptr, allocator_RecGroup, allocator_RefTypeKind, allocator_Sample, allocator_SampleInfo_ptr,
    allocator_Sampler_ptr, allocator_Scope_ptr, allocator_SerializableContext,
    allocator_SerializeEmbedderFieldsCallback, allocator_SharedFunctionInfoAndCount, allocator_SmallVector_OpIndex_2,
    allocator_SnapshotData_ptr, allocator_SourcePositionInfo, allocator_SourcePositionTuple, allocator_SourceScopeInfo,
    allocator_SourceScopeUse, allocator_SpaceStatistics, allocator_SpillSlotInfo, allocator_StackEntry,
    allocator_StackTraceDebugDetails, allocator_StartupData, allocator_StatsScope_ptr, allocator_Stream,
    allocator_String16, allocator_SweepingState, allocator_SweptPageState, allocator_TaggedImpl_1_usize,
    allocator_Tagged_Context, allocator_Tagged_HeapObject, allocator_Tagged_Object,
    allocator_Tagged_SharedFunctionInfo, allocator_Tagged_WeakArrayList, allocator_TimeInterval,
    allocator_TracedNodeBlock_ptr, allocator_TrustedPointerRegistryEntry, allocator_TrustedPointerTableEntry_ptr,
    allocator_TurbofanCompilationJob_ptr_ptr, allocator_TypeDefinition, allocator_TypedSlot, allocator_UnicodeString,
    allocator_UniqueArray_i8, allocator_UnpublishedWasmCode, allocator_V8StackFrame, allocator_V8StackTraceId,
    allocator_ValueToMaterialize, allocator_ValueType, allocator_Vector_const_i8, allocator_VirtualMemory,
    allocator_VirtualObject_ptr, allocator_WasmCode_ptr, allocator_WasmCompilationResult,
    allocator_WasmCompilationUnit, allocator_WasmDataSegment, allocator_WasmElemSegment, allocator_WasmExport,
    allocator_WasmFunction, allocator_WasmFunctionBuilder_ptr, allocator_WasmGlobal, allocator_WasmImport,
    allocator_WasmInitExpr, allocator_WasmMemory, allocator_WasmStringRefLiteral, allocator_WasmTable,
    allocator_WasmTag, allocator_WeakScriptHandle, allocator_WellKnownImport, allocator_WireBytesRef,
    allocator_WorkerThread_ptr, allocator_Zone_ptr, allocator___state_i8, allocator___state_i8_ptr, allocator_a281,
    allocator_aa64, allocator_ab11, allocator_b6a8, allocator_c117, allocator_c62f,
    allocator_const_CompilationDependency_ptr, allocator_const_CpuProfileNode_ptr,
    allocator_const_HeapObjectHeader_ptr, allocator_const_NodeBase_ptr, allocator_const_ProfileNode_ptr,
    allocator_const_VirtualObject_ptr, allocator_const_i8_ptr, allocator_csub_match, allocator_d52f, allocator_de5c,
    allocator_e3ab, allocator_e81d, allocator_f089, allocator_f32, allocator_f3a6, allocator_f53f, allocator_f636,
    allocator_f64, allocator_f648, allocator_fdf7, allocator_fn, allocator_i16, allocator_i32, allocator_i32_ptr,
    allocator_i8_ptr, allocator_isize, allocator_iterator, allocator_line_info_t,
    allocator_pair_Global_Context_const_i8_ptr, allocator_pair_Handle_Object_Handle_Object,
    allocator_pair_JSDispatchHandle_u16, allocator_pair_Tagged_String__i32_ptr, allocator_pair_VariableProxy_ptr_i32,
    allocator_pair_Variable_ptr_Variable_ptr, allocator_pair_const_i8_ptr_i32, allocator_pair_fn_void_ptr_ptr,
    allocator_pair_i32_Label_ptr, allocator_pair_i32_String16, allocator_pair_i32_V8StackTraceId_ptr,
    allocator_pair_i32_ValueNode_ptr, allocator_pair_i32_i32, allocator_pair_i32_usize, allocator_pair_i8_i8,
    allocator_pair_span_const_u8_span_const_u8, allocator_pair_string_f64, allocator_pair_u32_CallTargetVector,
    allocator_pair_u32_WellKnownImport, allocator_pair_u32_u32, allocator_pair_u32_u8,
    allocator_pair_usize_NormalPage_ptr, allocator_pair_usize_const_i8_ptr, allocator_pair_usize_u32,
    allocator_pair_usize_usize, allocator_pair_usize_usize_ptr, allocator_shared_ptr_AsyncStackTrace,
    allocator_shared_ptr_Global_Value, allocator_shared_ptr_NativeModule, allocator_shared_ptr_SectionBuffer,
    allocator_shared_ptr_StackFrame, allocator_shared_ptr_V8DebuggerScript, allocator_span_const_i8,
    allocator_ssub_match, allocator_string_view, allocator_thread, allocator_tuple_Flag_ptr_Flag_ptr,
    allocator_tuple_u32_u32_u32, allocator_u32, allocator_u8, allocator_unique_ptr_AsyncCompileJob,
    allocator_unique_ptr_BaseSpace, allocator_unique_ptr_BlockVector, allocator_unique_ptr_BreakLocation,
    allocator_unique_ptr_CallArgument, allocator_unique_ptr_CoverageRange, allocator_unique_ptr_CpuProfile,
    allocator_unique_ptr_DebugSymbols, allocator_unique_ptr_DelayedEventBase_ptr, allocator_unique_ptr_EntryPreview,
    allocator_unique_ptr_Evacuator, allocator_unique_ptr_FunctionCoverage, allocator_unique_ptr_HeapSnapshot,
    allocator_unique_ptr_IdleTask_ptr, allocator_unique_ptr_Inspectable, allocator_unique_ptr_Location,
    allocator_unique_ptr_LocationRange, allocator_unique_ptr_Node, allocator_unique_ptr_ParallelItem,
    allocator_unique_ptr_PositionTickInfo, allocator_unique_ptr_ProfileNode, allocator_unique_ptr_PropertyDescriptor,
    allocator_unique_ptr_PropertyPreview, allocator_unique_ptr_QueueImpl, allocator_unique_ptr_RemoteObject,
    allocator_unique_ptr_ResolvedBreakpoint, allocator_unique_ptr_Scavenger, allocator_unique_ptr_Scope,
    allocator_unique_ptr_ScriptCoverage, allocator_unique_ptr_ScriptPosition, allocator_unique_ptr_StackMemory,
    allocator_unique_ptr_Task, allocator_unique_ptr_TaskState, allocator_unique_ptr_Task_ptr,
    allocator_unique_ptr_TraceBufferChunk, allocator_unique_ptr_UpdatingItem,
    allocator_unique_ptr_V8ConsoleMessage_ptr, allocator_unique_ptr_V8DebuggerScript, allocator_unique_ptr_Value,
    allocator_unique_ptr_WasmCode, allocator_unique_ptr_WorkerThread, allocator_unique_ptr_i8_array,
    allocator_usize_ptr, allocator_vector_DeserializationUnit_ptr, allocator_vector_Node_ptr, allocator_vector_Part,
    allocator_vector_ValueType, allocator_vector_u16, allocator_vector_u8, allocator_void_ptr,
    allocator_weak_ptr_NativeModule,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback, unique_ptr_CompilationEventCallback,
    unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_DebugSymbols, unique_ptr_DelayedEventBase,
    unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot,
    unique_ptr_IdleTask, unique_ptr_Inspectable, unique_ptr_InternalPropertyDescriptor, unique_ptr_Location,
    unique_ptr_LocationRange, unique_ptr_Node, unique_ptr_ParallelItem, unique_ptr_PositionTickInfo,
    unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode, unique_ptr_PropertyPreview, unique_ptr_QueueImpl,
    unique_ptr_ResolvedBreakpoint, unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample,
    unique_ptr_Scavenger, unique_ptr_Scope, unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition,
    unique_ptr_StackMemory, unique_ptr_TaskState, unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob,
    unique_ptr_UpdatingItem, unique_ptr_V8ConsoleMessage, unique_ptr_V8DebuggerScript, unique_ptr_Value,
    unique_ptr_WasmCode, unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_41d9, pair_9527,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa, pair_Nestability_unique_ptr_Task,
    pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr, pair_String16_5977,
    pair_Tagged_String__i32, pair_VariableProxy_ptr_i32, pair_Variable_ptr_Variable_ptr, pair_a11d,
    pair_const_PendingAssessment_ptr_i32, pair_const_i8_ptr_i32, pair_const_void_ptr_const_void_ptr,
    pair_i32_Label_ptr, pair_i32_String16, pair_i32_V8StackTraceId, pair_i32_ValueNode_ptr, pair_i32_usize, pair_i8_i8,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_string_f64,
    pair_u32_CallTargetVector, pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8, pair_usize_NormalPage_ptr,
    pair_usize_const_i8_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, __Cr_vector_u16_afb8d, vector_DeserializationUnit, vector_Part, vector_ValueType,
    vector_u8,
};
use crate::src::copies::lib::map::{__map_const_iterator_2e1c, __map_const_iterator_c9b9};
use crate::src::copies::lib::span::span_const_i8;
use crate::src::copies::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b,
    tuple_u32_u32_u32,
};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::WasmScript_DebugSymbols;
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
use crate::src::handles::handles::{
    DirectHandleUnchecked_AccessorInfo, DirectHandleUnchecked_AccessorPair, DirectHandleUnchecked_BigInt,
    DirectHandleUnchecked_ExposedTrustedObject, DirectHandleUnchecked_FeedbackCell,
    DirectHandleUnchecked_FeedbackVector, DirectHandleUnchecked_FunctionTemplateInfo, DirectHandleUnchecked_HeapObject,
    DirectHandleUnchecked_InstructionStream, DirectHandleUnchecked_InterceptorInfo,
    DirectHandleUnchecked_InternalizedString, DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_JSPromise,
    DirectHandleUnchecked_JSReceiver, DirectHandleUnchecked_Map, DirectHandleUnchecked_Object,
    DirectHandleUnchecked_Script, DirectHandleUnchecked_SourceTextModule, DirectHandleUnchecked_String_,
    DirectHandleUnchecked_WasmModuleObject, DirectHandleUnchecked_WasmTagObject, Handle_3ca6, Handle_BytecodeArray,
    Handle_Code, Handle_HeapObject, Handle_InState_SourceTextModule_5_6, Handle_JSFunction, Handle_JSObject,
    Handle_JSTypedArray, Handle_NativeContext, Handle_Object, Handle_PrototypeInfo, Handle_ScopeInfo, Handle_Script,
    Handle_SharedFunctionInfo, Handle_TrustedObject,
};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{
    Sweeper_SweepingOnMutatorThreadObserver, SweepingState, SweepingState_SweptPageState,
};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocator_usize};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mark_compact::{MigrationObserver, ParallelItem};
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist_MarkingItem;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry, ReadOnlyPage,
};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::heap::slot_set::TypedSlots_TypedSlot;
use crate::src::heap::sweeper::{Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
use crate::src::ic::ic_stats::ICInfo;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyChunk, V8DebuggerAgentImpl_CachedScript};
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range_Iterator__StackEntry;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::shared_function_info::IsCompiledScope;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::swiss_name_dictionary::{
    SwissNameDictionary_Rehash_Isolate_Entry, SwissNameDictionary_Rehash_LocalIsolate_Entry,
};
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_HeapObject, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_WeakArrayList,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::parsing::parser_base::{
    ParserBase_Parser_DeclarationParsingResult_Declaration, ParserBase_PreParser_DeclarationParsingResult_Declaration,
};
use crate::src::parsing::scanner_character_streams::{
    ChunkedStream_u16_Chunk, ChunkedStream_u8_Chunk, Utf8ExternalStreamingStream_Chunk,
};
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTracker_FunctionInfo};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl_Edge, EntrySourceLocation, HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo,
    HeapObjectsMap_TimeInterval, SourceScopeInfo, SourceScopeUse,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CpuProfile_SampleInfo, Position, ProfileNode,
    SourcePositionTable_SourcePositionTuple,
};
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
use crate::src::runtime::runtime_object::PrivateMember;
use crate::src::sandbox::external_pointer_table::SegmentsIterator_Segment_CompactionResult_Stream;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_Segment, SegmentedTable_6649_Segment, SegmentedTable_JSDispatchEntry_536870912_Segment,
    SegmentedTable_f810_Segment,
};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::deserializer::{
    Deserializer_Isolate_UnresolvedForwardRef, Deserializer_LocalIsolate_UnresolvedForwardRef,
};
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_LayoutDescription};
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_016b, RecyclingZoneAllocator_2561, RecyclingZoneAllocator_27d4, RecyclingZoneAllocator_50d9,
    RecyclingZoneAllocator_5840, RecyclingZoneAllocator_64b1, RecyclingZoneAllocator_7aae, RecyclingZoneAllocator_9cb8,
    RecyclingZoneAllocator_BasicBlock_ptr_ptr, RecyclingZoneAllocator_CompressedEntry_ptr,
    RecyclingZoneAllocator_DFSStackEntry_ptr, RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr,
    RecyclingZoneAllocator_DeoptimizationLiteral_ptr, RecyclingZoneAllocator_ExceptionHandler_ptr,
    RecyclingZoneAllocator_Handle_TrustedObject_ptr, RecyclingZoneAllocator_HandlerTableEntry_ptr,
    RecyclingZoneAllocator_IteratorsStates_ptr, RecyclingZoneAllocator_LoopEffects_ptr_ptr,
    RecyclingZoneAllocator_LoopStackEntry_ptr, RecyclingZoneAllocator_Node_ptr_ptr, RecyclingZoneAllocator_OpIndex_ptr,
    RecyclingZoneAllocator_RegisterInfo_ptr_ptr, RecyclingZoneAllocator_RpoNumber_ptr, RecyclingZoneAllocator_b397,
    RecyclingZoneAllocator_be82, RecyclingZoneAllocator_c265, RecyclingZoneAllocator_e18e, RecyclingZoneAllocator_fb77,
    RecyclingZoneAllocator_i32_ptr, RecyclingZoneAllocator_usize_ptr,
    internal_RecyclingZoneAllocator_NodeState_ptr_55bd5, internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac,
    internal_RecyclingZoneAllocator_NodeState_ptr_91ae7, internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7, internal_RecyclingZoneAllocator_SnapshotData_ptr_24568,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d, internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb, internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_83678, internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_94731, internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830,
};
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Entry_ptr_d46a9 {
    pub ptr: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Entry_ptr_7de3c {
    pub ptr: *mut FastIterateArray_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Entry_ptr_25442 {
    pub ptr: *mut SwissNameDictionary_Rehash_Isolate_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoopHeader_ptr {
    pub ptr: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_State_ptr_ptr_37a0b {
    pub ptr: *mut *mut Formatter_State,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StackTraceDebugDetails_ptr {
    pub ptr: *mut StackTraceDebugDetails,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_i8_ptr_ptr_21914 {
    pub ptr: *mut *mut i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_u16_ptr_2841c {
    pub ptr: *mut u16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_i8_ptr_ptr_cd89a {
    pub ptr: *mut *const i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapObjectHeader_ptr_ptr {
    pub ptr: *mut *const HeapObjectHeader,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CpuProfileNode_ptr_ptr {
    pub ptr: *mut *const CpuProfileNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_d409 {
    pub ptr: *mut *const TemplateHashMapEntry_d008,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_ProfileNode_ptr_ptr_6f7e7 {
    pub ptr: *mut *const ProfileNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CompilationDependency_ptr_ptr {
    pub ptr: *mut *const CompilationDependency,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NodeBase_ptr_ptr_3e2ed {
    pub ptr: *mut *const NodeBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_VirtualObject_ptr_ptr_997b7 {
    pub ptr: *mut *const VirtualObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectStatsEntry_ptr {
    pub ptr: *mut HeapStatistics_ObjectStatsEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PageStatistics_ptr {
    pub ptr: *mut HeapStatistics_PageStatistics,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SpaceStatistics_ptr {
    pub ptr: *mut HeapStatistics_SpaceStatistics,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SweepingState_ptr {
    pub ptr: *mut SweepingState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SweptPageState_ptr {
    pub ptr: *mut SweepingState_SweptPageState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BasePage_ptr_ptr {
    pub ptr: *mut *mut BasePage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_50c3 {
    pub ptr: *mut BasicPersistent_MicrotaskQueue_1c92,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Block_ptr {
    pub ptr: *mut FreeList_Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapBase_ptr_ptr {
    pub ptr: *mut *mut HeapBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MoveListener_ptr_ptr {
    pub ptr: *mut *mut MoveListener,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NormalPage_ptr_ptr_22b59 {
    pub ptr: *mut *mut NormalPage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NormalPageSpace_ptr_ptr {
    pub ptr: *mut *mut NormalPageSpace,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PageMemoryRegion_ptr_ptr {
    pub ptr: *mut *mut PageMemoryRegion,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PreFinalizer_ptr {
    pub ptr: *mut PreFinalizer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AllocationObserver_ptr_ptr {
    pub ptr: *mut *mut StatsCollector_AllocationObserver,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c88f {
    pub ptr: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f64_ptr {
    pub ptr: *mut f64,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f32_ptr {
    pub ptr: *mut f32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Local_ptr {
    pub ptr: *mut Worklist_Tagged_HeapObject_64_Local,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Locale_ptr {
    pub ptr: *mut Locale,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MeasureUnit_ptr {
    pub ptr: *mut MeasureUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_UnicodeString_ptr {
    pub ptr: *mut UnicodeString,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i32_ptr_ptr {
    pub ptr: *mut *mut i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i32_ptr {
    pub ptr: *mut i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_isize_ptr {
    pub ptr: *mut isize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i16_ptr {
    pub ptr: *mut i16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_cc27 {
    pub ptr: *mut __map_const_iterator_c9b9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_cd47 {
    pub ptr: *mut __map_const_iterator_2e1c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result___state_i8_ptr_ptr {
    pub ptr: *mut *mut __state_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result___state_i8_ptr {
    pub ptr: *mut __state_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_csub_match_ptr {
    pub ptr: *mut csub_match,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i8_i8_ptr {
    pub ptr: *mut pair_i8_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_const_i8_ptr_i32_ptr {
    pub ptr: *mut pair_const_i8_ptr_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_745d {
    pub ptr: *mut *mut pair_const_PendingAssessment_ptr_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0388 {
    pub ptr: *mut pair_const_void_ptr_const_void_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_i32_ptr {
    pub ptr: *mut pair_i32_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_usize_ptr {
    pub ptr: *mut pair_i32_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_Label_ptr_ptr {
    pub ptr: *mut pair_i32_Label_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_ValueNode_ptr_ptr {
    pub ptr: *mut pair_i32_ValueNode_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_String16_ptr {
    pub ptr: *mut pair_i32_String16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_i32_V8StackTraceId_ptr_ptr {
    pub ptr: *mut *mut pair_i32_V8StackTraceId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a291 {
    pub ptr: *mut pair_9527,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1155 {
    pub ptr: *mut pair_shared_ptr_NativeModule_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c386 {
    pub ptr: *mut pair_span_const_u8_span_const_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_06d3 {
    pub ptr: *mut pair_span_const_u8_f2cd,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_44783 {
    pub ptr: *mut __Cr_pair_span_const_u8_member_5423f,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_1589c {
    pub ptr: *mut __Cr_pair_span_const_u8_member_1a949,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_48b83 {
    pub ptr: *mut __Cr_pair_span_const_u8_member_f376f,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_07f93 {
    pub ptr: *mut __Cr_pair_span_const_u8_member_220ec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_fc944 {
    pub ptr: *mut __Cr_pair_span_const_u8_member_1bc98,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_span_const_u8_member_ptr_4d986 {
    pub ptr: *mut __Cr_pair_span_const_u8_member_022b3,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_f64_ptr {
    pub ptr: *mut pair_string_f64,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_u8_ptr {
    pub ptr: *mut pair_u32_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_u32_ptr {
    pub ptr: *mut pair_u32_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_CallTargetVector_ptr {
    pub ptr: *mut pair_u32_CallTargetVector,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_94b2 {
    pub ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3966 {
    pub ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_WellKnownImport_ptr {
    pub ptr: *mut pair_u32_WellKnownImport,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_fn_void_ptr_ptr_c0a71 {
    pub ptr: *mut __Cr_pair_fn_void_ptr_0232b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_const_i8_ptr_ptr {
    pub ptr: *mut pair_usize_const_i8_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_u32_ptr {
    pub ptr: *mut pair_usize_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_usize_ptr_ptr {
    pub ptr: *mut *mut pair_usize_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_usize_ptr {
    pub ptr: *mut pair_usize_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_NormalPage_ptr_ptr {
    pub ptr: *mut pair_usize_NormalPage_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c3f3 {
    pub ptr: *mut pair_Global_Context_const_i8_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_JSDispatchHandle_u16_ptr {
    pub ptr: *mut pair_JSDispatchHandle_u16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8003 {
    pub ptr: *mut pair_Node_ptr_PendingPhantomCallback,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5406 {
    pub ptr: *mut pair_41d9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c7e1 {
    pub ptr: *mut pair_Handle_Object_Handle_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_48e8 {
    pub ptr: *mut pair_a11d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f317 {
    pub ptr: *mut pair_Handle_String__Handle_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5e0b {
    pub ptr: *mut pair_Literal_ptr_f5fa,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6c7c {
    pub ptr: *mut pair_Literal_ptr_7e99,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0bfd {
    pub ptr: *mut pair_ParallelWorkItem_MutablePage_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_Tagged_String__i32_ptr_ptr {
    pub ptr: *mut *mut pair_Tagged_String__i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0ec4 {
    pub ptr: *mut pair_Variable_ptr_Variable_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_VariableProxy_ptr_i32_ptr {
    pub ptr: *mut pair_VariableProxy_ptr_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b7e1 {
    pub ptr: *mut *mut pair_Nestability_unique_ptr_Task,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_910c {
    pub ptr: *mut pair_String16_5977,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_fn_void_ptr_ptr_f32e7 {
    pub ptr: *mut __Cr_pair_fn_void_ptr_b2c61,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_fn_void_ptr_ptr_ptr {
    pub ptr: *mut *mut __Cr_pair_fn_void_ptr_77475,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_pair_fn_void_ptr_ptr_7c5af {
    pub ptr: *mut __Cr_pair_fn_void_ptr_77475,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_BackingStore_ptr_8f07a {
    pub ptr: *mut __Cr_shared_ptr_BackingStore_e6e27,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_Global_Value_ptr {
    pub ptr: *mut shared_ptr_Global_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_BackingStore_ptr_d312d {
    pub ptr: *mut __Cr_shared_ptr_BackingStore_908c5,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_NativeModule_ptr {
    pub ptr: *mut shared_ptr_NativeModule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_SectionBuffer_ptr {
    pub ptr: *mut shared_ptr_SectionBuffer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_AsyncStackTrace_ptr {
    pub ptr: *mut shared_ptr_AsyncStackTrace,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_StackFrame_ptr {
    pub ptr: *mut shared_ptr_StackFrame,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_V8DebuggerScript_ptr {
    pub ptr: *mut shared_ptr_V8DebuggerScript,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_span_const_i8_ptr {
    pub ptr: *mut span_const_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ssub_match_ptr {
    pub ptr: *mut ssub_match,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_string_view_ptr {
    pub ptr: *mut string_view,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_thread_ptr {
    pub ptr: *mut thread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9727 {
    pub ptr: *mut tuple_const_i8_ptr_601b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_7fb5 {
    pub ptr: *mut tuple_const_i8_ptr_0dbc,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_u32_u32_u32_ptr {
    pub ptr: *mut tuple_u32_u32_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_Flag_ptr_Flag_ptr_ptr {
    pub ptr: *mut tuple_Flag_ptr_Flag_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3b0a {
    pub ptr: *mut tuple_Tagged_HeapObject_SlotType_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_i8_array_ptr {
    pub ptr: *mut unique_ptr_i8_array,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_BaseSpace_ptr {
    pub ptr: *mut unique_ptr_BaseSpace,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_bb5a {
    pub ptr: *mut unique_ptr_array_PersistentNode_256,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Node_ptr {
    pub ptr: *mut unique_ptr_Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_IdleTask_ptr_ptr {
    pub ptr: *mut *mut unique_ptr_IdleTask,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Task_ptr_ptr {
    pub ptr: *mut *mut __Cr_unique_ptr_Task_abff1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Task_ptr {
    pub ptr: *mut __Cr_unique_ptr_Task_abff1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ParallelItem_ptr {
    pub ptr: *mut unique_ptr_ParallelItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_TaskState_ptr {
    pub ptr: *mut unique_ptr_TaskState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_CpuProfile_ptr {
    pub ptr: *mut unique_ptr_CpuProfile,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Evacuator_ptr {
    pub ptr: *mut unique_ptr_Evacuator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_HeapSnapshot_ptr {
    pub ptr: *mut unique_ptr_HeapSnapshot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Scavenger_ptr {
    pub ptr: *mut unique_ptr_Scavenger,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_BlockVector_ptr {
    pub ptr: *mut unique_ptr_BlockVector,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_132f {
    pub ptr: *mut *mut unique_ptr_TurbofanCompilationJob,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a390 {
    pub ptr: *mut unique_ptr_TurbofanCompilationJob,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_UpdatingItem_ptr {
    pub ptr: *mut unique_ptr_UpdatingItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8732 {
    pub ptr: *mut *mut unique_ptr_DelayedEventBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_QueueImpl_ptr {
    pub ptr: *mut unique_ptr_QueueImpl,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_AsyncCompileJob_ptr {
    pub ptr: *mut unique_ptr_AsyncCompileJob,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fea2 {
    pub ptr: *mut unique_ptr_CompilationEventCallback,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_StackMemory_ptr {
    pub ptr: *mut unique_ptr_StackMemory,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_WasmCode_ptr {
    pub ptr: *mut unique_ptr_WasmCode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_WorkerThread_ptr {
    pub ptr: *mut unique_ptr_WorkerThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_TraceBufferChunk_ptr {
    pub ptr: *mut unique_ptr_TraceBufferChunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f92e {
    pub ptr: *mut *mut unique_ptr_V8ConsoleMessage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_V8DebuggerScript_ptr {
    pub ptr: *mut unique_ptr_V8DebuggerScript,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Inspectable_ptr {
    pub ptr: *mut unique_ptr_Inspectable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_SearchMatch_ptr_d0516 {
    pub ptr: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_BreakLocation_ptr {
    pub ptr: *mut unique_ptr_BreakLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_CallFrame_ptr_2ef9d {
    pub ptr: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_DebugSymbols_ptr {
    pub ptr: *mut unique_ptr_DebugSymbols,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Location_ptr {
    pub ptr: *mut unique_ptr_Location,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_LocationRange_ptr {
    pub ptr: *mut unique_ptr_LocationRange,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c474 {
    pub ptr: *mut unique_ptr_ResolvedBreakpoint,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Scope_ptr {
    pub ptr: *mut unique_ptr_Scope,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ScriptPosition_ptr {
    pub ptr: *mut unique_ptr_ScriptPosition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_SearchMatch_ptr_dc28b {
    pub ptr: *mut __Cr_unique_ptr_SearchMatch_f5056,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4065 {
    pub ptr: *mut unique_ptr_CollectGarbageCallback,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_afb7 {
    pub ptr: *mut unique_ptr_SamplingHeapProfileNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1d92 {
    pub ptr: *mut unique_ptr_SamplingHeapProfileSample,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_CoverageRange_ptr {
    pub ptr: *mut unique_ptr_CoverageRange,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_FunctionCoverage_ptr {
    pub ptr: *mut unique_ptr_FunctionCoverage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_PositionTickInfo_ptr {
    pub ptr: *mut unique_ptr_PositionTickInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ProfileNode_ptr {
    pub ptr: *mut unique_ptr_ProfileNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ScriptCoverage_ptr {
    pub ptr: *mut unique_ptr_ScriptCoverage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_CallArgument_ptr {
    pub ptr: *mut unique_ptr_CallArgument,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_CallFrame_ptr_e3390 {
    pub ptr: *mut __Cr_unique_ptr_CallFrame_2b440,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_EntryPreview_ptr {
    pub ptr: *mut unique_ptr_EntryPreview,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_37cc {
    pub ptr: *mut unique_ptr_InternalPropertyDescriptor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1558 {
    pub ptr: *mut unique_ptr_PrivatePropertyDescriptor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5c96 {
    pub ptr: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_PropertyPreview_ptr {
    pub ptr: *mut unique_ptr_PropertyPreview,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_RemoteObject_ptr {
    pub ptr: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_Domain_ptr_2ffd8 {
    pub ptr: *mut __Cr_unique_ptr_Domain_c2cac,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_unique_ptr_Domain_ptr_21446 {
    pub ptr: *mut __Cr_unique_ptr_Domain_886c1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Value_ptr {
    pub ptr: *mut unique_ptr_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fd90 {
    pub ptr: *mut unordered_map_9342,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b396 {
    pub ptr: *mut variant_HistogramUpdate_4b84,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_u8_ptr {
    pub ptr: *mut vector_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_u16_ptr {
    pub ptr: *mut __Cr_vector_u16_afb8d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Part_ptr {
    pub ptr: *mut vector_Part,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Node_ptr_ptr {
    pub ptr: *mut __Cr_vector_Node_ptr_6063a,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f6ec {
    pub ptr: *mut *mut vector_DeserializationUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_ValueType_ptr {
    pub ptr: *mut vector_ValueType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_weak_ptr_NativeModule_ptr {
    pub ptr: *mut weak_ptr_NativeModule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_u8_ptr {
    pub ptr: *mut u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_u32_ptr {
    pub ptr: *mut u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_usize_ptr_ptr {
    pub ptr: *mut *mut usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_u16_ptr_ba530 {
    pub ptr: *mut u16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Allocation_ptr {
    pub ptr: *mut AllocationProfile_Allocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Node_ptr_ptr_b1926 {
    pub ptr: *mut *mut AllocationProfile_Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Sample_ptr {
    pub ptr: *mut AllocationProfile_Sample,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CompiledWasmModule_ptr {
    pub ptr: *mut CompiledWasmModule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CpuProfileDeoptFrame_ptr {
    pub ptr: *mut CpuProfileDeoptFrame,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CpuProfileDeoptInfo_ptr {
    pub ptr: *mut CpuProfileDeoptInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LineTick_ptr {
    pub ptr: *mut CpuProfileNode_LineTick,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_ArrayBuffer_ptr {
    pub ptr: *mut Global_ArrayBuffer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_Object_ptr {
    pub ptr: *mut Global_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_String__ptr {
    pub ptr: *mut Global_String_,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_Script_ptr {
    pub ptr: *mut v8_Global_Script_12db9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapStatsUpdate_ptr {
    pub ptr: *mut HeapStatsUpdate,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_line_info_t_ptr {
    pub ptr: *mut JitCodeEvent_line_info_t,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Local_Value_ptr {
    pub ptr: *mut Local_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MemoryRange_ptr {
    pub ptr: *mut MemoryRange,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_0974d {
    pub ptr: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StartupData_ptr {
    pub ptr: *mut StartupData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AddressRegion_ptr {
    pub ptr: *mut AddressRegion,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4056 {
    pub ptr: *mut DiscriminatedUnion_f0d8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SmallVector_OpIndex_2_ptr {
    pub ptr: *mut SmallVector_OpIndex_2,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JSDispatchHandle_ptr {
    pub ptr: *mut JSDispatchHandle,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_UniqueArray_i8_ptr {
    pub ptr: *mut UniqueArray_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Vector_const_i8_ptr {
    pub ptr: *mut Vector_const_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_BreakLocation_ptr_11591 {
    pub ptr: *mut BreakLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DebugSymbols_ptr {
    pub ptr: *mut WasmScript_DebugSymbols,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ParallelItem_ptr_ptr {
    pub ptr: *mut *mut ParallelItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Part_ptr {
    pub ptr: *mut Part,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PatternData_ptr {
    pub ptr: *mut PatternData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PatternItem_ptr {
    pub ptr: *mut PatternItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PatternMap_ptr {
    pub ptr: *mut PatternMap,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SharedFunctionInfoAndCount_ptr {
    pub ptr: *mut SharedFunctionInfoAndCount,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AllocationObserverCounter_ptr {
    pub ptr: *mut AllocationCounter_AllocationObserverCounter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AllocationTraceNode_ptr_ptr {
    pub ptr: *mut *mut AllocationTraceNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FunctionInfo_ptr_ptr {
    pub ptr: *mut *mut AllocationTracker_FunctionInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NewCompiledDataForCachedSfi_ptr {
    pub ptr: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_BreakLocation_ptr_06b44 {
    pub ptr: *mut crate::src::debug::debug::BreakLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Builtin_ptr {
    pub ptr: *mut Builtin,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinDensitySlot_ptr {
    pub ptr: *mut BuiltinsSorter_BuiltinDensitySlot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_d0ffc {
    pub ptr: *mut ChunkedStream_u8_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_b7b84 {
    pub ptr: *mut ChunkedStream_u16_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Cluster_ptr_ptr {
    pub ptr: *mut *mut Cluster,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CodeCommentEntry_ptr {
    pub ptr: *mut CodeCommentEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CodeEntry_ptr_ptr {
    pub ptr: *mut *mut CodeEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CodeEntryAndPosition_ptr {
    pub ptr: *mut CodeEntryAndPosition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ContextWorklistPair_ptr {
    pub ptr: *mut ContextWorklistPair,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CoverageBlock_ptr {
    pub ptr: *mut CoverageBlock,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CoverageFunction_ptr {
    pub ptr: *mut CoverageFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CoverageScript_ptr {
    pub ptr: *mut CoverageScript,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SampleInfo_ptr_ptr {
    pub ptr: *mut *mut CpuProfile_SampleInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ContextChainElement_ptr {
    pub ptr: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeferredFinalizationJobData_ptr {
    pub ptr: *mut DeferredFinalizationJobData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeoptimizationLiteral_ptr_ptr {
    pub ptr: *mut *mut DeoptimizationLiteral,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeoptimizationLiteral_ptr {
    pub ptr: *mut DeoptimizationLiteral,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ValueToMaterialize_ptr {
    pub ptr: *mut Deoptimizer_ValueToMaterialize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_UnresolvedForwardRef_ptr_44fad {
    pub ptr: *mut Deserializer_Isolate_UnresolvedForwardRef,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_UnresolvedForwardRef_ptr_93e86 {
    pub ptr: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6669 {
    pub ptr: *mut DirectHandleUnchecked_AccessorInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_e3ec {
    pub ptr: *mut DirectHandleUnchecked_AccessorPair,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DirectHandleUnchecked_BigInt_ptr {
    pub ptr: *mut DirectHandleUnchecked_BigInt,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9e66 {
    pub ptr: *mut DirectHandleUnchecked_ExposedTrustedObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_05d7 {
    pub ptr: *mut DirectHandleUnchecked_FeedbackCell,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_78f1 {
    pub ptr: *mut DirectHandleUnchecked_FeedbackVector,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_943b {
    pub ptr: *mut DirectHandleUnchecked_FunctionTemplateInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1723 {
    pub ptr: *mut DirectHandleUnchecked_HeapObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ea42 {
    pub ptr: *mut DirectHandleUnchecked_InstructionStream,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6df5 {
    pub ptr: *mut DirectHandleUnchecked_InterceptorInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a99e {
    pub ptr: *mut DirectHandleUnchecked_InternalizedString,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f8c2 {
    pub ptr: *mut DirectHandleUnchecked_JSMessageObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6a81 {
    pub ptr: *mut DirectHandleUnchecked_JSPromise,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ce8b {
    pub ptr: *mut DirectHandleUnchecked_JSReceiver,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DirectHandleUnchecked_Map_ptr {
    pub ptr: *mut DirectHandleUnchecked_Map,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DirectHandleUnchecked_Object_ptr {
    pub ptr: *mut DirectHandleUnchecked_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DirectHandleUnchecked_Script_ptr {
    pub ptr: *mut DirectHandleUnchecked_Script,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_64cc {
    pub ptr: *mut DirectHandleUnchecked_SourceTextModule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2ba8 {
    pub ptr: *mut DirectHandleUnchecked_String_,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a037 {
    pub ptr: *mut DirectHandleUnchecked_WasmModuleObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_192c {
    pub ptr: *mut DirectHandleUnchecked_WasmTagObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ElementsKind_ptr {
    pub ptr: *mut ElementsKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinLookupEntry_ptr {
    pub ptr: *mut EmbeddedData_BuiltinLookupEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LayoutDescription_ptr {
    pub ptr: *mut EmbeddedData_LayoutDescription,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Edge_ptr_2bca3 {
    pub ptr: *mut EmbedderGraphImpl_Edge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EntrySourceLocation_ptr {
    pub ptr: *mut EntrySourceLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExternalPointerSlot_ptr {
    pub ptr: *mut ExternalPointerSlot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ed95 {
    pub ptr: *mut FinalizeUnoptimizedCompilationData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Flag_ptr_ptr {
    pub ptr: *mut *mut Flag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Flag_ptr {
    pub ptr: *mut Flag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FunctionLiteral_ptr_ptr {
    pub ptr: *mut *mut FunctionLiteral,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_CallbackData_ptr_4f477 {
    pub ptr: *mut GCCallbacks_CallbackData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_CallbackData_ptr_f2434 {
    pub ptr: *mut GCCallbacksInSafepoint_CallbackData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Node_ptr_ptr_4de47 {
    pub ptr: *mut *mut GlobalHandles_Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PendingPhantomCallback_ptr {
    pub ptr: *mut GlobalHandles_PendingPhantomCallback,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_BytecodeArray_ptr {
    pub ptr: *mut Handle_BytecodeArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_Code_ptr {
    pub ptr: *mut Handle_Code,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_HeapObject_ptr {
    pub ptr: *mut Handle_HeapObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_JSFunction_ptr {
    pub ptr: *mut Handle_JSFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_JSObject_ptr {
    pub ptr: *mut Handle_JSObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_JSTypedArray_ptr {
    pub ptr: *mut Handle_JSTypedArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8fa5 {
    pub ptr: *mut *mut Handle_InState_SourceTextModule_5_6,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_NativeContext_ptr {
    pub ptr: *mut Handle_NativeContext,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_Object_ptr {
    pub ptr: *mut Handle_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_PrototypeInfo_ptr {
    pub ptr: *mut Handle_PrototypeInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_ScopeInfo_ptr {
    pub ptr: *mut Handle_ScopeInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_Script_ptr {
    pub ptr: *mut Handle_Script,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_SharedFunctionInfo_ptr {
    pub ptr: *mut Handle_SharedFunctionInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_TrustedObject_ptr_ptr {
    pub ptr: *mut *mut Handle_TrustedObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_d4f4 {
    pub ptr: *mut Handle_3ca6,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapEntry_ptr_ptr {
    pub ptr: *mut *mut HeapEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapGraphEdge_ptr_ptr {
    pub ptr: *mut *mut HeapGraphEdge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_34d9 {
    pub ptr: *mut *mut HeapObjectAllocationTracker,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EntryInfo_ptr {
    pub ptr: *mut HeapObjectsMap_EntryInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TimeInterval_ptr {
    pub ptr: *mut HeapObjectsMap_TimeInterval,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ICInfo_ptr {
    pub ptr: *mut ICInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_IsCompiledScope_ptr {
    pub ptr: *mut IsCompiledScope,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Isolate_ptr_ptr {
    pub ptr: *mut *mut Isolate,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_JsonContinuation_ptr_197ca {
    pub ptr: *mut JsonParser_u8_JsonContinuation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_JsonContinuation_ptr_c27aa {
    pub ptr: *mut JsonParser_u16_JsonContinuation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JumpInfo_ptr {
    pub ptr: *mut JumpOptimizationInfo_JumpInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JumpTableInfoEntry_ptr {
    pub ptr: *mut JumpTableInfoEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LargePage_ptr_ptr {
    pub ptr: *mut *mut LargePage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Job_ptr_ptr {
    pub ptr: *mut *mut LazyCompileDispatcher_Job,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Array_ptr {
    pub ptr: *mut LocalUnchecked_Array,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Context_ptr {
    pub ptr: *mut LocalUnchecked_Context,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Message_ptr {
    pub ptr: *mut LocalUnchecked_Message,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Module_ptr {
    pub ptr: *mut LocalUnchecked_Module,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Name_ptr {
    pub ptr: *mut LocalUnchecked_Name,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Value_ptr {
    pub ptr: *mut LocalUnchecked_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LogEventListener_ptr_ptr {
    pub ptr: *mut *mut LogEventListener,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MachineRepresentation_ptr {
    pub ptr: *mut MachineRepresentation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MachineType_ptr {
    pub ptr: *mut MachineType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PooledVirtualMemory_ptr {
    pub ptr: *mut MemoryPool_PooledVirtualMemory,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MigrationObserver_ptr_ptr {
    pub ptr: *mut *mut MigrationObserver,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MutablePage_ptr_ptr {
    pub ptr: *mut *mut MutablePage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NormalPage_ptr_ptr_9739c {
    pub ptr: *mut *mut crate::src::heap::normal_page::NormalPage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NumberFormatSpan_ptr {
    pub ptr: *mut NumberFormatSpan,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectData_ptr {
    pub ptr: *mut ObjectStats_ObjectData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_InlinedFunctionHolder_ptr {
    pub ptr: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Declaration_ptr_364b3 {
    pub ptr: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Declaration_ptr_fbe94 {
    pub ptr: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PerClientSafepointData_ptr {
    pub ptr: *mut PerClientSafepointData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PinnedObjectEntry_ptr {
    pub ptr: *mut PinnedObjectEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PooledPage_ptr {
    pub ptr: *mut PooledPage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Position_ptr {
    pub ptr: *mut Position,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PrivateMember_ptr {
    pub ptr: *mut PrivateMember,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_ProfileNode_ptr_ptr_384ca {
    pub ptr: *mut *mut ProfileNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PropertyDescriptor_ptr {
    pub ptr: *mut PropertyDescriptor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExternalPointerRegistryEntry_ptr {
    pub ptr: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TrustedPointerRegistryEntry_ptr {
    pub ptr: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ReadOnlyPage_ptr_ptr {
    pub ptr: *mut *mut ReadOnlyPage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CompressedEntry_ptr_ptr {
    pub ptr: *mut *mut SafepointTableBuilder_CompressedEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Scope_ptr_ptr {
    pub ptr: *mut *mut Scope,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Segment_ptr_cd58c {
    pub ptr: *mut SegmentedTable_f810_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Segment_ptr_079a3 {
    pub ptr: *mut SegmentedTable_63dc_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Segment_ptr_be47f {
    pub ptr: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Segment_ptr_32c54 {
    pub ptr: *mut SegmentedTable_6649_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Stream_ptr {
    pub ptr: *mut SegmentsIterator_Segment_CompactionResult_Stream,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8a7b {
    pub ptr: *mut SerializeEmbedderFieldsCallback,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BackrefLocation_ptr {
    pub ptr: *mut Serializer_BackrefLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SerializableContext_ptr {
    pub ptr: *mut SnapshotCreatorImpl_SerializableContext,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_3c012 {
    pub ptr: *mut *mut SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourcePositionInfo_ptr {
    pub ptr: *mut SourcePositionInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourcePositionTuple_ptr {
    pub ptr: *mut SourcePositionTable_SourcePositionTuple,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourceScopeInfo_ptr {
    pub ptr: *mut SourceScopeInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourceScopeUse_ptr {
    pub ptr: *mut SourceScopeUse,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ConcurrentMajorSweeper_ptr {
    pub ptr: *mut Sweeper_ConcurrentMajorSweeper,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ConcurrentMinorSweeper_ptr {
    pub ptr: *mut Sweeper_ConcurrentMinorSweeper,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_Context_ptr {
    pub ptr: *mut Tagged_Context,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_HeapObject_ptr {
    pub ptr: *mut Tagged_HeapObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_Object_ptr {
    pub ptr: *mut Tagged_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_SharedFunctionInfo_ptr {
    pub ptr: *mut Tagged_SharedFunctionInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_WeakArrayList_ptr {
    pub ptr: *mut Tagged_WeakArrayList,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TaggedImpl_1_usize_ptr {
    pub ptr: *mut TaggedImpl_1_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TracedNodeBlock_ptr_ptr {
    pub ptr: *mut *mut TracedNodeBlock,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_iterator_ptr {
    pub ptr: *mut TranslatedFrame_iterator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectPosition_ptr {
    pub ptr: *mut TranslatedState_ObjectPosition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TrustedPointerTableEntry_ptr_ptr {
    pub ptr: *mut *mut TrustedPointerTableEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_217d {
    pub ptr: *mut *mut *mut TurbofanCompilationJob,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypedSlot_ptr {
    pub ptr: *mut TypedSlots_TypedSlot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_0608d {
    pub ptr: *mut Utf8ExternalStreamingStream_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Variable_ptr_ptr_921c9 {
    pub ptr: *mut *mut Variable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_VirtualMemory_ptr {
    pub ptr: *mut VirtualMemory,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MarkingItem_ptr {
    pub ptr: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Zone_ptr_ptr {
    pub ptr: *mut *mut Zone,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BaselineCompilerTask_ptr {
    pub ptr: *mut BaselineCompilerTask,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BasicBlock_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut BasicBlock,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_BasicBlock_ptr_ptr_5e36c {
    pub ptr: *mut *mut BasicBlock,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoopStackEntry_ptr_ptr {
    pub ptr: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExceptionHandler_ptr_ptr {
    pub ptr: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_IteratorsStates_ptr_ptr {
    pub ptr: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CaseInfo_ptr {
    pub ptr: *mut CaseInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3c11 {
    pub ptr: *mut *mut CodeAssemblerExceptionHandlerLabel,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DFSStackEntry_ptr_ptr {
    pub ptr: *mut *mut ControlEquivalence_DFSStackEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeoptimizationExit_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut DeoptimizationExit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Edge_ptr_178ed {
    pub ptr: *mut Edge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NodeState_ptr_ptr_13d33 {
    pub ptr: *mut *mut EffectGraphReducer_NodeState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NodeState_ptr_ptr_7a9e9 {
    pub ptr: *mut *mut GraphReducer_NodeState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MoveOperands_ptr_ptr {
    pub ptr: *mut *mut MoveOperands,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Node_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Node_ptr_ptr_02b09 {
    pub ptr: *mut *mut Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NodeState_ptr_ptr_64947 {
    pub ptr: *mut *mut RepresentationSelector_NodeState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RpoNumber_ptr_ptr {
    pub ptr: *mut *mut RpoNumber,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Type_ptr {
    pub ptr: *mut Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StatsScope_ptr_ptr {
    pub ptr: *mut *mut ZoneStats_StatsScope,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GeneratorSplitEdge_ptr {
    pub ptr: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OpIndex_ptr_ptr {
    pub ptr: *mut *mut OpIndex,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_ee24f {
    pub ptr: *mut *mut SnapshotTable_bool_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_cdf0a {
    pub ptr: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_7b5ed {
    pub ptr: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_de4e7 {
    pub ptr: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_def95 {
    pub ptr: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_c701c {
    pub ptr: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_64136 {
    pub ptr: *mut *mut SnapshotTable_8e6a_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_1bac7 {
    pub ptr: *mut *mut SnapshotTable_Type_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_78e24 {
    pub ptr: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_e3e73 {
    pub ptr: *mut *mut FieldValuesTable_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_3d69c {
    pub ptr: *mut *mut SnapshotTable_ValueType_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_837b {
    pub ptr: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ca8e {
    pub ptr: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4257 {
    pub ptr: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_239a {
    pub ptr: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b227 {
    pub ptr: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5fbd {
    pub ptr: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_073b {
    pub ptr: *mut *mut SnapshotTableEntry_9c35,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_56c1 {
    pub ptr: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0ce1 {
    pub ptr: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3ad0 {
    pub ptr: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4ab2 {
    pub ptr: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RegisterInfo_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_BasicBlock_ptr_ptr_38b4b {
    pub ptr: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeferredCodeInfo_ptr_ptr {
    pub ptr: *mut *mut DeferredCodeInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EagerDeoptInfo_ptr_ptr {
    pub ptr: *mut *mut EagerDeoptInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StackEntry_ptr {
    pub ptr: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LazyDeoptInfo_ptr_ptr {
    pub ptr: *mut *mut LazyDeoptInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoopUsedNodes_ptr {
    pub ptr: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoopEffects_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut LoopEffects,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HandlerTableEntry_ptr_ptr {
    pub ptr: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Node_ptr_ptr_218a9 {
    pub ptr: *mut *mut crate::src::maglev::maglev_ir::Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_NodeBase_ptr_ptr_3320f {
    pub ptr: *mut *mut NodeBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SpillSlotInfo_ptr {
    pub ptr: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Variable_ptr_ptr_894bc {
    pub ptr: *mut *mut SubgraphBase_3fd1_Variable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_VirtualObject_ptr_ptr_650cd {
    pub ptr: *mut *mut VirtualObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BytecodeArgument_ptr {
    pub ptr: *mut BytecodeArgument,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BytecodeArgumentCheck_ptr {
    pub ptr: *mut BytecodeArgumentCheck,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BytecodeArgumentMapping_ptr {
    pub ptr: *mut BytecodeArgumentMapping,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BigUnit_ptr {
    pub ptr: *mut CompilationUnitQueues_BigUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NonblockingPriorityUnit_ptr {
    pub ptr: *mut CompilationUnitQueues_NonblockingPriorityUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EntryBuilder_ptr {
    pub ptr: *mut DebugSideTableBuilder_EntryBuilder,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WeakScriptHandle_ptr {
    pub ptr: *mut WeakScriptHandle,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NameMap_ptr {
    pub ptr: *mut NameMap,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CanonicalTypeIndex_ptr {
    pub ptr: *mut CanonicalTypeIndex,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CustomSectionOffset_ptr {
    pub ptr: *mut CustomSectionOffset,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CachedDebuggingCode_ptr {
    pub ptr: *mut DebugInfoImpl_CachedDebuggingCode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Entry_ptr_92b89 {
    pub ptr: *mut DebugSideTable_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Value_ptr {
    pub ptr: *mut DebugSideTable_Entry_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DeserializationUnit_ptr {
    pub ptr: *mut DeserializationUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GlobalTraceEntry_ptr {
    pub ptr: *mut GlobalTraceEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_InliningTree_ptr_ptr {
    pub ptr: *mut *mut InliningTree,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LabelInfo_ptr {
    pub ptr: *mut LabelInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LiftoffVarState_ptr {
    pub ptr: *mut LiftoffVarState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MemoryTraceEntry_ptr {
    pub ptr: *mut MemoryTraceEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ModuleTypeIndex_ptr {
    pub ptr: *mut ModuleTypeIndex,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Line_ptr {
    pub ptr: *mut MultiLineStringBuilder_Line,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CodeSpaceData_ptr {
    pub ptr: *mut NativeModule_CodeSpaceData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RecGroup_ptr {
    pub ptr: *mut OffsetsProvider_RecGroup,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RefTypeKind_ptr {
    pub ptr: *mut RefTypeKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeDefinition_ptr {
    pub ptr: *mut TypeDefinition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_UnpublishedWasmCode_ptr {
    pub ptr: *mut UnpublishedWasmCode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ValueType_ptr {
    pub ptr: *mut ValueType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmCode_ptr_ptr {
    pub ptr: *mut *mut WasmCode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmCompilationResult_ptr {
    pub ptr: *mut WasmCompilationResult,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmCompilationUnit_ptr {
    pub ptr: *mut WasmCompilationUnit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmDataSegment_ptr {
    pub ptr: *mut WasmDataSegment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmElemSegment_ptr {
    pub ptr: *mut WasmElemSegment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmExport_ptr {
    pub ptr: *mut WasmExport,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmFunction_ptr {
    pub ptr: *mut WasmFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmFunctionBuilder_ptr_ptr {
    pub ptr: *mut *mut WasmFunctionBuilder,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmGlobal_ptr {
    pub ptr: *mut WasmGlobal,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmImport_ptr {
    pub ptr: *mut WasmImport,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmInitExpr_ptr {
    pub ptr: *mut WasmInitExpr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmMemory_ptr {
    pub ptr: *mut WasmMemory,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmStringRefLiteral_ptr {
    pub ptr: *mut WasmStringRefLiteral,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmTable_ptr {
    pub ptr: *mut WasmTable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmTag_ptr {
    pub ptr: *mut WasmTag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WellKnownImport_ptr {
    pub ptr: *mut WellKnownImport,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WireBytesRef_ptr {
    pub ptr: *mut WireBytesRef,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExportData_ptr {
    pub ptr: *mut ExportData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5acb {
    pub ptr: *mut GarbageCollectionFullMainThreadIncrementalMark,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_099b {
    pub ptr: *mut GarbageCollectionFullMainThreadIncrementalSweep,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DelayedEntry_ptr {
    pub ptr: *mut DefaultForegroundTaskRunner_DelayedEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WorkerThread_ptr_ptr {
    pub ptr: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Sampler_ptr_ptr {
    pub ptr: *mut *mut Sampler,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Segment_ptr_11a56 {
    pub ptr: *mut ErrorSupport_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EnvelopeEncoder_ptr {
    pub ptr: *mut EnvelopeEncoder,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_State_ptr_ptr_79c43 {
    pub ptr: *mut *mut State,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EntryMirror_ptr {
    pub ptr: *mut EntryMirror,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DisassemblyChunk_ptr {
    pub ptr: *mut DisassemblyChunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_InternalPropertyMirror_ptr {
    pub ptr: *mut InternalPropertyMirror,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PrivatePropertyMirror_ptr {
    pub ptr: *mut PrivatePropertyMirror,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PropertyMirror_ptr {
    pub ptr: *mut PropertyMirror,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_String16_ptr {
    pub ptr: *mut String16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CachedScript_ptr_ptr {
    pub ptr: *mut *mut V8DebuggerAgentImpl_CachedScript,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapSnapshotTask_ptr_ptr {
    pub ptr: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ProfileDescriptor_ptr {
    pub ptr: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_V8StackFrame_ptr {
    pub ptr: *mut V8StackFrame,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_V8StackTraceId_ptr {
    pub ptr: *mut V8StackTraceId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ContainerState_ptr {
    pub ptr: *mut ValueParserHandler_ContainerState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DictionaryValue_ptr_ptr {
    pub ptr: *mut *mut DictionaryValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fn_ptr {
    pub ptr: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_void_ptr_ptr {
    pub ptr: *mut *mut rt::c_void,
    pub count: usize,
}

impl __Cr___allocation_result_Entry_ptr_d46a9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Entry_ptr_7de3c {
    #[inline]
    pub unsafe fn new(__ptr: *mut FastIterateArray_Entry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Entry_ptr_25442 {
    #[inline]
    pub unsafe fn new(__ptr: *mut SwissNameDictionary_Rehash_Isolate_Entry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LoopHeader_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RawMachineAssembler_MakeReschedulable_LoopHeader, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_State_ptr_ptr_37a0b {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Formatter_State, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StackTraceDebugDetails_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StackTraceDebugDetails, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_i8_ptr_ptr_21914 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_usize_23b74(__ptr: *mut i8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_u16_ptr_2841c {
    #[inline]
    pub unsafe fn new(__ptr: *mut u16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_i8_ptr_ptr_cd89a {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const HeapObjectHeader, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_CpuProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const CpuProfileNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_d409 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const TemplateHashMapEntry_d008, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_ProfileNode_ptr_ptr_6f7e7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const ProfileNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CompilationDependency_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const CompilationDependency, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_NodeBase_ptr_ptr_3e2ed {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const NodeBase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_VirtualObject_ptr_ptr_997b7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const VirtualObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ObjectStatsEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapStatistics_ObjectStatsEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PageStatistics_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapStatistics_PageStatistics, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SpaceStatistics_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapStatistics_SpaceStatistics, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SweepingState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SweepingState, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SweptPageState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SweepingState_SweptPageState, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut BasePage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_50c3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicPersistent_MicrotaskQueue_1c92, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Block_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FreeList_Block, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut HeapBase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut MoveListener, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_NormalPage_ptr_ptr_22b59 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut NormalPage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut NormalPageSpace, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PageMemoryRegion_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut PageMemoryRegion, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PreFinalizer, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut StatsCollector_AllocationObserver, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c88f {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Sweeper_SweepingOnMutatorThreadObserver, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f64_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut f64, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_f32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut f32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Local_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Worklist_Tagged_HeapObject_64_Local, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Locale_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Locale, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MeasureUnit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MeasureUnit, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_UnicodeString_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut UnicodeString, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_isize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut isize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_i16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut i16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_cc27 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __map_const_iterator_c9b9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_cd47 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __map_const_iterator_2e1c, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result___state_i8_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut __state_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result___state_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut __state_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_csub_match_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut csub_match, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_i8_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i8_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_const_i8_ptr_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_745d {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut pair_const_PendingAssessment_ptr_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_0388 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_const_void_ptr_const_void_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i32_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i32_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_i32_Label_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i32_Label_ptr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_i32_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i32_ValueNode_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_i32_String16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_i32_String16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_i32_V8StackTraceId_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut pair_i32_V8StackTraceId, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_a291 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_9527, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_1155 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_shared_ptr_NativeModule_bool, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c386 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_span_const_u8_span_const_u8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_06d3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_span_const_u8_f2cd, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_44783 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_5423f, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_1589c {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_1a949, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_48b83 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_f376f, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_07f93 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_220ec, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_fc944 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_1bc98, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_span_const_u8_member_ptr_4d986 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_span_const_u8_member_022b3, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_f64, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_usize_0366b(__ptr: *mut pair_string_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_u8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_u32_CallTargetVector_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_CallTargetVector, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_94b2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_3966 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_u32_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_WellKnownImport, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_fn_void_ptr_ptr_c0a71 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_fn_void_ptr_0232b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_usize_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_usize_const_i8_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_usize_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_usize_u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_usize_usize_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut pair_usize_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_usize_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_usize_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_usize_NormalPage_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c3f3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Global_Context_const_i8_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_JSDispatchHandle_u16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_JSDispatchHandle_u16, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8003 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Node_ptr_PendingPhantomCallback, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_5406 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_41d9, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_c7e1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Handle_Object_Handle_Object, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_48e8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_a11d, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_f317 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Handle_String__Handle_Object, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_5e0b {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Literal_ptr_f5fa, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_6c7c {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Literal_ptr_7e99, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_0bfd {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_ParallelWorkItem_MutablePage_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_Tagged_String__i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut pair_Tagged_String__i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_0ec4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Variable_ptr_Variable_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_VariableProxy_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_VariableProxy_ptr_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_b7e1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut pair_Nestability_unique_ptr_Task, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_910c {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_String16_5977, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_pair_fn_void_ptr_ptr_f32e7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_fn_void_ptr_b2c61, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_fn_void_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut __Cr_pair_fn_void_ptr_77475, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_pair_fn_void_ptr_ptr_7c5af {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_pair_fn_void_ptr_77475, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_BackingStore_ptr_8f07a {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_BackingStore_e6e27, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_Global_Value_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_Global_Value, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_BackingStore_ptr_d312d {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_BackingStore_908c5, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_NativeModule, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_SectionBuffer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_SectionBuffer, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_AsyncStackTrace_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_AsyncStackTrace, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_StackFrame, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_shared_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_V8DebuggerScript, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_span_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut span_const_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ssub_match_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ssub_match, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_usize_4b4b3(__ptr: *mut string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_string_view_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut string_view, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_thread_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut thread, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_9727 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_const_i8_ptr_601b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_7fb5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_const_i8_ptr_0dbc, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_u32_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_u32_u32_u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_Flag_ptr_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_Flag_ptr_Flag_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_3b0a {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_Tagged_HeapObject_SlotType_usize, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_i8_array_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_i8_array, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_BaseSpace_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_BaseSpace, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_bb5a {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_array_PersistentNode_256, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Node, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_IdleTask_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut unique_ptr_IdleTask, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Task_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut __Cr_unique_ptr_Task_abff1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_Task_abff1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_ParallelItem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ParallelItem, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_TaskState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_TaskState, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CpuProfile, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Evacuator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Evacuator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_HeapSnapshot, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Scavenger_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Scavenger, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_BlockVector_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_BlockVector, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_132f {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut unique_ptr_TurbofanCompilationJob, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_a390 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_TurbofanCompilationJob, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_UpdatingItem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_UpdatingItem, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8732 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut unique_ptr_DelayedEventBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_QueueImpl_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_QueueImpl, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_AsyncCompileJob_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_AsyncCompileJob, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_fea2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CompilationEventCallback, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_StackMemory_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_StackMemory, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_WasmCode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_WorkerThread_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_WorkerThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_TraceBufferChunk_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_TraceBufferChunk, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f92e {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut unique_ptr_V8ConsoleMessage, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_V8DebuggerScript, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Inspectable, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_SearchMatch_ptr_d0516 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_SearchMatch_25ae3, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_BreakLocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_BreakLocation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_CallFrame_ptr_2ef9d {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_CallFrame_bd9ae, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_DebugSymbols, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Location_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Location, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_LocationRange_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_LocationRange, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c474 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ResolvedBreakpoint, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Scope_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Scope, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_ScriptPosition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ScriptPosition, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_SearchMatch_ptr_dc28b {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_SearchMatch_f5056, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_4065 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CollectGarbageCallback, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_afb7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SamplingHeapProfileNode, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_1d92 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SamplingHeapProfileSample, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_CoverageRange_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CoverageRange, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_FunctionCoverage_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_FunctionCoverage, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_PositionTickInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_PositionTickInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_ProfileNode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ProfileNode, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_ScriptCoverage_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ScriptCoverage, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_CallArgument_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CallArgument, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_CallFrame_ptr_e3390 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_CallFrame_2b440, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_EntryPreview_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_EntryPreview, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_37cc {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_InternalPropertyDescriptor, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_1558 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_PrivatePropertyDescriptor, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_5c96 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_PropertyPreview, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_RemoteObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_RemoteObject_46b3c, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_Domain_ptr_2ffd8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_Domain_c2cac, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_unique_ptr_Domain_ptr_21446 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_unique_ptr_Domain_886c1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Value_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_fd90 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unordered_map_9342, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_b396 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_HistogramUpdate_4b84, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_u8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_u16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_vector_u16_afb8d, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_Part_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_Part, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_vector_Node_ptr_6063a, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f6ec {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut vector_DeserializationUnit, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_ValueType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_weak_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut weak_ptr_NativeModule, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_u8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut u8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_usize_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_u16_ptr_ba530 {
    #[inline]
    pub unsafe fn new(__ptr: *mut u16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Allocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AllocationProfile_Allocation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Node_ptr_ptr_b1926 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut AllocationProfile_Node, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Sample_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AllocationProfile_Sample, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_CompiledWasmModule_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CompiledWasmModule, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CpuProfileDeoptFrame_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CpuProfileDeoptFrame, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CpuProfileDeoptInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CpuProfileDeoptInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LineTick_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CpuProfileNode_LineTick, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Global_ArrayBuffer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_ArrayBuffer, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_Object, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_String__ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_String_, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_Script_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut v8_Global_Script_12db9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_HeapStatsUpdate_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapStatsUpdate, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_line_info_t_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JitCodeEvent_line_info_t, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Local_Value_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Local_Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MemoryRange, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Chunk_ptr_0974d {
    #[inline]
    pub unsafe fn new(__ptr: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_StartupData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StartupData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AddressRegion_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AddressRegion, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_4056 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DiscriminatedUnion_f0d8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SmallVector_OpIndex_2_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SmallVector_OpIndex_2, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_JSDispatchHandle_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JSDispatchHandle, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_UniqueArray_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut UniqueArray_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Vector_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Vector_const_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_BreakLocation_ptr_11591 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BreakLocation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmScript_DebugSymbols, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ParallelItem_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ParallelItem, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Part_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Part, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PatternData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PatternData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PatternItem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PatternItem, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PatternMap_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PatternMap, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SharedFunctionInfoAndCount_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SharedFunctionInfoAndCount, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AllocationCounter_AllocationObserverCounter, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_AllocationTraceNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut AllocationTraceNode, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_FunctionInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut AllocationTracker_FunctionInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_NewCompiledDataForCachedSfi_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_BreakLocation_ptr_06b44 {
    #[inline]
    pub unsafe fn new(__ptr: *mut crate::src::debug::debug::BreakLocation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Builtin_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Builtin, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinDensitySlot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BuiltinsSorter_BuiltinDensitySlot, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Chunk_ptr_d0ffc {
    #[inline]
    pub unsafe fn new(__ptr: *mut ChunkedStream_u8_Chunk, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Chunk_ptr_b7b84 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ChunkedStream_u16_Chunk, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Cluster, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CodeCommentEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CodeCommentEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut CodeEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CodeEntryAndPosition, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ContextWorklistPair, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CoverageBlock_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CoverageBlock, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CoverageFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CoverageFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CoverageScript_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CoverageScript, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SampleInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut CpuProfile_SampleInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ContextChainElement_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugEvaluate_ContextBuilder_ContextChainElement, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeferredFinalizationJobData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DeferredFinalizationJobData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeoptimizationLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut DeoptimizationLiteral, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DeoptimizationLiteral, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ValueToMaterialize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Deoptimizer_ValueToMaterialize, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_UnresolvedForwardRef_ptr_44fad {
    #[inline]
    pub unsafe fn new(__ptr: *mut Deserializer_Isolate_UnresolvedForwardRef, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_UnresolvedForwardRef_ptr_93e86 {
    #[inline]
    pub unsafe fn new(__ptr: *mut Deserializer_LocalIsolate_UnresolvedForwardRef, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6669 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_AccessorInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_e3ec {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_AccessorPair, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DirectHandleUnchecked_BigInt_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_BigInt, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9e66 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_ExposedTrustedObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_05d7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_FeedbackCell, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_78f1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_FeedbackVector, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_943b {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_FunctionTemplateInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_1723 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_HeapObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ea42 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_InstructionStream, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6df5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_InterceptorInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_a99e {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_InternalizedString, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f8c2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_JSMessageObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6a81 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_JSPromise, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ce8b {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_JSReceiver, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DirectHandleUnchecked_Map_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_Map, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DirectHandleUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_Object, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DirectHandleUnchecked_Script_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_Script, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_64cc {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_SourceTextModule, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_2ba8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_String_, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_a037 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_WasmModuleObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_192c {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_WasmTagObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ElementsKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ElementsKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinLookupEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EmbeddedData_BuiltinLookupEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LayoutDescription_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EmbeddedData_LayoutDescription, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Edge_ptr_2bca3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut EmbedderGraphImpl_Edge, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_EntrySourceLocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EntrySourceLocation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ExternalPointerSlot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ExternalPointerSlot, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ed95 {
    #[inline]
    pub unsafe fn new(__ptr: *mut FinalizeUnoptimizedCompilationData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Flag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Flag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Flag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FunctionLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut FunctionLiteral, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_CallbackData_ptr_4f477 {
    #[inline]
    pub unsafe fn new(__ptr: *mut GCCallbacks_CallbackData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_CallbackData_ptr_f2434 {
    #[inline]
    pub unsafe fn new(__ptr: *mut GCCallbacksInSafepoint_CallbackData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Node_ptr_ptr_4de47 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut GlobalHandles_Node, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PendingPhantomCallback_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GlobalHandles_PendingPhantomCallback, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Handle_BytecodeArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_BytecodeArray, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_Code_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_Code, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_HeapObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_HeapObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_JSFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_JSFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_JSObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_JSObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_JSTypedArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_JSTypedArray, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_8fa5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Handle_InState_SourceTextModule_5_6, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Handle_NativeContext_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_NativeContext, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_Object, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_PrototypeInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_PrototypeInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_ScopeInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_ScopeInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_Script_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_Script, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_SharedFunctionInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Handle_TrustedObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Handle_TrustedObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_d4f4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_3ca6, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut HeapEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut HeapGraphEdge, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_34d9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut HeapObjectAllocationTracker, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_EntryInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapObjectsMap_EntryInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TimeInterval_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HeapObjectsMap_TimeInterval, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ICInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ICInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_IsCompiledScope_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut IsCompiledScope, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Isolate, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_JsonContinuation_ptr_197ca {
    #[inline]
    pub unsafe fn new(__ptr: *mut JsonParser_u8_JsonContinuation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_JsonContinuation_ptr_c27aa {
    #[inline]
    pub unsafe fn new(__ptr: *mut JsonParser_u16_JsonContinuation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_JumpInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JumpOptimizationInfo_JumpInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_JumpTableInfoEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JumpTableInfoEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut LargePage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Job_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut LazyCompileDispatcher_Job, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LocalUnchecked_Array_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Array, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LocalUnchecked_Context_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Context, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LocalUnchecked_Message_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Message, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LocalUnchecked_Module_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Module, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LocalUnchecked_Name_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Name, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LocalUnchecked_Value_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut LogEventListener, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MachineRepresentation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MachineType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MachineType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MemoryPool_PooledVirtualMemory, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MigrationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut MigrationObserver, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut MutablePage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_NormalPage_ptr_ptr_9739c {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut crate::src::heap::normal_page::NormalPage, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NumberFormatSpan, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ObjectData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ObjectStats_ObjectData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_InlinedFunctionHolder_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OptimizedCompilationInfo_InlinedFunctionHolder, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Declaration_ptr_364b3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParserBase_Parser_DeclarationParsingResult_Declaration, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Declaration_ptr_fbe94 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PerClientSafepointData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PerClientSafepointData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PinnedObjectEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PooledPage_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PooledPage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Position_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Position, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PrivateMember_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PrivateMember, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_ProfileNode_ptr_ptr_384ca {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ProfileNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PropertyDescriptor_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PropertyDescriptor, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ExternalPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TrustedPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ReadOnlyPage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CompressedEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SafepointTableBuilder_CompressedEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Scope, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Segment_ptr_cd58c {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentedTable_f810_Segment, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Segment_ptr_079a3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentedTable_63dc_Segment, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Segment_ptr_be47f {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentedTable_JSDispatchEntry_536870912_Segment, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Segment_ptr_32c54 {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentedTable_6649_Segment, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Stream_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentsIterator_Segment_CompactionResult_Stream, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8a7b {
    #[inline]
    pub unsafe fn new(__ptr: *mut SerializeEmbedderFieldsCallback, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BackrefLocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Serializer_BackrefLocation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SerializableContext_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SnapshotCreatorImpl_SerializableContext, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_3c012 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourcePositionInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourcePositionInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourcePositionTable_SourcePositionTuple, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SourceScopeInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourceScopeInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourceScopeUse_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourceScopeUse, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ConcurrentMajorSweeper_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Sweeper_ConcurrentMajorSweeper, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ConcurrentMinorSweeper_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Sweeper_ConcurrentMinorSweeper, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Tagged_Context_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_Context, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_HeapObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_Object, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Tagged_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_SharedFunctionInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Tagged_WeakArrayList_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_WeakArrayList, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TaggedImpl_1_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TaggedImpl_1_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TracedNodeBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TracedNodeBlock, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_iterator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TranslatedFrame_iterator, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ObjectPosition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TranslatedState_ObjectPosition, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TrustedPointerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TrustedPointerTableEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_217d {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut TurbofanCompilationJob, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TypedSlot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypedSlots_TypedSlot, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Chunk_ptr_0608d {
    #[inline]
    pub unsafe fn new(__ptr: *mut Utf8ExternalStreamingStream_Chunk, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Variable_ptr_ptr_921c9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Variable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut VirtualMemory, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MarkingItem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Zone, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BaselineCompilerTask_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BaselineCompilerTask, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BasicBlock_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut BasicBlock, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_BasicBlock_ptr_ptr_5e36c {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut BasicBlock, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LoopStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ExceptionHandler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut BytecodeGraphBuilder_ExceptionHandler, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_IteratorsStates_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_CaseInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CaseInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_3c11 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut CodeAssemblerExceptionHandlerLabel, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DFSStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ControlEquivalence_DFSStackEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeoptimizationExit_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut DeoptimizationExit, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Edge_ptr_178ed {
    #[inline]
    pub unsafe fn new(__ptr: *mut Edge, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_NodeState_ptr_ptr_13d33 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut EffectGraphReducer_NodeState, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_NodeState_ptr_ptr_7a9e9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut GraphReducer_NodeState, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut MoveOperands, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Node_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut Node, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Node_ptr_ptr_02b09 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Node, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_NodeState_ptr_ptr_64947 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut RepresentationSelector_NodeState, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_RpoNumber_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut RpoNumber, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StatsScope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ZoneStats_StatsScope, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_GeneratorSplitEdge_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_OpIndex_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut OpIndex, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_ee24f {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_bool_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_cdf0a {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_7b5ed {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_de4e7 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_def95 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_c701c {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_64136 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_8e6a_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_1bac7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_Type_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_78e24 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_e3e73 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut FieldValuesTable_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_3d69c {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_ValueType_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_837b {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_bool_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ca8e {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_4257 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_239a {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_b227 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_OpIndex_VariableData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_5fbd {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_073b {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_9c35, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_56c1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_Type_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_0ce1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_3ad0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_4ab2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_ValueType_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_RegisterInfo_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_BasicBlock_ptr_ptr_38b4b {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeferredCodeInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut DeferredCodeInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EagerDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut EagerDeoptInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StackEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LazyDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut LazyDeoptInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LoopUsedNodes_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LoopEffects_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut LoopEffects, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HandlerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut MaglevGraphBuilder_HandlerTableEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Node_ptr_ptr_218a9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut crate::src::maglev::maglev_ir::Node, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_NodeBase_ptr_ptr_3320f {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut NodeBase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StraightForwardRegisterAllocator_SpillSlotInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Variable_ptr_ptr_894bc {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SubgraphBase_3fd1_Variable, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_VirtualObject_ptr_ptr_650cd {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut VirtualObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BytecodeArgument_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BytecodeArgument, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BytecodeArgumentCheck, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BytecodeArgumentMapping_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BytecodeArgumentMapping, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BigUnit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CompilationUnitQueues_BigUnit, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CompilationUnitQueues_NonblockingPriorityUnit, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_EntryBuilder_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugSideTableBuilder_EntryBuilder, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WeakScriptHandle, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NameMap_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NameMap, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CanonicalTypeIndex, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CustomSectionOffset_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CustomSectionOffset, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugInfoImpl_CachedDebuggingCode, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Entry_ptr_92b89 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugSideTable_Entry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Value_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugSideTable_Entry_Value, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DeserializationUnit, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_GlobalTraceEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GlobalTraceEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut InliningTree, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LabelInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LabelInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LiftoffVarState, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MemoryTraceEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MemoryTraceEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ModuleTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ModuleTypeIndex, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Line_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MultiLineStringBuilder_Line, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_CodeSpaceData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NativeModule_CodeSpaceData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_RecGroup_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OffsetsProvider_RecGroup, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_RefTypeKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RefTypeKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeDefinition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypeDefinition, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut UnpublishedWasmCode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ValueType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WasmCode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmCompilationResult_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmCompilationResult, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmCompilationUnit, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmDataSegment_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmDataSegment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmElemSegment_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmElemSegment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmExport_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmExport, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmFunctionBuilder_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WasmFunctionBuilder, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmGlobal, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmImport_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmImport, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmInitExpr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmInitExpr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmMemory_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmMemory, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmStringRefLiteral_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmStringRefLiteral, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmTable_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmTable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmTag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmTag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WellKnownImport, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WireBytesRef_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WireBytesRef, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ExportData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ExportData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_5acb {
    #[inline]
    pub unsafe fn new(__ptr: *mut GarbageCollectionFullMainThreadIncrementalMark, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_099b {
    #[inline]
    pub unsafe fn new(__ptr: *mut GarbageCollectionFullMainThreadIncrementalSweep, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DefaultForegroundTaskRunner_DelayedEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_WorkerThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Sampler, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Segment_ptr_11a56 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ErrorSupport_Segment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EnvelopeEncoder_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EnvelopeEncoder, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_State_ptr_ptr_79c43 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut State, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EntryMirror_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EntryMirror, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DisassemblyChunk_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DisassemblyChunk, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_InternalPropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InternalPropertyMirror, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PrivatePropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PrivatePropertyMirror, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PropertyMirror, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_String16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut String16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CachedScript_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut V8DebuggerAgentImpl_CachedScript, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut V8ProfilerAgentImpl_ProfileDescriptor, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_V8StackFrame_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut V8StackFrame, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_V8StackTraceId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut V8StackTraceId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ContainerState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ValueParserHandler_ContainerState, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DictionaryValue_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut DictionaryValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_fn_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut rt::c_void, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_bd68(
    __alloc: *mut __Cr_allocator_Entry_f5b9f,
    __n: usize,
) -> __Cr___allocation_result_Entry_ptr_7de3c {
    __Cr___allocation_result_Entry_ptr_7de3c::new(__Cr_allocator_Entry_f5b9f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_bd31(
    __alloc: *mut __Cr_allocator_Entry_e4865,
    __n: usize,
) -> __Cr___allocation_result_Entry_ptr_d46a9 {
    __Cr___allocation_result_Entry_ptr_d46a9::new(__Cr_allocator_Entry_e4865::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_f4e9(
    __alloc: *mut __Cr_allocator_Entry_2fd08,
    __n: usize,
) -> __Cr___allocation_result_Entry_ptr_25442 {
    __Cr___allocation_result_Entry_ptr_25442::new(__Cr_allocator_Entry_2fd08::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c571(
    __alloc: *mut allocator_LoopHeader,
    __n: usize,
) -> __allocation_result_LoopHeader_ptr {
    __allocation_result_LoopHeader_ptr::new(allocator_LoopHeader::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_086d(
    __alloc: *mut __Cr_allocator_State_ptr_7c41a,
    __n: usize,
) -> __Cr___allocation_result_State_ptr_ptr_37a0b {
    __Cr___allocation_result_State_ptr_ptr_37a0b::new(__Cr_allocator_State_ptr_7c41a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ce1a(
    __alloc: *mut allocator_StackTraceDebugDetails,
    __n: usize,
) -> __allocation_result_StackTraceDebugDetails_ptr {
    __allocation_result_StackTraceDebugDetails_ptr::new(allocator_StackTraceDebugDetails::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i8_ptr_872c(
    __alloc: *mut allocator_i8_ptr,
    __n: usize,
) -> __Cr___allocation_result_i8_ptr_ptr_21914 {
    __Cr___allocation_result_i8_ptr_ptr_21914::new(allocator_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_u16_189d(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    __n: usize,
) -> __Cr___allocation_result_u16_ptr_2841c {
    __Cr___allocation_result_u16_ptr_2841c::new(__Cr_allocator_u16_bd7c8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i8_2bf5(
    __alloc: *mut allocator_i8,
    __n: usize,
) -> __allocation_result_i8_ptr {
    __allocation_result_i8_ptr::__Cr_new_i8_ptr_usize_23b74(allocator_i8::__Cr_allocate_usize_c8ef6(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4192(
    __alloc: *mut allocator_const_i8_ptr,
    __n: usize,
) -> __Cr___allocation_result_i8_ptr_ptr_cd89a {
    __Cr___allocation_result_i8_ptr_ptr_cd89a::new(allocator_const_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8835(
    __alloc: *mut allocator_const_HeapObjectHeader_ptr,
    __n: usize,
) -> __allocation_result_HeapObjectHeader_ptr_ptr {
    __allocation_result_HeapObjectHeader_ptr_ptr::new(allocator_const_HeapObjectHeader_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cd30(
    __alloc: *mut allocator_const_CpuProfileNode_ptr,
    __n: usize,
) -> __allocation_result_CpuProfileNode_ptr_ptr {
    __allocation_result_CpuProfileNode_ptr_ptr::new(allocator_const_CpuProfileNode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5ba1(__alloc: *mut allocator_5010, __n: usize) -> __allocation_result_d409 {
    __allocation_result_d409::new(allocator_5010::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4a0e(
    __alloc: *mut allocator_const_ProfileNode_ptr,
    __n: usize,
) -> __Cr___allocation_result_ProfileNode_ptr_ptr_6f7e7 {
    __Cr___allocation_result_ProfileNode_ptr_ptr_6f7e7::new(
        allocator_const_ProfileNode_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1b87(
    __alloc: *mut allocator_const_CompilationDependency_ptr,
    __n: usize,
) -> __allocation_result_CompilationDependency_ptr_ptr {
    __allocation_result_CompilationDependency_ptr_ptr::new(
        allocator_const_CompilationDependency_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6424(
    __alloc: *mut allocator_const_NodeBase_ptr,
    __n: usize,
) -> __Cr___allocation_result_NodeBase_ptr_ptr_3e2ed {
    __Cr___allocation_result_NodeBase_ptr_ptr_3e2ed::new(allocator_const_NodeBase_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_10d8(
    __alloc: *mut allocator_const_VirtualObject_ptr,
    __n: usize,
) -> __Cr___allocation_result_VirtualObject_ptr_ptr_997b7 {
    __Cr___allocation_result_VirtualObject_ptr_ptr_997b7::new(
        allocator_const_VirtualObject_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0073(
    __alloc: *mut allocator_ObjectStatsEntry,
    __n: usize,
) -> __allocation_result_ObjectStatsEntry_ptr {
    __allocation_result_ObjectStatsEntry_ptr::new(allocator_ObjectStatsEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bf5b(
    __alloc: *mut allocator_PageStatistics,
    __n: usize,
) -> __allocation_result_PageStatistics_ptr {
    __allocation_result_PageStatistics_ptr::new(allocator_PageStatistics::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_aa30(
    __alloc: *mut allocator_SpaceStatistics,
    __n: usize,
) -> __allocation_result_SpaceStatistics_ptr {
    __allocation_result_SpaceStatistics_ptr::new(allocator_SpaceStatistics::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4f96(
    __alloc: *mut allocator_SweptPageState,
    __n: usize,
) -> __allocation_result_SweptPageState_ptr {
    __allocation_result_SweptPageState_ptr::new(allocator_SweptPageState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_216d(
    __alloc: *mut allocator_SweepingState,
    __n: usize,
) -> __allocation_result_SweepingState_ptr {
    __allocation_result_SweepingState_ptr::new(allocator_SweepingState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8fd9(
    __alloc: *mut allocator_BasePage_ptr,
    __n: usize,
) -> __allocation_result_BasePage_ptr_ptr {
    __allocation_result_BasePage_ptr_ptr::new(allocator_BasePage_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_613c(__alloc: *mut allocator_1ee2, __n: usize) -> __allocation_result_50c3 {
    __allocation_result_50c3::new(allocator_1ee2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Block_b326(
    __alloc: *mut allocator_Block,
    __n: usize,
) -> __allocation_result_Block_ptr {
    __allocation_result_Block_ptr::new(allocator_Block::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9f35(
    __alloc: *mut allocator_HeapBase_ptr,
    __n: usize,
) -> __allocation_result_HeapBase_ptr_ptr {
    __allocation_result_HeapBase_ptr_ptr::new(allocator_HeapBase_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ad99(
    __alloc: *mut allocator_MoveListener_ptr,
    __n: usize,
) -> __allocation_result_MoveListener_ptr_ptr {
    __allocation_result_MoveListener_ptr_ptr::new(allocator_MoveListener_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cd1c(
    __alloc: *mut __Cr_allocator_NormalPage_ptr_d561b,
    __n: usize,
) -> __Cr___allocation_result_NormalPage_ptr_ptr_22b59 {
    __Cr___allocation_result_NormalPage_ptr_ptr_22b59::new(
        __Cr_allocator_NormalPage_ptr_d561b::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3849(
    __alloc: *mut allocator_NormalPageSpace_ptr,
    __n: usize,
) -> __allocation_result_NormalPageSpace_ptr_ptr {
    __allocation_result_NormalPageSpace_ptr_ptr::new(allocator_NormalPageSpace_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3d16(
    __alloc: *mut allocator_PageMemoryRegion_ptr,
    __n: usize,
) -> __allocation_result_PageMemoryRegion_ptr_ptr {
    __allocation_result_PageMemoryRegion_ptr_ptr::new(allocator_PageMemoryRegion_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d63c(
    __alloc: *mut allocator_PreFinalizer,
    __n: usize,
) -> __allocation_result_PreFinalizer_ptr {
    __allocation_result_PreFinalizer_ptr::new(allocator_PreFinalizer::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4200(
    __alloc: *mut allocator_AllocationObserver_ptr,
    __n: usize,
) -> __allocation_result_AllocationObserver_ptr_ptr {
    __allocation_result_AllocationObserver_ptr_ptr::new(allocator_AllocationObserver_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0897(__alloc: *mut allocator_ab11, __n: usize) -> __allocation_result_c88f {
    __allocation_result_c88f::new(allocator_ab11::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_f64_1d82(
    __alloc: *mut allocator_f64,
    __n: usize,
) -> __allocation_result_f64_ptr {
    __allocation_result_f64_ptr::new(allocator_f64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_f32_a483(
    __alloc: *mut allocator_f32,
    __n: usize,
) -> __allocation_result_f32_ptr {
    __allocation_result_f32_ptr::new(allocator_f32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Local_ebde(
    __alloc: *mut allocator_Local,
    __n: usize,
) -> __allocation_result_Local_ptr {
    __allocation_result_Local_ptr::new(allocator_Local::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Locale_bee2(
    __alloc: *mut allocator_Locale,
    __n: usize,
) -> __allocation_result_Locale_ptr {
    __allocation_result_Locale_ptr::new(allocator_Locale::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1b5f(
    __alloc: *mut allocator_MeasureUnit,
    __n: usize,
) -> __allocation_result_MeasureUnit_ptr {
    __allocation_result_MeasureUnit_ptr::new(allocator_MeasureUnit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7e9c(
    __alloc: *mut allocator_UnicodeString,
    __n: usize,
) -> __allocation_result_UnicodeString_ptr {
    __allocation_result_UnicodeString_ptr::new(allocator_UnicodeString::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_46ad(__alloc: *mut allocator_i32_ptr, __n: usize) -> __allocation_result_i32_ptr_ptr {
    __allocation_result_i32_ptr_ptr::new(allocator_i32_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i32_f11b(
    __alloc: *mut allocator_i32,
    __n: usize,
) -> __allocation_result_i32_ptr {
    __allocation_result_i32_ptr::new(allocator_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_isize_bddd(
    __alloc: *mut allocator_isize,
    __n: usize,
) -> __allocation_result_isize_ptr {
    __allocation_result_isize_ptr::new(allocator_isize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i16_ba8c(
    __alloc: *mut allocator_i16,
    __n: usize,
) -> __allocation_result_i16_ptr {
    __allocation_result_i16_ptr::new(allocator_i16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d9b1(__alloc: *mut allocator_0fb7, __n: usize) -> __allocation_result_cc27 {
    __allocation_result_cc27::new(allocator_0fb7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d7df(__alloc: *mut allocator_1fb8, __n: usize) -> __allocation_result_cd47 {
    __allocation_result_cd47::new(allocator_1fb8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3ebe(
    __alloc: *mut allocator___state_i8_ptr,
    __n: usize,
) -> __allocation_result___state_i8_ptr_ptr {
    __allocation_result___state_i8_ptr_ptr::new(allocator___state_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ed89(
    __alloc: *mut allocator___state_i8,
    __n: usize,
) -> __allocation_result___state_i8_ptr {
    __allocation_result___state_i8_ptr::new(allocator___state_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f427(
    __alloc: *mut allocator_csub_match,
    __n: usize,
) -> __allocation_result_csub_match_ptr {
    __allocation_result_csub_match_ptr::new(allocator_csub_match::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1b47(
    __alloc: *mut allocator_pair_i8_i8,
    __n: usize,
) -> __allocation_result_pair_i8_i8_ptr {
    __allocation_result_pair_i8_i8_ptr::new(allocator_pair_i8_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d5c2_allocator_pair_const_i8_ptr_i32_ref(
    __alloc: *mut allocator_pair_const_i8_ptr_i32,
    __n: usize,
) -> __allocation_result_pair_const_i8_ptr_i32_ptr {
    __allocation_result_pair_const_i8_ptr_i32_ptr::new(allocator_pair_const_i8_ptr_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8cd5(__alloc: *mut allocator_1e21, __n: usize) -> __allocation_result_0388 {
    __allocation_result_0388::new(allocator_1e21::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_524f(
    __alloc: *mut allocator_pair_i32_i32,
    __n: usize,
) -> __allocation_result_pair_i32_i32_ptr {
    __allocation_result_pair_i32_i32_ptr::new(allocator_pair_i32_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_472a(
    __alloc: *mut allocator_pair_i32_usize,
    __n: usize,
) -> __allocation_result_pair_i32_usize_ptr {
    __allocation_result_pair_i32_usize_ptr::new(allocator_pair_i32_usize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8aa7(
    __alloc: *mut allocator_pair_i32_Label_ptr,
    __n: usize,
) -> __allocation_result_pair_i32_Label_ptr_ptr {
    __allocation_result_pair_i32_Label_ptr_ptr::new(allocator_pair_i32_Label_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_efa2(
    __alloc: *mut allocator_pair_i32_ValueNode_ptr,
    __n: usize,
) -> __allocation_result_pair_i32_ValueNode_ptr_ptr {
    __allocation_result_pair_i32_ValueNode_ptr_ptr::new(allocator_pair_i32_ValueNode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a443(
    __alloc: *mut allocator_pair_i32_String16,
    __n: usize,
) -> __allocation_result_pair_i32_String16_ptr {
    __allocation_result_pair_i32_String16_ptr::new(allocator_pair_i32_String16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3d8d(
    __alloc: *mut allocator_pair_i32_V8StackTraceId_ptr,
    __n: usize,
) -> __allocation_result_pair_i32_V8StackTraceId_ptr_ptr {
    __allocation_result_pair_i32_V8StackTraceId_ptr_ptr::new(
        allocator_pair_i32_V8StackTraceId_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3d0a(__alloc: *mut allocator_c62f, __n: usize) -> __allocation_result_a291 {
    __allocation_result_a291::new(allocator_c62f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9368(__alloc: *mut allocator_f648, __n: usize) -> __allocation_result_1155 {
    __allocation_result_1155::new(allocator_f648::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b896(
    __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
    __n: usize,
) -> __allocation_result_c386 {
    __allocation_result_c386::new(allocator_pair_span_const_u8_span_const_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_26fb(__alloc: *mut allocator_93ac, __n: usize) -> __allocation_result_06d3 {
    __allocation_result_06d3::new(allocator_93ac::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5269(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_c6b1d,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_44783 {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_44783::new(
        __Cr_allocator_pair_span_const_u8_member_c6b1d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9045(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_d22bc,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_1589c {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_1589c::new(
        __Cr_allocator_pair_span_const_u8_member_d22bc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_4c88(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_5e32e,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_48b83 {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_48b83::new(
        __Cr_allocator_pair_span_const_u8_member_5e32e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_380a(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_652cf,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_07f93 {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_07f93::new(
        __Cr_allocator_pair_span_const_u8_member_652cf::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a016(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_342fa,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_fc944 {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_fc944::new(
        __Cr_allocator_pair_span_const_u8_member_342fa::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fe5c(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_e9219,
    __n: usize,
) -> __Cr___allocation_result_pair_span_const_u8_member_ptr_4d986 {
    __Cr___allocation_result_pair_span_const_u8_member_ptr_4d986::new(
        __Cr_allocator_pair_span_const_u8_member_e9219::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_032b(
    __alloc: *mut allocator_pair_string_f64,
    __n: usize,
) -> __allocation_result_pair_string_f64_ptr {
    __allocation_result_pair_string_f64_ptr::new(allocator_pair_string_f64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_76da(
    __alloc: *mut allocator_pair_string_string,
    __n: usize,
) -> __allocation_result_pair_string_string_ptr {
    __allocation_result_pair_string_string_ptr::__Cr_new_pair_string_string_ptr_usize_0366b(
        allocator_pair_string_string::__Cr_allocate_usize_58b26(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e4b2(
    __alloc: *mut allocator_pair_u32_u8,
    __n: usize,
) -> __allocation_result_pair_u32_u8_ptr {
    __allocation_result_pair_u32_u8_ptr::new(allocator_pair_u32_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d193(
    __alloc: *mut allocator_pair_u32_u32,
    __n: usize,
) -> __allocation_result_pair_u32_u32_ptr {
    __allocation_result_pair_u32_u32_ptr::new(allocator_pair_u32_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_51be(
    __alloc: *mut allocator_pair_u32_CallTargetVector,
    __n: usize,
) -> __allocation_result_pair_u32_CallTargetVector_ptr {
    __allocation_result_pair_u32_CallTargetVector_ptr::new(
        allocator_pair_u32_CallTargetVector::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fd0f(
    __alloc: *mut __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90,
    __n: usize,
) -> __allocation_result_94b2 {
    __allocation_result_94b2::new(__Cr_allocator_pair_u32_UnresolvedForwardRef_48d90::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e933(
    __alloc: *mut __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6,
    __n: usize,
) -> __allocation_result_3966 {
    __allocation_result_3966::new(__Cr_allocator_pair_u32_UnresolvedForwardRef_116c6::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_43e1(
    __alloc: *mut allocator_pair_u32_WellKnownImport,
    __n: usize,
) -> __allocation_result_pair_u32_WellKnownImport_ptr {
    __allocation_result_pair_u32_WellKnownImport_ptr::new(
        allocator_pair_u32_WellKnownImport::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_5e2e(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_ae888,
    __n: usize,
) -> __Cr___allocation_result_pair_fn_void_ptr_ptr_c0a71 {
    __Cr___allocation_result_pair_fn_void_ptr_ptr_c0a71::new(
        __Cr_allocator_pair_fn_void_ptr_ae888::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2f15(
    __alloc: *mut allocator_pair_usize_const_i8_ptr,
    __n: usize,
) -> __allocation_result_pair_usize_const_i8_ptr_ptr {
    __allocation_result_pair_usize_const_i8_ptr_ptr::new(allocator_pair_usize_const_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ac27(
    __alloc: *mut allocator_pair_usize_u32,
    __n: usize,
) -> __allocation_result_pair_usize_u32_ptr {
    __allocation_result_pair_usize_u32_ptr::new(allocator_pair_usize_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e727(
    __alloc: *mut allocator_pair_usize_usize_ptr,
    __n: usize,
) -> __allocation_result_pair_usize_usize_ptr_ptr {
    __allocation_result_pair_usize_usize_ptr_ptr::new(allocator_pair_usize_usize_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_841f(
    __alloc: *mut allocator_pair_usize_usize,
    __n: usize,
) -> __allocation_result_pair_usize_usize_ptr {
    __allocation_result_pair_usize_usize_ptr::new(allocator_pair_usize_usize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a65f(
    __alloc: *mut allocator_pair_usize_NormalPage_ptr,
    __n: usize,
) -> __allocation_result_pair_usize_NormalPage_ptr_ptr {
    __allocation_result_pair_usize_NormalPage_ptr_ptr::new(
        allocator_pair_usize_NormalPage_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7602(
    __alloc: *mut allocator_pair_Global_Context_const_i8_ptr,
    __n: usize,
) -> __allocation_result_c3f3 {
    __allocation_result_c3f3::new(allocator_pair_Global_Context_const_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5826(
    __alloc: *mut allocator_pair_JSDispatchHandle_u16,
    __n: usize,
) -> __allocation_result_pair_JSDispatchHandle_u16_ptr {
    __allocation_result_pair_JSDispatchHandle_u16_ptr::new(
        allocator_pair_JSDispatchHandle_u16::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fb1d(__alloc: *mut allocator_a281, __n: usize) -> __allocation_result_8003 {
    __allocation_result_8003::new(allocator_a281::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7f0b(__alloc: *mut allocator_3b7b, __n: usize) -> __allocation_result_5406 {
    __allocation_result_5406::new(allocator_3b7b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4e57(
    __alloc: *mut allocator_pair_Handle_Object_Handle_Object,
    __n: usize,
) -> __allocation_result_c7e1 {
    __allocation_result_c7e1::new(allocator_pair_Handle_Object_Handle_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7859(__alloc: *mut allocator_70da, __n: usize) -> __allocation_result_48e8 {
    __allocation_result_48e8::new(allocator_70da::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c924(__alloc: *mut allocator_49d4, __n: usize) -> __allocation_result_f317 {
    __allocation_result_f317::new(allocator_49d4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4c67(__alloc: *mut allocator_e81d, __n: usize) -> __allocation_result_5e0b {
    __allocation_result_5e0b::new(allocator_e81d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9f9e(__alloc: *mut allocator_fdf7, __n: usize) -> __allocation_result_6c7c {
    __allocation_result_6c7c::new(allocator_fdf7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_43aa(__alloc: *mut allocator_9892, __n: usize) -> __allocation_result_0bfd {
    __allocation_result_0bfd::new(allocator_9892::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_748e(
    __alloc: *mut allocator_pair_Tagged_String__i32_ptr,
    __n: usize,
) -> __allocation_result_pair_Tagged_String__i32_ptr_ptr {
    __allocation_result_pair_Tagged_String__i32_ptr_ptr::new(
        allocator_pair_Tagged_String__i32_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_49e8(
    __alloc: *mut allocator_pair_Variable_ptr_Variable_ptr,
    __n: usize,
) -> __allocation_result_0ec4 {
    __allocation_result_0ec4::new(allocator_pair_Variable_ptr_Variable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d349(
    __alloc: *mut allocator_pair_VariableProxy_ptr_i32,
    __n: usize,
) -> __allocation_result_pair_VariableProxy_ptr_i32_ptr {
    __allocation_result_pair_VariableProxy_ptr_i32_ptr::new(
        allocator_pair_VariableProxy_ptr_i32::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3371(__alloc: *mut allocator_de5c, __n: usize) -> __allocation_result_b7e1 {
    __allocation_result_b7e1::new(allocator_de5c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3f8a(__alloc: *mut allocator_772a, __n: usize) -> __allocation_result_910c {
    __allocation_result_910c::new(allocator_772a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_239a(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_c5b6e,
    __n: usize,
) -> __Cr___allocation_result_pair_fn_void_ptr_ptr_f32e7 {
    __Cr___allocation_result_pair_fn_void_ptr_ptr_f32e7::new(
        __Cr_allocator_pair_fn_void_ptr_c5b6e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e740(
    __alloc: *mut allocator_pair_fn_void_ptr_ptr,
    __n: usize,
) -> __allocation_result_pair_fn_void_ptr_ptr_ptr {
    __allocation_result_pair_fn_void_ptr_ptr_ptr::new(allocator_pair_fn_void_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5b3c(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    __n: usize,
) -> __Cr___allocation_result_pair_fn_void_ptr_ptr_7c5af {
    __Cr___allocation_result_pair_fn_void_ptr_ptr_7c5af::new(
        __Cr_allocator_pair_fn_void_ptr_54781::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c644(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_BackingStore_ptr_8f07a {
    __Cr___allocation_result_shared_ptr_BackingStore_ptr_8f07a::new(
        __Cr_allocator_shared_ptr_BackingStore_65a1d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_b654(
    __alloc: *mut allocator_shared_ptr_Global_Value,
    __n: usize,
) -> __allocation_result_shared_ptr_Global_Value_ptr {
    __allocation_result_shared_ptr_Global_Value_ptr::new(allocator_shared_ptr_Global_Value::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_60c0(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_47487,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_BackingStore_ptr_d312d {
    __Cr___allocation_result_shared_ptr_BackingStore_ptr_d312d::new(
        __Cr_allocator_shared_ptr_BackingStore_47487::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_af1f(
    __alloc: *mut allocator_shared_ptr_NativeModule,
    __n: usize,
) -> __allocation_result_shared_ptr_NativeModule_ptr {
    __allocation_result_shared_ptr_NativeModule_ptr::new(allocator_shared_ptr_NativeModule::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7b24(
    __alloc: *mut allocator_shared_ptr_SectionBuffer,
    __n: usize,
) -> __allocation_result_shared_ptr_SectionBuffer_ptr {
    __allocation_result_shared_ptr_SectionBuffer_ptr::new(
        allocator_shared_ptr_SectionBuffer::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_86cd(
    __alloc: *mut allocator_shared_ptr_AsyncStackTrace,
    __n: usize,
) -> __allocation_result_shared_ptr_AsyncStackTrace_ptr {
    __allocation_result_shared_ptr_AsyncStackTrace_ptr::new(
        allocator_shared_ptr_AsyncStackTrace::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f83e(
    __alloc: *mut allocator_shared_ptr_StackFrame,
    __n: usize,
) -> __allocation_result_shared_ptr_StackFrame_ptr {
    __allocation_result_shared_ptr_StackFrame_ptr::new(allocator_shared_ptr_StackFrame::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_042d(
    __alloc: *mut allocator_shared_ptr_V8DebuggerScript,
    __n: usize,
) -> __allocation_result_shared_ptr_V8DebuggerScript_ptr {
    __allocation_result_shared_ptr_V8DebuggerScript_ptr::new(
        allocator_shared_ptr_V8DebuggerScript::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_723c(
    __alloc: *mut allocator_span_const_i8,
    __n: usize,
) -> __allocation_result_span_const_i8_ptr {
    __allocation_result_span_const_i8_ptr::new(allocator_span_const_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c727(
    __alloc: *mut allocator_ssub_match,
    __n: usize,
) -> __allocation_result_ssub_match_ptr {
    __allocation_result_ssub_match_ptr::new(allocator_ssub_match::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_string_5373(
    __alloc: *mut allocator_string,
    __n: usize,
) -> __allocation_result_string_ptr {
    __allocation_result_string_ptr::__Cr_new_string_ptr_usize_4b4b3(
        allocator_string::__Cr_allocate_usize_b2246(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e5fd(
    __alloc: *mut allocator_string_view,
    __n: usize,
) -> __allocation_result_string_view_ptr {
    __allocation_result_string_view_ptr::new(allocator_string_view::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_thread_d177(
    __alloc: *mut allocator_thread,
    __n: usize,
) -> __allocation_result_thread_ptr {
    __allocation_result_thread_ptr::new(allocator_thread::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_39b4(__alloc: *mut allocator_9b49, __n: usize) -> __allocation_result_9727 {
    __allocation_result_9727::new(allocator_9b49::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f219(__alloc: *mut allocator_47f1, __n: usize) -> __allocation_result_7fb5 {
    __allocation_result_7fb5::new(allocator_47f1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_533e(
    __alloc: *mut allocator_tuple_u32_u32_u32,
    __n: usize,
) -> __allocation_result_tuple_u32_u32_u32_ptr {
    __allocation_result_tuple_u32_u32_u32_ptr::new(allocator_tuple_u32_u32_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_93ed(
    __alloc: *mut allocator_tuple_Flag_ptr_Flag_ptr,
    __n: usize,
) -> __allocation_result_tuple_Flag_ptr_Flag_ptr_ptr {
    __allocation_result_tuple_Flag_ptr_Flag_ptr_ptr::new(allocator_tuple_Flag_ptr_Flag_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d54c(__alloc: *mut allocator_7958, __n: usize) -> __allocation_result_3b0a {
    __allocation_result_3b0a::new(allocator_7958::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c708(
    __alloc: *mut allocator_unique_ptr_i8_array,
    __n: usize,
) -> __allocation_result_unique_ptr_i8_array_ptr {
    __allocation_result_unique_ptr_i8_array_ptr::new(allocator_unique_ptr_i8_array::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f35e(
    __alloc: *mut allocator_unique_ptr_BaseSpace,
    __n: usize,
) -> __allocation_result_unique_ptr_BaseSpace_ptr {
    __allocation_result_unique_ptr_BaseSpace_ptr::new(allocator_unique_ptr_BaseSpace::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3cf9(__alloc: *mut allocator_8015, __n: usize) -> __allocation_result_bb5a {
    __allocation_result_bb5a::new(allocator_8015::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3a4b(
    __alloc: *mut allocator_unique_ptr_Node,
    __n: usize,
) -> __allocation_result_unique_ptr_Node_ptr {
    __allocation_result_unique_ptr_Node_ptr::new(allocator_unique_ptr_Node::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e09d(
    __alloc: *mut allocator_unique_ptr_IdleTask_ptr,
    __n: usize,
) -> __allocation_result_unique_ptr_IdleTask_ptr_ptr {
    __allocation_result_unique_ptr_IdleTask_ptr_ptr::new(allocator_unique_ptr_IdleTask_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4cba(
    __alloc: *mut allocator_unique_ptr_Task_ptr,
    __n: usize,
) -> __allocation_result_unique_ptr_Task_ptr_ptr {
    __allocation_result_unique_ptr_Task_ptr_ptr::new(allocator_unique_ptr_Task_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3bee(
    __alloc: *mut allocator_unique_ptr_Task,
    __n: usize,
) -> __allocation_result_unique_ptr_Task_ptr {
    __allocation_result_unique_ptr_Task_ptr::new(allocator_unique_ptr_Task::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6ccc_allocator_unique_ptr_ParallelItem_ref(
    __alloc: *mut allocator_unique_ptr_ParallelItem,
    __n: usize,
) -> __allocation_result_unique_ptr_ParallelItem_ptr {
    __allocation_result_unique_ptr_ParallelItem_ptr::new(allocator_unique_ptr_ParallelItem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6062(
    __alloc: *mut allocator_unique_ptr_TaskState,
    __n: usize,
) -> __allocation_result_unique_ptr_TaskState_ptr {
    __allocation_result_unique_ptr_TaskState_ptr::new(allocator_unique_ptr_TaskState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_52a3(
    __alloc: *mut allocator_unique_ptr_CpuProfile,
    __n: usize,
) -> __allocation_result_unique_ptr_CpuProfile_ptr {
    __allocation_result_unique_ptr_CpuProfile_ptr::new(allocator_unique_ptr_CpuProfile::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6974(
    __alloc: *mut allocator_unique_ptr_Evacuator,
    __n: usize,
) -> __allocation_result_unique_ptr_Evacuator_ptr {
    __allocation_result_unique_ptr_Evacuator_ptr::new(allocator_unique_ptr_Evacuator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3e7c(
    __alloc: *mut allocator_unique_ptr_HeapSnapshot,
    __n: usize,
) -> __allocation_result_unique_ptr_HeapSnapshot_ptr {
    __allocation_result_unique_ptr_HeapSnapshot_ptr::new(allocator_unique_ptr_HeapSnapshot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_24d2(
    __alloc: *mut allocator_unique_ptr_Scavenger,
    __n: usize,
) -> __allocation_result_unique_ptr_Scavenger_ptr {
    __allocation_result_unique_ptr_Scavenger_ptr::new(allocator_unique_ptr_Scavenger::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5bd9(
    __alloc: *mut allocator_unique_ptr_BlockVector,
    __n: usize,
) -> __allocation_result_unique_ptr_BlockVector_ptr {
    __allocation_result_unique_ptr_BlockVector_ptr::new(allocator_unique_ptr_BlockVector::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8185(__alloc: *mut allocator_9a7d, __n: usize) -> __allocation_result_132f {
    __allocation_result_132f::new(allocator_9a7d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f215(__alloc: *mut allocator_8103, __n: usize) -> __allocation_result_a390 {
    __allocation_result_a390::new(allocator_8103::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4c76(
    __alloc: *mut allocator_unique_ptr_UpdatingItem,
    __n: usize,
) -> __allocation_result_unique_ptr_UpdatingItem_ptr {
    __allocation_result_unique_ptr_UpdatingItem_ptr::new(allocator_unique_ptr_UpdatingItem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_69b4(
    __alloc: *mut allocator_unique_ptr_DelayedEventBase_ptr,
    __n: usize,
) -> __allocation_result_8732 {
    __allocation_result_8732::new(allocator_unique_ptr_DelayedEventBase_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dc5a(
    __alloc: *mut allocator_unique_ptr_QueueImpl,
    __n: usize,
) -> __allocation_result_unique_ptr_QueueImpl_ptr {
    __allocation_result_unique_ptr_QueueImpl_ptr::new(allocator_unique_ptr_QueueImpl::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bc96(
    __alloc: *mut allocator_unique_ptr_AsyncCompileJob,
    __n: usize,
) -> __allocation_result_unique_ptr_AsyncCompileJob_ptr {
    __allocation_result_unique_ptr_AsyncCompileJob_ptr::new(
        allocator_unique_ptr_AsyncCompileJob::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a7f3(__alloc: *mut allocator_2dfd, __n: usize) -> __allocation_result_fea2 {
    __allocation_result_fea2::new(allocator_2dfd::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_44de(
    __alloc: *mut allocator_unique_ptr_StackMemory,
    __n: usize,
) -> __allocation_result_unique_ptr_StackMemory_ptr {
    __allocation_result_unique_ptr_StackMemory_ptr::new(allocator_unique_ptr_StackMemory::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1a65(
    __alloc: *mut allocator_unique_ptr_WasmCode,
    __n: usize,
) -> __allocation_result_unique_ptr_WasmCode_ptr {
    __allocation_result_unique_ptr_WasmCode_ptr::new(allocator_unique_ptr_WasmCode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_46b1(
    __alloc: *mut allocator_unique_ptr_WorkerThread,
    __n: usize,
) -> __allocation_result_unique_ptr_WorkerThread_ptr {
    __allocation_result_unique_ptr_WorkerThread_ptr::new(allocator_unique_ptr_WorkerThread::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e658(
    __alloc: *mut allocator_unique_ptr_TraceBufferChunk,
    __n: usize,
) -> __allocation_result_unique_ptr_TraceBufferChunk_ptr {
    __allocation_result_unique_ptr_TraceBufferChunk_ptr::new(
        allocator_unique_ptr_TraceBufferChunk::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f798_allocator_unique_ptr_V8ConsoleMessage_ptr_ref(
    __alloc: *mut allocator_unique_ptr_V8ConsoleMessage_ptr,
    __n: usize,
) -> __allocation_result_f92e {
    __allocation_result_f92e::new(allocator_unique_ptr_V8ConsoleMessage_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_22cd(
    __alloc: *mut allocator_unique_ptr_V8DebuggerScript,
    __n: usize,
) -> __allocation_result_unique_ptr_V8DebuggerScript_ptr {
    __allocation_result_unique_ptr_V8DebuggerScript_ptr::new(
        allocator_unique_ptr_V8DebuggerScript::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7e4e(
    __alloc: *mut allocator_unique_ptr_Inspectable,
    __n: usize,
) -> __allocation_result_unique_ptr_Inspectable_ptr {
    __allocation_result_unique_ptr_Inspectable_ptr::new(allocator_unique_ptr_Inspectable::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f773(
    __alloc: *mut __Cr_allocator_unique_ptr_SearchMatch_33610,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_SearchMatch_ptr_d0516 {
    __Cr___allocation_result_unique_ptr_SearchMatch_ptr_d0516::new(
        __Cr_allocator_unique_ptr_SearchMatch_33610::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8aeb(
    __alloc: *mut allocator_unique_ptr_BreakLocation,
    __n: usize,
) -> __allocation_result_unique_ptr_BreakLocation_ptr {
    __allocation_result_unique_ptr_BreakLocation_ptr::new(
        allocator_unique_ptr_BreakLocation::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_264c(
    __alloc: *mut __Cr_allocator_unique_ptr_CallFrame_5d0d1,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_CallFrame_ptr_2ef9d {
    __Cr___allocation_result_unique_ptr_CallFrame_ptr_2ef9d::new(
        __Cr_allocator_unique_ptr_CallFrame_5d0d1::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_35a9(
    __alloc: *mut allocator_unique_ptr_DebugSymbols,
    __n: usize,
) -> __allocation_result_unique_ptr_DebugSymbols_ptr {
    __allocation_result_unique_ptr_DebugSymbols_ptr::new(allocator_unique_ptr_DebugSymbols::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4762(
    __alloc: *mut allocator_unique_ptr_Location,
    __n: usize,
) -> __allocation_result_unique_ptr_Location_ptr {
    __allocation_result_unique_ptr_Location_ptr::new(allocator_unique_ptr_Location::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4be4(
    __alloc: *mut allocator_unique_ptr_LocationRange,
    __n: usize,
) -> __allocation_result_unique_ptr_LocationRange_ptr {
    __allocation_result_unique_ptr_LocationRange_ptr::new(
        allocator_unique_ptr_LocationRange::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1099(
    __alloc: *mut allocator_unique_ptr_ResolvedBreakpoint,
    __n: usize,
) -> __allocation_result_c474 {
    __allocation_result_c474::new(allocator_unique_ptr_ResolvedBreakpoint::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9cbc(
    __alloc: *mut allocator_unique_ptr_Scope,
    __n: usize,
) -> __allocation_result_unique_ptr_Scope_ptr {
    __allocation_result_unique_ptr_Scope_ptr::new(allocator_unique_ptr_Scope::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4f1c(
    __alloc: *mut allocator_unique_ptr_ScriptPosition,
    __n: usize,
) -> __allocation_result_unique_ptr_ScriptPosition_ptr {
    __allocation_result_unique_ptr_ScriptPosition_ptr::new(
        allocator_unique_ptr_ScriptPosition::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c946(
    __alloc: *mut __Cr_allocator_unique_ptr_SearchMatch_4d78a,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_SearchMatch_ptr_dc28b {
    __Cr___allocation_result_unique_ptr_SearchMatch_ptr_dc28b::new(
        __Cr_allocator_unique_ptr_SearchMatch_4d78a::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3ca4(__alloc: *mut allocator_3177, __n: usize) -> __allocation_result_4065 {
    __allocation_result_4065::new(allocator_3177::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9d4a(__alloc: *mut allocator_1e5e, __n: usize) -> __allocation_result_afb7 {
    __allocation_result_afb7::new(allocator_1e5e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e533(__alloc: *mut allocator_9153, __n: usize) -> __allocation_result_1d92 {
    __allocation_result_1d92::new(allocator_9153::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8b25(
    __alloc: *mut allocator_unique_ptr_CoverageRange,
    __n: usize,
) -> __allocation_result_unique_ptr_CoverageRange_ptr {
    __allocation_result_unique_ptr_CoverageRange_ptr::new(
        allocator_unique_ptr_CoverageRange::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_674f(
    __alloc: *mut allocator_unique_ptr_FunctionCoverage,
    __n: usize,
) -> __allocation_result_unique_ptr_FunctionCoverage_ptr {
    __allocation_result_unique_ptr_FunctionCoverage_ptr::new(
        allocator_unique_ptr_FunctionCoverage::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f509(
    __alloc: *mut allocator_unique_ptr_PositionTickInfo,
    __n: usize,
) -> __allocation_result_unique_ptr_PositionTickInfo_ptr {
    __allocation_result_unique_ptr_PositionTickInfo_ptr::new(
        allocator_unique_ptr_PositionTickInfo::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_5838(
    __alloc: *mut allocator_unique_ptr_ProfileNode,
    __n: usize,
) -> __allocation_result_unique_ptr_ProfileNode_ptr {
    __allocation_result_unique_ptr_ProfileNode_ptr::new(allocator_unique_ptr_ProfileNode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_11c6(
    __alloc: *mut allocator_unique_ptr_ScriptCoverage,
    __n: usize,
) -> __allocation_result_unique_ptr_ScriptCoverage_ptr {
    __allocation_result_unique_ptr_ScriptCoverage_ptr::new(
        allocator_unique_ptr_ScriptCoverage::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_cea3(
    __alloc: *mut allocator_unique_ptr_CallArgument,
    __n: usize,
) -> __allocation_result_unique_ptr_CallArgument_ptr {
    __allocation_result_unique_ptr_CallArgument_ptr::new(allocator_unique_ptr_CallArgument::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2816(
    __alloc: *mut __Cr_allocator_unique_ptr_CallFrame_f9716,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_CallFrame_ptr_e3390 {
    __Cr___allocation_result_unique_ptr_CallFrame_ptr_e3390::new(
        __Cr_allocator_unique_ptr_CallFrame_f9716::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_4926(
    __alloc: *mut allocator_unique_ptr_EntryPreview,
    __n: usize,
) -> __allocation_result_unique_ptr_EntryPreview_ptr {
    __allocation_result_unique_ptr_EntryPreview_ptr::new(allocator_unique_ptr_EntryPreview::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7c13(__alloc: *mut allocator_c117, __n: usize) -> __allocation_result_37cc {
    __allocation_result_37cc::new(allocator_c117::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_071a(__alloc: *mut allocator_f636, __n: usize) -> __allocation_result_1558 {
    __allocation_result_1558::new(allocator_f636::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6311(
    __alloc: *mut allocator_unique_ptr_PropertyDescriptor,
    __n: usize,
) -> __allocation_result_5c96 {
    __allocation_result_5c96::new(allocator_unique_ptr_PropertyDescriptor::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d173(
    __alloc: *mut allocator_unique_ptr_PropertyPreview,
    __n: usize,
) -> __allocation_result_unique_ptr_PropertyPreview_ptr {
    __allocation_result_unique_ptr_PropertyPreview_ptr::new(
        allocator_unique_ptr_PropertyPreview::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7b48(
    __alloc: *mut allocator_unique_ptr_RemoteObject,
    __n: usize,
) -> __allocation_result_unique_ptr_RemoteObject_ptr {
    __allocation_result_unique_ptr_RemoteObject_ptr::new(allocator_unique_ptr_RemoteObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_64b1(
    __alloc: *mut __Cr_allocator_unique_ptr_Domain_955a0,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_Domain_ptr_2ffd8 {
    __Cr___allocation_result_unique_ptr_Domain_ptr_2ffd8::new(
        __Cr_allocator_unique_ptr_Domain_955a0::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a19c(
    __alloc: *mut __Cr_allocator_unique_ptr_Domain_d0fea,
    __n: usize,
) -> __Cr___allocation_result_unique_ptr_Domain_ptr_21446 {
    __Cr___allocation_result_unique_ptr_Domain_ptr_21446::new(
        __Cr_allocator_unique_ptr_Domain_d0fea::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9c70(
    __alloc: *mut allocator_unique_ptr_Value,
    __n: usize,
) -> __allocation_result_unique_ptr_Value_ptr {
    __allocation_result_unique_ptr_Value_ptr::new(allocator_unique_ptr_Value::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2498(__alloc: *mut allocator_5d48, __n: usize) -> __allocation_result_fd90 {
    __allocation_result_fd90::new(allocator_5d48::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_74d6(__alloc: *mut allocator_d52f, __n: usize) -> __allocation_result_b396 {
    __allocation_result_b396::new(allocator_d52f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5b61(
    __alloc: *mut allocator_vector_u8,
    __n: usize,
) -> __allocation_result_vector_u8_ptr {
    __allocation_result_vector_u8_ptr::new(allocator_vector_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8ca5(
    __alloc: *mut allocator_vector_u16,
    __n: usize,
) -> __allocation_result_vector_u16_ptr {
    __allocation_result_vector_u16_ptr::new(allocator_vector_u16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5ce2(
    __alloc: *mut allocator_vector_Part,
    __n: usize,
) -> __allocation_result_vector_Part_ptr {
    __allocation_result_vector_Part_ptr::new(allocator_vector_Part::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1c83(
    __alloc: *mut allocator_vector_Node_ptr,
    __n: usize,
) -> __allocation_result_vector_Node_ptr_ptr {
    __allocation_result_vector_Node_ptr_ptr::new(allocator_vector_Node_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9267(
    __alloc: *mut allocator_vector_DeserializationUnit_ptr,
    __n: usize,
) -> __allocation_result_f6ec {
    __allocation_result_f6ec::new(allocator_vector_DeserializationUnit_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cc38(
    __alloc: *mut allocator_vector_ValueType,
    __n: usize,
) -> __allocation_result_vector_ValueType_ptr {
    __allocation_result_vector_ValueType_ptr::new(allocator_vector_ValueType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4080(
    __alloc: *mut allocator_weak_ptr_NativeModule,
    __n: usize,
) -> __allocation_result_weak_ptr_NativeModule_ptr {
    __allocation_result_weak_ptr_NativeModule_ptr::new(allocator_weak_ptr_NativeModule::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_u8_f336(
    __alloc: *mut allocator_u8,
    __n: usize,
) -> __allocation_result_u8_ptr {
    __allocation_result_u8_ptr::new(allocator_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_u32_1059(
    __alloc: *mut allocator_u32,
    __n: usize,
) -> __allocation_result_u32_ptr {
    __allocation_result_u32_ptr::new(allocator_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b9dd(
    __alloc: *mut allocator_usize_ptr,
    __n: usize,
) -> __allocation_result_usize_ptr_ptr {
    __allocation_result_usize_ptr_ptr::new(allocator_usize_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_u16_5d68(
    __alloc: *mut __Cr_allocator_u16_52d2b,
    __n: usize,
) -> __Cr___allocation_result_u16_ptr_ba530 {
    __Cr___allocation_result_u16_ptr_ba530::new(__Cr_allocator_u16_52d2b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_202b(
    __alloc: *mut allocator_Allocation,
    __n: usize,
) -> __allocation_result_Allocation_ptr {
    __allocation_result_Allocation_ptr::new(allocator_Allocation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c357(
    __alloc: *mut __Cr_allocator_Node_ptr_1afdd,
    __n: usize,
) -> __Cr___allocation_result_Node_ptr_ptr_b1926 {
    __Cr___allocation_result_Node_ptr_ptr_b1926::new(__Cr_allocator_Node_ptr_1afdd::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Sample_c672(
    __alloc: *mut allocator_Sample,
    __n: usize,
) -> __allocation_result_Sample_ptr {
    __allocation_result_Sample_ptr::new(allocator_Sample::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fd00(
    __alloc: *mut allocator_CompiledWasmModule,
    __n: usize,
) -> __allocation_result_CompiledWasmModule_ptr {
    __allocation_result_CompiledWasmModule_ptr::new(allocator_CompiledWasmModule::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a45f(
    __alloc: *mut allocator_CpuProfileDeoptFrame,
    __n: usize,
) -> __allocation_result_CpuProfileDeoptFrame_ptr {
    __allocation_result_CpuProfileDeoptFrame_ptr::new(allocator_CpuProfileDeoptFrame::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_360c(
    __alloc: *mut allocator_CpuProfileDeoptInfo,
    __n: usize,
) -> __allocation_result_CpuProfileDeoptInfo_ptr {
    __allocation_result_CpuProfileDeoptInfo_ptr::new(allocator_CpuProfileDeoptInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1fb9(
    __alloc: *mut allocator_LineTick,
    __n: usize,
) -> __allocation_result_LineTick_ptr {
    __allocation_result_LineTick_ptr::new(allocator_LineTick::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c8d6(
    __alloc: *mut allocator_Global_ArrayBuffer,
    __n: usize,
) -> __allocation_result_Global_ArrayBuffer_ptr {
    __allocation_result_Global_ArrayBuffer_ptr::new(allocator_Global_ArrayBuffer::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d378(
    __alloc: *mut allocator_Global_Object,
    __n: usize,
) -> __allocation_result_Global_Object_ptr {
    __allocation_result_Global_Object_ptr::new(allocator_Global_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9480(
    __alloc: *mut allocator_Global_String_,
    __n: usize,
) -> __allocation_result_Global_String__ptr {
    __allocation_result_Global_String__ptr::new(allocator_Global_String_::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c09b(
    __alloc: *mut allocator_Global_Script,
    __n: usize,
) -> __allocation_result_Global_Script_ptr {
    __allocation_result_Global_Script_ptr::new(allocator_Global_Script::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6dcd(
    __alloc: *mut allocator_HeapStatsUpdate,
    __n: usize,
) -> __allocation_result_HeapStatsUpdate_ptr {
    __allocation_result_HeapStatsUpdate_ptr::new(allocator_HeapStatsUpdate::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_476f(
    __alloc: *mut allocator_line_info_t,
    __n: usize,
) -> __allocation_result_line_info_t_ptr {
    __allocation_result_line_info_t_ptr::new(allocator_line_info_t::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2e88(
    __alloc: *mut allocator_Local_Value,
    __n: usize,
) -> __allocation_result_Local_Value_ptr {
    __allocation_result_Local_Value_ptr::new(allocator_Local_Value::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3a29(
    __alloc: *mut allocator_MemoryRange,
    __n: usize,
) -> __allocation_result_MemoryRange_ptr {
    __allocation_result_MemoryRange_ptr::new(allocator_MemoryRange::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_8e83(
    __alloc: *mut __Cr_allocator_Chunk_3b87f,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_0974d {
    __Cr___allocation_result_Chunk_ptr_0974d::new(__Cr_allocator_Chunk_3b87f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2b98(
    __alloc: *mut allocator_StartupData,
    __n: usize,
) -> __allocation_result_StartupData_ptr {
    __allocation_result_StartupData_ptr::new(allocator_StartupData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe4e(
    __alloc: *mut allocator_AddressRegion,
    __n: usize,
) -> __allocation_result_AddressRegion_ptr {
    __allocation_result_AddressRegion_ptr::new(allocator_AddressRegion::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_16d6(__alloc: *mut allocator_f53f, __n: usize) -> __allocation_result_4056 {
    __allocation_result_4056::new(allocator_f53f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_66f5(
    __alloc: *mut allocator_SmallVector_OpIndex_2,
    __n: usize,
) -> __allocation_result_SmallVector_OpIndex_2_ptr {
    __allocation_result_SmallVector_OpIndex_2_ptr::new(allocator_SmallVector_OpIndex_2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_378b(
    __alloc: *mut allocator_JSDispatchHandle,
    __n: usize,
) -> __allocation_result_JSDispatchHandle_ptr {
    __allocation_result_JSDispatchHandle_ptr::new(allocator_JSDispatchHandle::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5c91(
    __alloc: *mut allocator_UniqueArray_i8,
    __n: usize,
) -> __allocation_result_UniqueArray_i8_ptr {
    __allocation_result_UniqueArray_i8_ptr::new(allocator_UniqueArray_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d147(
    __alloc: *mut allocator_Vector_const_i8,
    __n: usize,
) -> __allocation_result_Vector_const_i8_ptr {
    __allocation_result_Vector_const_i8_ptr::new(allocator_Vector_const_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_467e(
    __alloc: *mut __Cr_allocator_BreakLocation_33438,
    __n: usize,
) -> __Cr___allocation_result_BreakLocation_ptr_11591 {
    __Cr___allocation_result_BreakLocation_ptr_11591::new(
        __Cr_allocator_BreakLocation_33438::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ae67(
    __alloc: *mut allocator_DebugSymbols,
    __n: usize,
) -> __allocation_result_DebugSymbols_ptr {
    __allocation_result_DebugSymbols_ptr::new(allocator_DebugSymbols::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4708(
    __alloc: *mut allocator_ParallelItem_ptr,
    __n: usize,
) -> __allocation_result_ParallelItem_ptr_ptr {
    __allocation_result_ParallelItem_ptr_ptr::new(allocator_ParallelItem_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Part_d1f4(
    __alloc: *mut allocator_Part,
    __n: usize,
) -> __allocation_result_Part_ptr {
    __allocation_result_Part_ptr::new(allocator_Part::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e929(
    __alloc: *mut allocator_PatternData,
    __n: usize,
) -> __allocation_result_PatternData_ptr {
    __allocation_result_PatternData_ptr::new(allocator_PatternData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d7e2(
    __alloc: *mut allocator_PatternItem,
    __n: usize,
) -> __allocation_result_PatternItem_ptr {
    __allocation_result_PatternItem_ptr::new(allocator_PatternItem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6507(
    __alloc: *mut allocator_PatternMap,
    __n: usize,
) -> __allocation_result_PatternMap_ptr {
    __allocation_result_PatternMap_ptr::new(allocator_PatternMap::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ff23(
    __alloc: *mut allocator_SharedFunctionInfoAndCount,
    __n: usize,
) -> __allocation_result_SharedFunctionInfoAndCount_ptr {
    __allocation_result_SharedFunctionInfoAndCount_ptr::new(
        allocator_SharedFunctionInfoAndCount::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f607(
    __alloc: *mut allocator_AllocationObserverCounter,
    __n: usize,
) -> __allocation_result_AllocationObserverCounter_ptr {
    __allocation_result_AllocationObserverCounter_ptr::new(
        allocator_AllocationObserverCounter::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c26f(
    __alloc: *mut allocator_AllocationTraceNode_ptr,
    __n: usize,
) -> __allocation_result_AllocationTraceNode_ptr_ptr {
    __allocation_result_AllocationTraceNode_ptr_ptr::new(allocator_AllocationTraceNode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a0e0(
    __alloc: *mut allocator_FunctionInfo_ptr,
    __n: usize,
) -> __allocation_result_FunctionInfo_ptr_ptr {
    __allocation_result_FunctionInfo_ptr_ptr::new(allocator_FunctionInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_80c6(
    __alloc: *mut allocator_NewCompiledDataForCachedSfi,
    __n: usize,
) -> __allocation_result_NewCompiledDataForCachedSfi_ptr {
    __allocation_result_NewCompiledDataForCachedSfi_ptr::new(
        allocator_NewCompiledDataForCachedSfi::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_b294(
    __alloc: *mut __Cr_allocator_BreakLocation_c2df6,
    __n: usize,
) -> __Cr___allocation_result_BreakLocation_ptr_06b44 {
    __Cr___allocation_result_BreakLocation_ptr_06b44::new(
        __Cr_allocator_BreakLocation_c2df6::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_36f1(__alloc: *mut allocator_Builtin, __n: usize) -> __allocation_result_Builtin_ptr {
    __allocation_result_Builtin_ptr::new(allocator_Builtin::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c70f(
    __alloc: *mut allocator_BuiltinDensitySlot,
    __n: usize,
) -> __allocation_result_BuiltinDensitySlot_ptr {
    __allocation_result_BuiltinDensitySlot_ptr::new(allocator_BuiltinDensitySlot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_0f46(
    __alloc: *mut __Cr_allocator_Chunk_8f89b,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_d0ffc {
    __Cr___allocation_result_Chunk_ptr_d0ffc::new(__Cr_allocator_Chunk_8f89b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_fc68(
    __alloc: *mut __Cr_allocator_Chunk_35e99,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_b7b84 {
    __Cr___allocation_result_Chunk_ptr_b7b84::new(__Cr_allocator_Chunk_35e99::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_525a(
    __alloc: *mut allocator_Cluster_ptr,
    __n: usize,
) -> __allocation_result_Cluster_ptr_ptr {
    __allocation_result_Cluster_ptr_ptr::new(allocator_Cluster_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d67c(
    __alloc: *mut allocator_CodeCommentEntry,
    __n: usize,
) -> __allocation_result_CodeCommentEntry_ptr {
    __allocation_result_CodeCommentEntry_ptr::new(allocator_CodeCommentEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4722(
    __alloc: *mut allocator_CodeEntry_ptr,
    __n: usize,
) -> __allocation_result_CodeEntry_ptr_ptr {
    __allocation_result_CodeEntry_ptr_ptr::new(allocator_CodeEntry_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ff15(
    __alloc: *mut allocator_CodeEntryAndPosition,
    __n: usize,
) -> __allocation_result_CodeEntryAndPosition_ptr {
    __allocation_result_CodeEntryAndPosition_ptr::new(allocator_CodeEntryAndPosition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b69b(
    __alloc: *mut allocator_ContextWorklistPair,
    __n: usize,
) -> __allocation_result_ContextWorklistPair_ptr {
    __allocation_result_ContextWorklistPair_ptr::new(allocator_ContextWorklistPair::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bd13(
    __alloc: *mut allocator_CoverageBlock,
    __n: usize,
) -> __allocation_result_CoverageBlock_ptr {
    __allocation_result_CoverageBlock_ptr::new(allocator_CoverageBlock::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6689(
    __alloc: *mut allocator_CoverageFunction,
    __n: usize,
) -> __allocation_result_CoverageFunction_ptr {
    __allocation_result_CoverageFunction_ptr::new(allocator_CoverageFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2113(
    __alloc: *mut allocator_CoverageScript,
    __n: usize,
) -> __allocation_result_CoverageScript_ptr {
    __allocation_result_CoverageScript_ptr::new(allocator_CoverageScript::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_557d(
    __alloc: *mut allocator_SampleInfo_ptr,
    __n: usize,
) -> __allocation_result_SampleInfo_ptr_ptr {
    __allocation_result_SampleInfo_ptr_ptr::new(allocator_SampleInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d345(
    __alloc: *mut allocator_ContextChainElement,
    __n: usize,
) -> __allocation_result_ContextChainElement_ptr {
    __allocation_result_ContextChainElement_ptr::new(allocator_ContextChainElement::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9e57(
    __alloc: *mut allocator_DeferredFinalizationJobData,
    __n: usize,
) -> __allocation_result_DeferredFinalizationJobData_ptr {
    __allocation_result_DeferredFinalizationJobData_ptr::new(
        allocator_DeferredFinalizationJobData::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2b81(
    __alloc: *mut allocator_DeoptimizationLiteral,
    __n: usize,
) -> __allocation_result_DeoptimizationLiteral_ptr {
    __allocation_result_DeoptimizationLiteral_ptr::new(allocator_DeoptimizationLiteral::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e6dd(
    __alloc: *mut allocator_ValueToMaterialize,
    __n: usize,
) -> __allocation_result_ValueToMaterialize_ptr {
    __allocation_result_ValueToMaterialize_ptr::new(allocator_ValueToMaterialize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1e55(
    __alloc: *mut __Cr_allocator_UnresolvedForwardRef_700a2,
    __n: usize,
) -> __Cr___allocation_result_UnresolvedForwardRef_ptr_44fad {
    __Cr___allocation_result_UnresolvedForwardRef_ptr_44fad::new(
        __Cr_allocator_UnresolvedForwardRef_700a2::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6e4a(
    __alloc: *mut __Cr_allocator_UnresolvedForwardRef_e51f5,
    __n: usize,
) -> __Cr___allocation_result_UnresolvedForwardRef_ptr_93e86 {
    __Cr___allocation_result_UnresolvedForwardRef_ptr_93e86::new(
        __Cr_allocator_UnresolvedForwardRef_e51f5::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ab81(__alloc: *mut allocator_20af, __n: usize) -> __allocation_result_6669 {
    __allocation_result_6669::new(allocator_20af::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ba27(__alloc: *mut allocator_9d6e, __n: usize) -> __allocation_result_e3ec {
    __allocation_result_e3ec::new(allocator_9d6e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6c2e(
    __alloc: *mut allocator_DirectHandleUnchecked_BigInt,
    __n: usize,
) -> __allocation_result_DirectHandleUnchecked_BigInt_ptr {
    __allocation_result_DirectHandleUnchecked_BigInt_ptr::new(
        allocator_DirectHandleUnchecked_BigInt::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3b82(__alloc: *mut allocator_788d, __n: usize) -> __allocation_result_9e66 {
    __allocation_result_9e66::new(allocator_788d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5547(__alloc: *mut allocator_92dc, __n: usize) -> __allocation_result_05d7 {
    __allocation_result_05d7::new(allocator_92dc::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2a44(__alloc: *mut allocator_2eef, __n: usize) -> __allocation_result_78f1 {
    __allocation_result_78f1::new(allocator_2eef::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ebd1(__alloc: *mut allocator_0d07, __n: usize) -> __allocation_result_943b {
    __allocation_result_943b::new(allocator_0d07::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f165(
    __alloc: *mut allocator_DirectHandleUnchecked_HeapObject,
    __n: usize,
) -> __allocation_result_1723 {
    __allocation_result_1723::new(allocator_DirectHandleUnchecked_HeapObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0511(__alloc: *mut allocator_7b3a, __n: usize) -> __allocation_result_ea42 {
    __allocation_result_ea42::new(allocator_7b3a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e507(__alloc: *mut allocator_0743, __n: usize) -> __allocation_result_6df5 {
    __allocation_result_6df5::new(allocator_0743::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_20fc(__alloc: *mut allocator_f3a6, __n: usize) -> __allocation_result_a99e {
    __allocation_result_a99e::new(allocator_f3a6::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c165(__alloc: *mut allocator_69af, __n: usize) -> __allocation_result_f8c2 {
    __allocation_result_f8c2::new(allocator_69af::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8707(
    __alloc: *mut allocator_DirectHandleUnchecked_JSPromise,
    __n: usize,
) -> __allocation_result_6a81 {
    __allocation_result_6a81::new(allocator_DirectHandleUnchecked_JSPromise::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9622(
    __alloc: *mut allocator_DirectHandleUnchecked_JSReceiver,
    __n: usize,
) -> __allocation_result_ce8b {
    __allocation_result_ce8b::new(allocator_DirectHandleUnchecked_JSReceiver::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0d16(
    __alloc: *mut allocator_DirectHandleUnchecked_Map,
    __n: usize,
) -> __allocation_result_DirectHandleUnchecked_Map_ptr {
    __allocation_result_DirectHandleUnchecked_Map_ptr::new(
        allocator_DirectHandleUnchecked_Map::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_42b4(
    __alloc: *mut allocator_DirectHandleUnchecked_Object,
    __n: usize,
) -> __allocation_result_DirectHandleUnchecked_Object_ptr {
    __allocation_result_DirectHandleUnchecked_Object_ptr::new(
        allocator_DirectHandleUnchecked_Object::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_5948(
    __alloc: *mut allocator_DirectHandleUnchecked_Script,
    __n: usize,
) -> __allocation_result_DirectHandleUnchecked_Script_ptr {
    __allocation_result_DirectHandleUnchecked_Script_ptr::new(
        allocator_DirectHandleUnchecked_Script::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c7a5(__alloc: *mut allocator_146d, __n: usize) -> __allocation_result_64cc {
    __allocation_result_64cc::new(allocator_146d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_541b(
    __alloc: *mut allocator_DirectHandleUnchecked_String_,
    __n: usize,
) -> __allocation_result_2ba8 {
    __allocation_result_2ba8::new(allocator_DirectHandleUnchecked_String_::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c2d2(__alloc: *mut allocator_33a1, __n: usize) -> __allocation_result_a037 {
    __allocation_result_a037::new(allocator_33a1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_963a(__alloc: *mut allocator_e3ab, __n: usize) -> __allocation_result_192c {
    __allocation_result_192c::new(allocator_e3ab::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c509(
    __alloc: *mut allocator_ElementsKind,
    __n: usize,
) -> __allocation_result_ElementsKind_ptr {
    __allocation_result_ElementsKind_ptr::new(allocator_ElementsKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5ca5(
    __alloc: *mut allocator_BuiltinLookupEntry,
    __n: usize,
) -> __allocation_result_BuiltinLookupEntry_ptr {
    __allocation_result_BuiltinLookupEntry_ptr::new(allocator_BuiltinLookupEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5342(
    __alloc: *mut allocator_LayoutDescription,
    __n: usize,
) -> __allocation_result_LayoutDescription_ptr {
    __allocation_result_LayoutDescription_ptr::new(allocator_LayoutDescription::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Edge_5668(
    __alloc: *mut __Cr_allocator_Edge_78ffc,
    __n: usize,
) -> __Cr___allocation_result_Edge_ptr_2bca3 {
    __Cr___allocation_result_Edge_ptr_2bca3::new(__Cr_allocator_Edge_78ffc::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b12f(
    __alloc: *mut allocator_EntrySourceLocation,
    __n: usize,
) -> __allocation_result_EntrySourceLocation_ptr {
    __allocation_result_EntrySourceLocation_ptr::new(allocator_EntrySourceLocation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b2ff(
    __alloc: *mut allocator_ExternalPointerSlot,
    __n: usize,
) -> __allocation_result_ExternalPointerSlot_ptr {
    __allocation_result_ExternalPointerSlot_ptr::new(allocator_ExternalPointerSlot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e1bc(__alloc: *mut allocator_49c8, __n: usize) -> __allocation_result_ed95 {
    __allocation_result_ed95::new(allocator_49c8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a5de(
    __alloc: *mut allocator_Flag_ptr,
    __n: usize,
) -> __allocation_result_Flag_ptr_ptr {
    __allocation_result_Flag_ptr_ptr::new(allocator_Flag_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Flag_ef70(
    __alloc: *mut allocator_Flag,
    __n: usize,
) -> __allocation_result_Flag_ptr {
    __allocation_result_Flag_ptr::new(allocator_Flag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0402(
    __alloc: *mut allocator_FunctionLiteral_ptr,
    __n: usize,
) -> __allocation_result_FunctionLiteral_ptr_ptr {
    __allocation_result_FunctionLiteral_ptr_ptr::new(allocator_FunctionLiteral_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b0d6(
    __alloc: *mut __Cr_allocator_CallbackData_b32e3,
    __n: usize,
) -> __Cr___allocation_result_CallbackData_ptr_4f477 {
    __Cr___allocation_result_CallbackData_ptr_4f477::new(__Cr_allocator_CallbackData_b32e3::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f2cd(
    __alloc: *mut __Cr_allocator_CallbackData_92c6a,
    __n: usize,
) -> __Cr___allocation_result_CallbackData_ptr_f2434 {
    __Cr___allocation_result_CallbackData_ptr_f2434::new(__Cr_allocator_CallbackData_92c6a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7033(
    __alloc: *mut __Cr_allocator_Node_ptr_b265c,
    __n: usize,
) -> __Cr___allocation_result_Node_ptr_ptr_4de47 {
    __Cr___allocation_result_Node_ptr_ptr_4de47::new(__Cr_allocator_Node_ptr_b265c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe2c(
    __alloc: *mut allocator_PendingPhantomCallback,
    __n: usize,
) -> __allocation_result_PendingPhantomCallback_ptr {
    __allocation_result_PendingPhantomCallback_ptr::new(allocator_PendingPhantomCallback::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bd17(
    __alloc: *mut allocator_Handle_BytecodeArray,
    __n: usize,
) -> __allocation_result_Handle_BytecodeArray_ptr {
    __allocation_result_Handle_BytecodeArray_ptr::new(allocator_Handle_BytecodeArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c82c(
    __alloc: *mut allocator_Handle_Code,
    __n: usize,
) -> __allocation_result_Handle_Code_ptr {
    __allocation_result_Handle_Code_ptr::new(allocator_Handle_Code::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8bb7(
    __alloc: *mut allocator_Handle_HeapObject,
    __n: usize,
) -> __allocation_result_Handle_HeapObject_ptr {
    __allocation_result_Handle_HeapObject_ptr::new(allocator_Handle_HeapObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0e7a(
    __alloc: *mut allocator_Handle_JSFunction,
    __n: usize,
) -> __allocation_result_Handle_JSFunction_ptr {
    __allocation_result_Handle_JSFunction_ptr::new(allocator_Handle_JSFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0391(
    __alloc: *mut allocator_Handle_JSObject,
    __n: usize,
) -> __allocation_result_Handle_JSObject_ptr {
    __allocation_result_Handle_JSObject_ptr::new(allocator_Handle_JSObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_554e(
    __alloc: *mut allocator_Handle_JSTypedArray,
    __n: usize,
) -> __allocation_result_Handle_JSTypedArray_ptr {
    __allocation_result_Handle_JSTypedArray_ptr::new(allocator_Handle_JSTypedArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6c56(
    __alloc: *mut allocator_Handle_NativeContext,
    __n: usize,
) -> __allocation_result_Handle_NativeContext_ptr {
    __allocation_result_Handle_NativeContext_ptr::new(allocator_Handle_NativeContext::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cd10(
    __alloc: *mut allocator_Handle_Object,
    __n: usize,
) -> __allocation_result_Handle_Object_ptr {
    __allocation_result_Handle_Object_ptr::new(allocator_Handle_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9deb(
    __alloc: *mut allocator_Handle_PrototypeInfo,
    __n: usize,
) -> __allocation_result_Handle_PrototypeInfo_ptr {
    __allocation_result_Handle_PrototypeInfo_ptr::new(allocator_Handle_PrototypeInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c39a(
    __alloc: *mut allocator_Handle_ScopeInfo,
    __n: usize,
) -> __allocation_result_Handle_ScopeInfo_ptr {
    __allocation_result_Handle_ScopeInfo_ptr::new(allocator_Handle_ScopeInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4366(
    __alloc: *mut allocator_Handle_Script,
    __n: usize,
) -> __allocation_result_Handle_Script_ptr {
    __allocation_result_Handle_Script_ptr::new(allocator_Handle_Script::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_339c(
    __alloc: *mut allocator_Handle_SharedFunctionInfo,
    __n: usize,
) -> __allocation_result_Handle_SharedFunctionInfo_ptr {
    __allocation_result_Handle_SharedFunctionInfo_ptr::new(
        allocator_Handle_SharedFunctionInfo::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_92d9(__alloc: *mut allocator_b6a8, __n: usize) -> __allocation_result_d4f4 {
    __allocation_result_d4f4::new(allocator_b6a8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_04df(
    __alloc: *mut allocator_HeapEntry_ptr,
    __n: usize,
) -> __allocation_result_HeapEntry_ptr_ptr {
    __allocation_result_HeapEntry_ptr_ptr::new(allocator_HeapEntry_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ecba(
    __alloc: *mut allocator_HeapGraphEdge_ptr,
    __n: usize,
) -> __allocation_result_HeapGraphEdge_ptr_ptr {
    __allocation_result_HeapGraphEdge_ptr_ptr::new(allocator_HeapGraphEdge_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f155(
    __alloc: *mut allocator_HeapObjectAllocationTracker_ptr,
    __n: usize,
) -> __allocation_result_34d9 {
    __allocation_result_34d9::new(allocator_HeapObjectAllocationTracker_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_40f5(
    __alloc: *mut allocator_EntryInfo,
    __n: usize,
) -> __allocation_result_EntryInfo_ptr {
    __allocation_result_EntryInfo_ptr::new(allocator_EntryInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b97c(
    __alloc: *mut allocator_TimeInterval,
    __n: usize,
) -> __allocation_result_TimeInterval_ptr {
    __allocation_result_TimeInterval_ptr::new(allocator_TimeInterval::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_ICInfo_e24a(
    __alloc: *mut allocator_ICInfo,
    __n: usize,
) -> __allocation_result_ICInfo_ptr {
    __allocation_result_ICInfo_ptr::new(allocator_ICInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_aa58(
    __alloc: *mut allocator_IsCompiledScope,
    __n: usize,
) -> __allocation_result_IsCompiledScope_ptr {
    __allocation_result_IsCompiledScope_ptr::new(allocator_IsCompiledScope::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_94bc(
    __alloc: *mut allocator_Isolate_ptr,
    __n: usize,
) -> __allocation_result_Isolate_ptr_ptr {
    __allocation_result_Isolate_ptr_ptr::new(allocator_Isolate_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8943(
    __alloc: *mut __Cr_allocator_JsonContinuation_113fc,
    __n: usize,
) -> __Cr___allocation_result_JsonContinuation_ptr_197ca {
    __Cr___allocation_result_JsonContinuation_ptr_197ca::new(
        __Cr_allocator_JsonContinuation_113fc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_bbca(
    __alloc: *mut __Cr_allocator_JsonContinuation_82d90,
    __n: usize,
) -> __Cr___allocation_result_JsonContinuation_ptr_c27aa {
    __Cr___allocation_result_JsonContinuation_ptr_c27aa::new(
        __Cr_allocator_JsonContinuation_82d90::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_216b(
    __alloc: *mut allocator_JumpInfo,
    __n: usize,
) -> __allocation_result_JumpInfo_ptr {
    __allocation_result_JumpInfo_ptr::new(allocator_JumpInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3381(
    __alloc: *mut allocator_JumpTableInfoEntry,
    __n: usize,
) -> __allocation_result_JumpTableInfoEntry_ptr {
    __allocation_result_JumpTableInfoEntry_ptr::new(allocator_JumpTableInfoEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5739(
    __alloc: *mut allocator_LargePage_ptr,
    __n: usize,
) -> __allocation_result_LargePage_ptr_ptr {
    __allocation_result_LargePage_ptr_ptr::new(allocator_LargePage_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3058(__alloc: *mut allocator_Job_ptr, __n: usize) -> __allocation_result_Job_ptr_ptr {
    __allocation_result_Job_ptr_ptr::new(allocator_Job_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6204(
    __alloc: *mut allocator_LocalUnchecked_Array,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Array_ptr {
    __allocation_result_LocalUnchecked_Array_ptr::new(allocator_LocalUnchecked_Array::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_41b7(
    __alloc: *mut allocator_LocalUnchecked_Context,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Context_ptr {
    __allocation_result_LocalUnchecked_Context_ptr::new(allocator_LocalUnchecked_Context::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_81e6(
    __alloc: *mut allocator_LocalUnchecked_Message,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Message_ptr {
    __allocation_result_LocalUnchecked_Message_ptr::new(allocator_LocalUnchecked_Message::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4236(
    __alloc: *mut allocator_LocalUnchecked_Module,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Module_ptr {
    __allocation_result_LocalUnchecked_Module_ptr::new(allocator_LocalUnchecked_Module::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_69bd(
    __alloc: *mut allocator_LocalUnchecked_Name,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Name_ptr {
    __allocation_result_LocalUnchecked_Name_ptr::new(allocator_LocalUnchecked_Name::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_061d(
    __alloc: *mut allocator_LocalUnchecked_Value,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Value_ptr {
    __allocation_result_LocalUnchecked_Value_ptr::new(allocator_LocalUnchecked_Value::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d9bd(
    __alloc: *mut allocator_LogEventListener_ptr,
    __n: usize,
) -> __allocation_result_LogEventListener_ptr_ptr {
    __allocation_result_LogEventListener_ptr_ptr::new(allocator_LogEventListener_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4d24(
    __alloc: *mut allocator_MachineRepresentation,
    __n: usize,
) -> __allocation_result_MachineRepresentation_ptr {
    __allocation_result_MachineRepresentation_ptr::new(allocator_MachineRepresentation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c200(
    __alloc: *mut allocator_MachineType,
    __n: usize,
) -> __allocation_result_MachineType_ptr {
    __allocation_result_MachineType_ptr::new(allocator_MachineType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8595(
    __alloc: *mut allocator_PooledVirtualMemory,
    __n: usize,
) -> __allocation_result_PooledVirtualMemory_ptr {
    __allocation_result_PooledVirtualMemory_ptr::new(allocator_PooledVirtualMemory::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_08eb(
    __alloc: *mut allocator_MigrationObserver_ptr,
    __n: usize,
) -> __allocation_result_MigrationObserver_ptr_ptr {
    __allocation_result_MigrationObserver_ptr_ptr::new(allocator_MigrationObserver_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3a4d(
    __alloc: *mut allocator_MutablePage_ptr,
    __n: usize,
) -> __allocation_result_MutablePage_ptr_ptr {
    __allocation_result_MutablePage_ptr_ptr::new(allocator_MutablePage_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_da15(
    __alloc: *mut __Cr_allocator_NormalPage_ptr_7e188,
    __n: usize,
) -> __Cr___allocation_result_NormalPage_ptr_ptr_9739c {
    __Cr___allocation_result_NormalPage_ptr_ptr_9739c::new(
        __Cr_allocator_NormalPage_ptr_7e188::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_b8b4(
    __alloc: *mut allocator_NumberFormatSpan,
    __n: usize,
) -> __allocation_result_NumberFormatSpan_ptr {
    __allocation_result_NumberFormatSpan_ptr::new(allocator_NumberFormatSpan::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b279(
    __alloc: *mut allocator_ObjectData,
    __n: usize,
) -> __allocation_result_ObjectData_ptr {
    __allocation_result_ObjectData_ptr::new(allocator_ObjectData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b96d(
    __alloc: *mut allocator_InlinedFunctionHolder,
    __n: usize,
) -> __allocation_result_InlinedFunctionHolder_ptr {
    __allocation_result_InlinedFunctionHolder_ptr::new(allocator_InlinedFunctionHolder::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cd6d(
    __alloc: *mut __Cr_allocator_Declaration_7de0e,
    __n: usize,
) -> __Cr___allocation_result_Declaration_ptr_364b3 {
    __Cr___allocation_result_Declaration_ptr_364b3::new(__Cr_allocator_Declaration_7de0e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a9f8(
    __alloc: *mut __Cr_allocator_Declaration_6afc9,
    __n: usize,
) -> __Cr___allocation_result_Declaration_ptr_fbe94 {
    __Cr___allocation_result_Declaration_ptr_fbe94::new(__Cr_allocator_Declaration_6afc9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d3a7(
    __alloc: *mut allocator_PerClientSafepointData,
    __n: usize,
) -> __allocation_result_PerClientSafepointData_ptr {
    __allocation_result_PerClientSafepointData_ptr::new(allocator_PerClientSafepointData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f602(
    __alloc: *mut allocator_PinnedObjectEntry,
    __n: usize,
) -> __allocation_result_PinnedObjectEntry_ptr {
    __allocation_result_PinnedObjectEntry_ptr::new(allocator_PinnedObjectEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f126(
    __alloc: *mut allocator_PooledPage,
    __n: usize,
) -> __allocation_result_PooledPage_ptr {
    __allocation_result_PooledPage_ptr::new(allocator_PooledPage::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1739(
    __alloc: *mut allocator_Position,
    __n: usize,
) -> __allocation_result_Position_ptr {
    __allocation_result_Position_ptr::new(allocator_Position::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2858(
    __alloc: *mut allocator_PrivateMember,
    __n: usize,
) -> __allocation_result_PrivateMember_ptr {
    __allocation_result_PrivateMember_ptr::new(allocator_PrivateMember::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4672(
    __alloc: *mut allocator_ProfileNode_ptr,
    __n: usize,
) -> __Cr___allocation_result_ProfileNode_ptr_ptr_384ca {
    __Cr___allocation_result_ProfileNode_ptr_ptr_384ca::new(allocator_ProfileNode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5752(
    __alloc: *mut allocator_PropertyDescriptor,
    __n: usize,
) -> __allocation_result_PropertyDescriptor_ptr {
    __allocation_result_PropertyDescriptor_ptr::new(allocator_PropertyDescriptor::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a9b3(
    __alloc: *mut allocator_ExternalPointerRegistryEntry,
    __n: usize,
) -> __allocation_result_ExternalPointerRegistryEntry_ptr {
    __allocation_result_ExternalPointerRegistryEntry_ptr::new(
        allocator_ExternalPointerRegistryEntry::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fd14(
    __alloc: *mut allocator_TrustedPointerRegistryEntry,
    __n: usize,
) -> __allocation_result_TrustedPointerRegistryEntry_ptr {
    __allocation_result_TrustedPointerRegistryEntry_ptr::new(
        allocator_TrustedPointerRegistryEntry::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_d8d0(
    __alloc: *mut allocator_ReadOnlyPage_ptr,
    __n: usize,
) -> __allocation_result_ReadOnlyPage_ptr_ptr {
    __allocation_result_ReadOnlyPage_ptr_ptr::new(allocator_ReadOnlyPage_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f420(
    __alloc: *mut allocator_Scope_ptr,
    __n: usize,
) -> __allocation_result_Scope_ptr_ptr {
    __allocation_result_Scope_ptr_ptr::new(allocator_Scope_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_549c(
    __alloc: *mut __Cr_allocator_Segment_396e8,
    __n: usize,
) -> __Cr___allocation_result_Segment_ptr_cd58c {
    __Cr___allocation_result_Segment_ptr_cd58c::new(__Cr_allocator_Segment_396e8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b323(
    __alloc: *mut __Cr_allocator_Segment_030b8,
    __n: usize,
) -> __Cr___allocation_result_Segment_ptr_079a3 {
    __Cr___allocation_result_Segment_ptr_079a3::new(__Cr_allocator_Segment_030b8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_25d7(
    __alloc: *mut __Cr_allocator_Segment_87a5c,
    __n: usize,
) -> __Cr___allocation_result_Segment_ptr_be47f {
    __Cr___allocation_result_Segment_ptr_be47f::new(__Cr_allocator_Segment_87a5c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9ac7(
    __alloc: *mut __Cr_allocator_Segment_15938,
    __n: usize,
) -> __Cr___allocation_result_Segment_ptr_32c54 {
    __Cr___allocation_result_Segment_ptr_32c54::new(__Cr_allocator_Segment_15938::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Stream_67e9(
    __alloc: *mut allocator_Stream,
    __n: usize,
) -> __allocation_result_Stream_ptr {
    __allocation_result_Stream_ptr::new(allocator_Stream::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4036(
    __alloc: *mut allocator_SerializeEmbedderFieldsCallback,
    __n: usize,
) -> __allocation_result_8a7b {
    __allocation_result_8a7b::new(allocator_SerializeEmbedderFieldsCallback::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f39a(
    __alloc: *mut allocator_BackrefLocation,
    __n: usize,
) -> __allocation_result_BackrefLocation_ptr {
    __allocation_result_BackrefLocation_ptr::new(allocator_BackrefLocation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_77c8(
    __alloc: *mut allocator_SerializableContext,
    __n: usize,
) -> __allocation_result_SerializableContext_ptr {
    __allocation_result_SerializableContext_ptr::new(allocator_SerializableContext::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5a35(
    __alloc: *mut allocator_SnapshotData_ptr,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_3c012 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_3c012::new(allocator_SnapshotData_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4e4c(
    __alloc: *mut allocator_SourcePositionInfo,
    __n: usize,
) -> __allocation_result_SourcePositionInfo_ptr {
    __allocation_result_SourcePositionInfo_ptr::new(allocator_SourcePositionInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3bf5(
    __alloc: *mut allocator_SourcePositionTuple,
    __n: usize,
) -> __allocation_result_SourcePositionTuple_ptr {
    __allocation_result_SourcePositionTuple_ptr::new(allocator_SourcePositionTuple::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_25bc(
    __alloc: *mut allocator_SourceScopeInfo,
    __n: usize,
) -> __allocation_result_SourceScopeInfo_ptr {
    __allocation_result_SourceScopeInfo_ptr::new(allocator_SourceScopeInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_809d(
    __alloc: *mut allocator_SourceScopeUse,
    __n: usize,
) -> __allocation_result_SourceScopeUse_ptr {
    __allocation_result_SourceScopeUse_ptr::new(allocator_SourceScopeUse::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c827(
    __alloc: *mut allocator_ConcurrentMajorSweeper,
    __n: usize,
) -> __allocation_result_ConcurrentMajorSweeper_ptr {
    __allocation_result_ConcurrentMajorSweeper_ptr::new(allocator_ConcurrentMajorSweeper::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9e56(
    __alloc: *mut allocator_ConcurrentMinorSweeper,
    __n: usize,
) -> __allocation_result_ConcurrentMinorSweeper_ptr {
    __allocation_result_ConcurrentMinorSweeper_ptr::new(allocator_ConcurrentMinorSweeper::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_23fa(
    __alloc: *mut allocator_Tagged_Context,
    __n: usize,
) -> __allocation_result_Tagged_Context_ptr {
    __allocation_result_Tagged_Context_ptr::new(allocator_Tagged_Context::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dfee(
    __alloc: *mut allocator_Tagged_HeapObject,
    __n: usize,
) -> __allocation_result_Tagged_HeapObject_ptr {
    __allocation_result_Tagged_HeapObject_ptr::new(allocator_Tagged_HeapObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9dbd(
    __alloc: *mut allocator_Tagged_Object,
    __n: usize,
) -> __allocation_result_Tagged_Object_ptr {
    __allocation_result_Tagged_Object_ptr::new(allocator_Tagged_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fc77(
    __alloc: *mut allocator_Tagged_SharedFunctionInfo,
    __n: usize,
) -> __allocation_result_Tagged_SharedFunctionInfo_ptr {
    __allocation_result_Tagged_SharedFunctionInfo_ptr::new(
        allocator_Tagged_SharedFunctionInfo::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7892(
    __alloc: *mut allocator_Tagged_WeakArrayList,
    __n: usize,
) -> __allocation_result_Tagged_WeakArrayList_ptr {
    __allocation_result_Tagged_WeakArrayList_ptr::new(allocator_Tagged_WeakArrayList::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f7b9(
    __alloc: *mut allocator_TaggedImpl_1_usize,
    __n: usize,
) -> __allocation_result_TaggedImpl_1_usize_ptr {
    __allocation_result_TaggedImpl_1_usize_ptr::new(allocator_TaggedImpl_1_usize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_26ca(
    __alloc: *mut allocator_TracedNodeBlock_ptr,
    __n: usize,
) -> __allocation_result_TracedNodeBlock_ptr_ptr {
    __allocation_result_TracedNodeBlock_ptr_ptr::new(allocator_TracedNodeBlock_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_031a(
    __alloc: *mut allocator_iterator,
    __n: usize,
) -> __allocation_result_iterator_ptr {
    __allocation_result_iterator_ptr::new(allocator_iterator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ee97(
    __alloc: *mut allocator_ObjectPosition,
    __n: usize,
) -> __allocation_result_ObjectPosition_ptr {
    __allocation_result_ObjectPosition_ptr::new(allocator_ObjectPosition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4243(
    __alloc: *mut allocator_TrustedPointerTableEntry_ptr,
    __n: usize,
) -> __allocation_result_TrustedPointerTableEntry_ptr_ptr {
    __allocation_result_TrustedPointerTableEntry_ptr_ptr::new(
        allocator_TrustedPointerTableEntry_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_26c8(
    __alloc: *mut allocator_TurbofanCompilationJob_ptr_ptr,
    __n: usize,
) -> __allocation_result_217d {
    __allocation_result_217d::new(allocator_TurbofanCompilationJob_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2c97(
    __alloc: *mut allocator_TypedSlot,
    __n: usize,
) -> __allocation_result_TypedSlot_ptr {
    __allocation_result_TypedSlot_ptr::new(allocator_TypedSlot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_ff79(
    __alloc: *mut __Cr_allocator_Chunk_1ecb3,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_0608d {
    __Cr___allocation_result_Chunk_ptr_0608d::new(__Cr_allocator_Chunk_1ecb3::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3c98(
    __alloc: *mut __Cr_allocator_Variable_ptr_3c9eb,
    __n: usize,
) -> __Cr___allocation_result_Variable_ptr_ptr_921c9 {
    __Cr___allocation_result_Variable_ptr_ptr_921c9::new(__Cr_allocator_Variable_ptr_3c9eb::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9eae(
    __alloc: *mut allocator_VirtualMemory,
    __n: usize,
) -> __allocation_result_VirtualMemory_ptr {
    __allocation_result_VirtualMemory_ptr::new(allocator_VirtualMemory::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_56ff(
    __alloc: *mut allocator_MarkingItem,
    __n: usize,
) -> __allocation_result_MarkingItem_ptr {
    __allocation_result_MarkingItem_ptr::new(allocator_MarkingItem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7c11(
    __alloc: *mut allocator_Zone_ptr,
    __n: usize,
) -> __allocation_result_Zone_ptr_ptr {
    __allocation_result_Zone_ptr_ptr::new(allocator_Zone_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1f5b(
    __alloc: *mut allocator_BaselineCompilerTask,
    __n: usize,
) -> __allocation_result_BaselineCompilerTask_ptr {
    __allocation_result_BaselineCompilerTask_ptr::new(allocator_BaselineCompilerTask::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6f94(
    __alloc: *mut __Cr_allocator_BasicBlock_ptr_573b6,
    __n: usize,
) -> __Cr___allocation_result_BasicBlock_ptr_ptr_5e36c {
    __Cr___allocation_result_BasicBlock_ptr_ptr_5e36c::new(
        __Cr_allocator_BasicBlock_ptr_573b6::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_90b9(
    __alloc: *mut allocator_CaseInfo,
    __n: usize,
) -> __allocation_result_CaseInfo_ptr {
    __allocation_result_CaseInfo_ptr::new(allocator_CaseInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9880(__alloc: *mut allocator_aa64, __n: usize) -> __allocation_result_3c11 {
    __allocation_result_3c11::new(allocator_aa64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Edge_e714(
    __alloc: *mut __Cr_allocator_Edge_0b36a,
    __n: usize,
) -> __Cr___allocation_result_Edge_ptr_178ed {
    __Cr___allocation_result_Edge_ptr_178ed::new(__Cr_allocator_Edge_0b36a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e163(
    __alloc: *mut allocator_MoveOperands_ptr,
    __n: usize,
) -> __allocation_result_MoveOperands_ptr_ptr {
    __allocation_result_MoveOperands_ptr_ptr::new(allocator_MoveOperands_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4de7(
    __alloc: *mut allocator_Node_ptr_ptr,
    __n: usize,
) -> __allocation_result_Node_ptr_ptr_ptr {
    __allocation_result_Node_ptr_ptr_ptr::new(allocator_Node_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9b89(
    __alloc: *mut __Cr_allocator_Node_ptr_7b282,
    __n: usize,
) -> __Cr___allocation_result_Node_ptr_ptr_02b09 {
    __Cr___allocation_result_Node_ptr_ptr_02b09::new(__Cr_allocator_Node_ptr_7b282::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Type_ed29(
    __alloc: *mut __Cr_allocator_Type_a33b9,
    __n: usize,
) -> __allocation_result_Type_ptr {
    __allocation_result_Type_ptr::new(__Cr_allocator_Type_a33b9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e508(
    __alloc: *mut allocator_StatsScope_ptr,
    __n: usize,
) -> __allocation_result_StatsScope_ptr_ptr {
    __allocation_result_StatsScope_ptr_ptr::new(allocator_StatsScope_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e75b(
    __alloc: *mut allocator_GeneratorSplitEdge,
    __n: usize,
) -> __allocation_result_GeneratorSplitEdge_ptr {
    __allocation_result_GeneratorSplitEdge_ptr::new(allocator_GeneratorSplitEdge::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0a68(
    __alloc: *mut __Cr_allocator_BasicBlock_ptr_c2c1c,
    __n: usize,
) -> __Cr___allocation_result_BasicBlock_ptr_ptr_38b4b {
    __Cr___allocation_result_BasicBlock_ptr_ptr_38b4b::new(
        __Cr_allocator_BasicBlock_ptr_c2c1c::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1c85(
    __alloc: *mut allocator_DeferredCodeInfo_ptr,
    __n: usize,
) -> __allocation_result_DeferredCodeInfo_ptr_ptr {
    __allocation_result_DeferredCodeInfo_ptr_ptr::new(allocator_DeferredCodeInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4d76(
    __alloc: *mut allocator_EagerDeoptInfo_ptr,
    __n: usize,
) -> __allocation_result_EagerDeoptInfo_ptr_ptr {
    __allocation_result_EagerDeoptInfo_ptr_ptr::new(allocator_EagerDeoptInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f17c(
    __alloc: *mut allocator_StackEntry,
    __n: usize,
) -> __allocation_result_StackEntry_ptr {
    __allocation_result_StackEntry_ptr::new(allocator_StackEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_aef6(
    __alloc: *mut allocator_LazyDeoptInfo_ptr,
    __n: usize,
) -> __allocation_result_LazyDeoptInfo_ptr_ptr {
    __allocation_result_LazyDeoptInfo_ptr_ptr::new(allocator_LazyDeoptInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6ccc(
    __alloc: *mut allocator_LoopUsedNodes,
    __n: usize,
) -> __allocation_result_LoopUsedNodes_ptr {
    __allocation_result_LoopUsedNodes_ptr::new(allocator_LoopUsedNodes::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_93be(
    __alloc: *mut __Cr_allocator_Node_ptr_44b5c,
    __n: usize,
) -> __Cr___allocation_result_Node_ptr_ptr_218a9 {
    __Cr___allocation_result_Node_ptr_ptr_218a9::new(__Cr_allocator_Node_ptr_44b5c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6487(
    __alloc: *mut allocator_NodeBase_ptr,
    __n: usize,
) -> __Cr___allocation_result_NodeBase_ptr_ptr_3320f {
    __Cr___allocation_result_NodeBase_ptr_ptr_3320f::new(allocator_NodeBase_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_08e7(
    __alloc: *mut allocator_SpillSlotInfo,
    __n: usize,
) -> __allocation_result_SpillSlotInfo_ptr {
    __allocation_result_SpillSlotInfo_ptr::new(allocator_SpillSlotInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b843(
    __alloc: *mut __Cr_allocator_Variable_ptr_247c4,
    __n: usize,
) -> __Cr___allocation_result_Variable_ptr_ptr_894bc {
    __Cr___allocation_result_Variable_ptr_ptr_894bc::new(__Cr_allocator_Variable_ptr_247c4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f25a(
    __alloc: *mut allocator_VirtualObject_ptr,
    __n: usize,
) -> __Cr___allocation_result_VirtualObject_ptr_ptr_650cd {
    __Cr___allocation_result_VirtualObject_ptr_ptr_650cd::new(allocator_VirtualObject_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_21cf(
    __alloc: *mut allocator_BytecodeArgument,
    __n: usize,
) -> __allocation_result_BytecodeArgument_ptr {
    __allocation_result_BytecodeArgument_ptr::new(allocator_BytecodeArgument::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e114(
    __alloc: *mut allocator_BytecodeArgumentCheck,
    __n: usize,
) -> __allocation_result_BytecodeArgumentCheck_ptr {
    __allocation_result_BytecodeArgumentCheck_ptr::new(allocator_BytecodeArgumentCheck::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cf8f(
    __alloc: *mut allocator_BytecodeArgumentMapping,
    __n: usize,
) -> __allocation_result_BytecodeArgumentMapping_ptr {
    __allocation_result_BytecodeArgumentMapping_ptr::new(allocator_BytecodeArgumentMapping::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c675(__alloc: *mut allocator_BigUnit, __n: usize) -> __allocation_result_BigUnit_ptr {
    __allocation_result_BigUnit_ptr::new(allocator_BigUnit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_366c(
    __alloc: *mut allocator_NonblockingPriorityUnit,
    __n: usize,
) -> __allocation_result_NonblockingPriorityUnit_ptr {
    __allocation_result_NonblockingPriorityUnit_ptr::new(allocator_NonblockingPriorityUnit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c0cf(
    __alloc: *mut allocator_EntryBuilder,
    __n: usize,
) -> __allocation_result_EntryBuilder_ptr {
    __allocation_result_EntryBuilder_ptr::new(allocator_EntryBuilder::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8d2d(
    __alloc: *mut allocator_WeakScriptHandle,
    __n: usize,
) -> __allocation_result_WeakScriptHandle_ptr {
    __allocation_result_WeakScriptHandle_ptr::new(allocator_WeakScriptHandle::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_74d1(__alloc: *mut allocator_NameMap, __n: usize) -> __allocation_result_NameMap_ptr {
    __allocation_result_NameMap_ptr::new(allocator_NameMap::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_91eb(
    __alloc: *mut allocator_CanonicalTypeIndex,
    __n: usize,
) -> __allocation_result_CanonicalTypeIndex_ptr {
    __allocation_result_CanonicalTypeIndex_ptr::new(allocator_CanonicalTypeIndex::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7823(
    __alloc: *mut allocator_CustomSectionOffset,
    __n: usize,
) -> __allocation_result_CustomSectionOffset_ptr {
    __allocation_result_CustomSectionOffset_ptr::new(allocator_CustomSectionOffset::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a2bb(
    __alloc: *mut allocator_CachedDebuggingCode,
    __n: usize,
) -> __allocation_result_CachedDebuggingCode_ptr {
    __allocation_result_CachedDebuggingCode_ptr::new(allocator_CachedDebuggingCode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Value_5171(
    __alloc: *mut __Cr_allocator_Value_dfcb7,
    __n: usize,
) -> __allocation_result_Value_ptr {
    __allocation_result_Value_ptr::new(__Cr_allocator_Value_dfcb7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_94f5(
    __alloc: *mut __Cr_allocator_Entry_6c963,
    __n: usize,
) -> __Cr___allocation_result_Entry_ptr_92b89 {
    __Cr___allocation_result_Entry_ptr_92b89::new(__Cr_allocator_Entry_6c963::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_25f2(
    __alloc: *mut allocator_DeserializationUnit,
    __n: usize,
) -> __allocation_result_DeserializationUnit_ptr {
    __allocation_result_DeserializationUnit_ptr::new(allocator_DeserializationUnit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cc4b(
    __alloc: *mut allocator_GlobalTraceEntry,
    __n: usize,
) -> __allocation_result_GlobalTraceEntry_ptr {
    __allocation_result_GlobalTraceEntry_ptr::new(allocator_GlobalTraceEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a912(
    __alloc: *mut allocator_InliningTree_ptr,
    __n: usize,
) -> __allocation_result_InliningTree_ptr_ptr {
    __allocation_result_InliningTree_ptr_ptr::new(allocator_InliningTree_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5adc(
    __alloc: *mut allocator_LabelInfo,
    __n: usize,
) -> __allocation_result_LabelInfo_ptr {
    __allocation_result_LabelInfo_ptr::new(allocator_LabelInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1cec(
    __alloc: *mut allocator_LiftoffVarState,
    __n: usize,
) -> __allocation_result_LiftoffVarState_ptr {
    __allocation_result_LiftoffVarState_ptr::new(allocator_LiftoffVarState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d5c2(
    __alloc: *mut allocator_MemoryTraceEntry,
    __n: usize,
) -> __allocation_result_MemoryTraceEntry_ptr {
    __allocation_result_MemoryTraceEntry_ptr::new(allocator_MemoryTraceEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2ea8(
    __alloc: *mut allocator_ModuleTypeIndex,
    __n: usize,
) -> __allocation_result_ModuleTypeIndex_ptr {
    __allocation_result_ModuleTypeIndex_ptr::new(allocator_ModuleTypeIndex::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Line_9cad(
    __alloc: *mut allocator_Line,
    __n: usize,
) -> __allocation_result_Line_ptr {
    __allocation_result_Line_ptr::new(allocator_Line::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_90fc(
    __alloc: *mut allocator_CodeSpaceData,
    __n: usize,
) -> __allocation_result_CodeSpaceData_ptr {
    __allocation_result_CodeSpaceData_ptr::new(allocator_CodeSpaceData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e249(
    __alloc: *mut allocator_RecGroup,
    __n: usize,
) -> __allocation_result_RecGroup_ptr {
    __allocation_result_RecGroup_ptr::new(allocator_RecGroup::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_250f(
    __alloc: *mut allocator_RefTypeKind,
    __n: usize,
) -> __allocation_result_RefTypeKind_ptr {
    __allocation_result_RefTypeKind_ptr::new(allocator_RefTypeKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cf3c(
    __alloc: *mut allocator_TypeDefinition,
    __n: usize,
) -> __allocation_result_TypeDefinition_ptr {
    __allocation_result_TypeDefinition_ptr::new(allocator_TypeDefinition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7653(
    __alloc: *mut allocator_UnpublishedWasmCode,
    __n: usize,
) -> __allocation_result_UnpublishedWasmCode_ptr {
    __allocation_result_UnpublishedWasmCode_ptr::new(allocator_UnpublishedWasmCode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c10b(
    __alloc: *mut allocator_ValueType,
    __n: usize,
) -> __allocation_result_ValueType_ptr {
    __allocation_result_ValueType_ptr::new(allocator_ValueType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0e62(
    __alloc: *mut allocator_WasmCode_ptr,
    __n: usize,
) -> __allocation_result_WasmCode_ptr_ptr {
    __allocation_result_WasmCode_ptr_ptr::new(allocator_WasmCode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4cb7(
    __alloc: *mut allocator_WasmCompilationResult,
    __n: usize,
) -> __allocation_result_WasmCompilationResult_ptr {
    __allocation_result_WasmCompilationResult_ptr::new(allocator_WasmCompilationResult::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c6bb(
    __alloc: *mut allocator_WasmCompilationUnit,
    __n: usize,
) -> __allocation_result_WasmCompilationUnit_ptr {
    __allocation_result_WasmCompilationUnit_ptr::new(allocator_WasmCompilationUnit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_562b(
    __alloc: *mut allocator_WasmDataSegment,
    __n: usize,
) -> __allocation_result_WasmDataSegment_ptr {
    __allocation_result_WasmDataSegment_ptr::new(allocator_WasmDataSegment::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2dee(
    __alloc: *mut allocator_WasmElemSegment,
    __n: usize,
) -> __allocation_result_WasmElemSegment_ptr {
    __allocation_result_WasmElemSegment_ptr::new(allocator_WasmElemSegment::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a7d6(
    __alloc: *mut allocator_WasmExport,
    __n: usize,
) -> __allocation_result_WasmExport_ptr {
    __allocation_result_WasmExport_ptr::new(allocator_WasmExport::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3dfa(
    __alloc: *mut allocator_WasmFunction,
    __n: usize,
) -> __allocation_result_WasmFunction_ptr {
    __allocation_result_WasmFunction_ptr::new(allocator_WasmFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9adf(
    __alloc: *mut allocator_WasmFunctionBuilder_ptr,
    __n: usize,
) -> __allocation_result_WasmFunctionBuilder_ptr_ptr {
    __allocation_result_WasmFunctionBuilder_ptr_ptr::new(allocator_WasmFunctionBuilder_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b0e7(
    __alloc: *mut allocator_WasmGlobal,
    __n: usize,
) -> __allocation_result_WasmGlobal_ptr {
    __allocation_result_WasmGlobal_ptr::new(allocator_WasmGlobal::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5913(
    __alloc: *mut allocator_WasmImport,
    __n: usize,
) -> __allocation_result_WasmImport_ptr {
    __allocation_result_WasmImport_ptr::new(allocator_WasmImport::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2dc4(
    __alloc: *mut allocator_WasmInitExpr,
    __n: usize,
) -> __allocation_result_WasmInitExpr_ptr {
    __allocation_result_WasmInitExpr_ptr::new(allocator_WasmInitExpr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f798(
    __alloc: *mut allocator_WasmMemory,
    __n: usize,
) -> __allocation_result_WasmMemory_ptr {
    __allocation_result_WasmMemory_ptr::new(allocator_WasmMemory::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d29c(
    __alloc: *mut allocator_WasmStringRefLiteral,
    __n: usize,
) -> __allocation_result_WasmStringRefLiteral_ptr {
    __allocation_result_WasmStringRefLiteral_ptr::new(allocator_WasmStringRefLiteral::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_af4b(
    __alloc: *mut allocator_WasmTable,
    __n: usize,
) -> __allocation_result_WasmTable_ptr {
    __allocation_result_WasmTable_ptr::new(allocator_WasmTable::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3a2a(__alloc: *mut allocator_WasmTag, __n: usize) -> __allocation_result_WasmTag_ptr {
    __allocation_result_WasmTag_ptr::new(allocator_WasmTag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f142(
    __alloc: *mut allocator_WellKnownImport,
    __n: usize,
) -> __allocation_result_WellKnownImport_ptr {
    __allocation_result_WellKnownImport_ptr::new(allocator_WellKnownImport::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b423(
    __alloc: *mut allocator_WireBytesRef,
    __n: usize,
) -> __allocation_result_WireBytesRef_ptr {
    __allocation_result_WireBytesRef_ptr::new(allocator_WireBytesRef::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_355c(
    __alloc: *mut allocator_ExportData,
    __n: usize,
) -> __allocation_result_ExportData_ptr {
    __allocation_result_ExportData_ptr::new(allocator_ExportData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_99e1(__alloc: *mut allocator_f089, __n: usize) -> __allocation_result_5acb {
    __allocation_result_5acb::new(allocator_f089::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d1d8(__alloc: *mut allocator_27b1, __n: usize) -> __allocation_result_099b {
    __allocation_result_099b::new(allocator_27b1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d690(
    __alloc: *mut allocator_DelayedEntry,
    __n: usize,
) -> __allocation_result_DelayedEntry_ptr {
    __allocation_result_DelayedEntry_ptr::new(allocator_DelayedEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_47ce(
    __alloc: *mut allocator_WorkerThread_ptr,
    __n: usize,
) -> __allocation_result_WorkerThread_ptr_ptr {
    __allocation_result_WorkerThread_ptr_ptr::new(allocator_WorkerThread_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a538(
    __alloc: *mut allocator_Sampler_ptr,
    __n: usize,
) -> __allocation_result_Sampler_ptr_ptr {
    __allocation_result_Sampler_ptr_ptr::new(allocator_Sampler_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_13b5(
    __alloc: *mut __Cr_allocator_Segment_d2fd7,
    __n: usize,
) -> __Cr___allocation_result_Segment_ptr_11a56 {
    __Cr___allocation_result_Segment_ptr_11a56::new(__Cr_allocator_Segment_d2fd7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4f69(
    __alloc: *mut allocator_EnvelopeEncoder,
    __n: usize,
) -> __allocation_result_EnvelopeEncoder_ptr {
    __allocation_result_EnvelopeEncoder_ptr::new(allocator_EnvelopeEncoder::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ab60(
    __alloc: *mut __Cr_allocator_State_ptr_7441a,
    __n: usize,
) -> __Cr___allocation_result_State_ptr_ptr_79c43 {
    __Cr___allocation_result_State_ptr_ptr_79c43::new(__Cr_allocator_State_ptr_7441a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f9ae(
    __alloc: *mut allocator_EntryMirror,
    __n: usize,
) -> __allocation_result_EntryMirror_ptr {
    __allocation_result_EntryMirror_ptr::new(allocator_EntryMirror::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_da67(
    __alloc: *mut allocator_DisassemblyChunk,
    __n: usize,
) -> __allocation_result_DisassemblyChunk_ptr {
    __allocation_result_DisassemblyChunk_ptr::new(allocator_DisassemblyChunk::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_48b7(
    __alloc: *mut allocator_InternalPropertyMirror,
    __n: usize,
) -> __allocation_result_InternalPropertyMirror_ptr {
    __allocation_result_InternalPropertyMirror_ptr::new(allocator_InternalPropertyMirror::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7f71(
    __alloc: *mut allocator_PrivatePropertyMirror,
    __n: usize,
) -> __allocation_result_PrivatePropertyMirror_ptr {
    __allocation_result_PrivatePropertyMirror_ptr::new(allocator_PrivatePropertyMirror::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c308(
    __alloc: *mut allocator_PropertyMirror,
    __n: usize,
) -> __allocation_result_PropertyMirror_ptr {
    __allocation_result_PropertyMirror_ptr::new(allocator_PropertyMirror::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_16bc(
    __alloc: *mut allocator_String16,
    __n: usize,
) -> __allocation_result_String16_ptr {
    __allocation_result_String16_ptr::new(allocator_String16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8193(
    __alloc: *mut allocator_CachedScript_ptr,
    __n: usize,
) -> __allocation_result_CachedScript_ptr_ptr {
    __allocation_result_CachedScript_ptr_ptr::new(allocator_CachedScript_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e862(
    __alloc: *mut allocator_HeapSnapshotTask_ptr,
    __n: usize,
) -> __allocation_result_HeapSnapshotTask_ptr_ptr {
    __allocation_result_HeapSnapshotTask_ptr_ptr::new(allocator_HeapSnapshotTask_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9bd0(
    __alloc: *mut allocator_ProfileDescriptor,
    __n: usize,
) -> __allocation_result_ProfileDescriptor_ptr {
    __allocation_result_ProfileDescriptor_ptr::new(allocator_ProfileDescriptor::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bcf9(
    __alloc: *mut allocator_V8StackFrame,
    __n: usize,
) -> __allocation_result_V8StackFrame_ptr {
    __allocation_result_V8StackFrame_ptr::new(allocator_V8StackFrame::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d257(
    __alloc: *mut allocator_V8StackTraceId,
    __n: usize,
) -> __allocation_result_V8StackTraceId_ptr {
    __allocation_result_V8StackTraceId_ptr::new(allocator_V8StackTraceId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1569(
    __alloc: *mut allocator_ContainerState,
    __n: usize,
) -> __allocation_result_ContainerState_ptr {
    __allocation_result_ContainerState_ptr::new(allocator_ContainerState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6209(
    __alloc: *mut allocator_DictionaryValue_ptr,
    __n: usize,
) -> __allocation_result_DictionaryValue_ptr_ptr {
    __allocation_result_DictionaryValue_ptr_ptr::new(allocator_DictionaryValue_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_fn_11be(
    __alloc: *mut allocator_fn,
    __n: usize,
) -> __allocation_result_fn_ptr {
    __allocation_result_fn_ptr::new(allocator_fn::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dc16(
    __alloc: *mut allocator_void_ptr,
    __n: usize,
) -> __allocation_result_void_ptr_ptr {
    __allocation_result_void_ptr_ptr::new(allocator_void_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_218c(
    __alloc: *mut RecyclingZoneAllocator_i32_ptr,
    __n: usize,
) -> __allocation_result_i32_ptr_ptr {
    __allocation_result_i32_ptr_ptr::new(RecyclingZoneAllocator_i32_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d191(
    __alloc: *mut RecyclingZoneAllocator_9cb8,
    __n: usize,
) -> __allocation_result_745d {
    __allocation_result_745d::new(RecyclingZoneAllocator_9cb8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d2d5(
    __alloc: *mut RecyclingZoneAllocator_usize_ptr,
    __n: usize,
) -> __allocation_result_usize_ptr_ptr {
    __allocation_result_usize_ptr_ptr::new(RecyclingZoneAllocator_usize_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8d25(
    __alloc: *mut RecyclingZoneAllocator_DeoptimizationLiteral_ptr,
    __n: usize,
) -> __allocation_result_DeoptimizationLiteral_ptr_ptr {
    __allocation_result_DeoptimizationLiteral_ptr_ptr::new(
        RecyclingZoneAllocator_DeoptimizationLiteral_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2520(
    __alloc: *mut RecyclingZoneAllocator_fb77,
    __n: usize,
) -> __allocation_result_8fa5 {
    __allocation_result_8fa5::new(RecyclingZoneAllocator_fb77::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe14(
    __alloc: *mut RecyclingZoneAllocator_Handle_TrustedObject_ptr,
    __n: usize,
) -> __allocation_result_Handle_TrustedObject_ptr_ptr {
    __allocation_result_Handle_TrustedObject_ptr_ptr::new(
        RecyclingZoneAllocator_Handle_TrustedObject_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9d5b(
    __alloc: *mut RecyclingZoneAllocator_CompressedEntry_ptr,
    __n: usize,
) -> __allocation_result_CompressedEntry_ptr_ptr {
    __allocation_result_CompressedEntry_ptr_ptr::new(
        RecyclingZoneAllocator_CompressedEntry_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8635(
    __alloc: *mut RecyclingZoneAllocator_BasicBlock_ptr_ptr,
    __n: usize,
) -> __allocation_result_BasicBlock_ptr_ptr_ptr {
    __allocation_result_BasicBlock_ptr_ptr_ptr::new(
        RecyclingZoneAllocator_BasicBlock_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_b982(
    __alloc: *mut RecyclingZoneAllocator_LoopStackEntry_ptr,
    __n: usize,
) -> __allocation_result_LoopStackEntry_ptr_ptr {
    __allocation_result_LoopStackEntry_ptr_ptr::new(
        RecyclingZoneAllocator_LoopStackEntry_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_69ce(
    __alloc: *mut RecyclingZoneAllocator_ExceptionHandler_ptr,
    __n: usize,
) -> __allocation_result_ExceptionHandler_ptr_ptr {
    __allocation_result_ExceptionHandler_ptr_ptr::new(
        RecyclingZoneAllocator_ExceptionHandler_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_09b3(
    __alloc: *mut RecyclingZoneAllocator_IteratorsStates_ptr,
    __n: usize,
) -> __allocation_result_IteratorsStates_ptr_ptr {
    __allocation_result_IteratorsStates_ptr_ptr::new(
        RecyclingZoneAllocator_IteratorsStates_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0496(
    __alloc: *mut RecyclingZoneAllocator_DFSStackEntry_ptr,
    __n: usize,
) -> __allocation_result_DFSStackEntry_ptr_ptr {
    __allocation_result_DFSStackEntry_ptr_ptr::new(
        RecyclingZoneAllocator_DFSStackEntry_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c487(
    __alloc: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr,
    __n: usize,
) -> __allocation_result_DeoptimizationExit_ptr_ptr_ptr {
    __allocation_result_DeoptimizationExit_ptr_ptr_ptr::new(
        RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8f13(
    __alloc: *mut internal_RecyclingZoneAllocator_NodeState_ptr_91ae7,
    __n: usize,
) -> __Cr___allocation_result_NodeState_ptr_ptr_13d33 {
    __Cr___allocation_result_NodeState_ptr_ptr_13d33::new(
        internal_RecyclingZoneAllocator_NodeState_ptr_91ae7::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3edd(
    __alloc: *mut internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac,
    __n: usize,
) -> __Cr___allocation_result_NodeState_ptr_ptr_7a9e9 {
    __Cr___allocation_result_NodeState_ptr_ptr_7a9e9::new(
        internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8cc7(
    __alloc: *mut RecyclingZoneAllocator_Node_ptr_ptr,
    __n: usize,
) -> __allocation_result_Node_ptr_ptr_ptr {
    __allocation_result_Node_ptr_ptr_ptr::new(RecyclingZoneAllocator_Node_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_23e1(
    __alloc: *mut internal_RecyclingZoneAllocator_NodeState_ptr_55bd5,
    __n: usize,
) -> __Cr___allocation_result_NodeState_ptr_ptr_64947 {
    __Cr___allocation_result_NodeState_ptr_ptr_64947::new(
        internal_RecyclingZoneAllocator_NodeState_ptr_55bd5::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f969(
    __alloc: *mut RecyclingZoneAllocator_RpoNumber_ptr,
    __n: usize,
) -> __allocation_result_RpoNumber_ptr_ptr {
    __allocation_result_RpoNumber_ptr_ptr::new(RecyclingZoneAllocator_RpoNumber_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fb76(
    __alloc: *mut RecyclingZoneAllocator_OpIndex_ptr,
    __n: usize,
) -> __allocation_result_OpIndex_ptr_ptr {
    __allocation_result_OpIndex_ptr_ptr::new(RecyclingZoneAllocator_OpIndex_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1178(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_ee24f {
    __Cr___allocation_result_SnapshotData_ptr_ptr_ee24f::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9600(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_94731,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_cdf0a {
    __Cr___allocation_result_SnapshotData_ptr_ptr_cdf0a::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_94731::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e424(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_7b5ed {
    __Cr___allocation_result_SnapshotData_ptr_ptr_7b5ed::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_dcaa(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_24568,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_de4e7 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_de4e7::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_24568::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6eb7(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_def95 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_def95::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3158(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_c701c {
    __Cr___allocation_result_SnapshotData_ptr_ptr_c701c::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_d8ef(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_64136 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_64136::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fe1e(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_1bac7 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_1bac7::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_670f(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_83678,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_78e24 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_78e24::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_83678::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e04f(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_e3e73 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_e3e73::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3c5e(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_3d69c {
    __Cr___allocation_result_SnapshotData_ptr_ptr_3d69c::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_d8e3(
    __alloc: *mut RecyclingZoneAllocator_27d4,
    __n: usize,
) -> __allocation_result_837b {
    __allocation_result_837b::new(RecyclingZoneAllocator_27d4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_664b(
    __alloc: *mut RecyclingZoneAllocator_b397,
    __n: usize,
) -> __allocation_result_ca8e {
    __allocation_result_ca8e::new(RecyclingZoneAllocator_b397::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1fb3(
    __alloc: *mut RecyclingZoneAllocator_50d9,
    __n: usize,
) -> __allocation_result_4257 {
    __allocation_result_4257::new(RecyclingZoneAllocator_50d9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_36e3(
    __alloc: *mut RecyclingZoneAllocator_7aae,
    __n: usize,
) -> __allocation_result_239a {
    __allocation_result_239a::new(RecyclingZoneAllocator_7aae::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe01(
    __alloc: *mut RecyclingZoneAllocator_e18e,
    __n: usize,
) -> __allocation_result_b227 {
    __allocation_result_b227::new(RecyclingZoneAllocator_e18e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5eb6(
    __alloc: *mut RecyclingZoneAllocator_c265,
    __n: usize,
) -> __allocation_result_5fbd {
    __allocation_result_5fbd::new(RecyclingZoneAllocator_c265::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7eb4(
    __alloc: *mut RecyclingZoneAllocator_5840,
    __n: usize,
) -> __allocation_result_073b {
    __allocation_result_073b::new(RecyclingZoneAllocator_5840::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1cf8(
    __alloc: *mut RecyclingZoneAllocator_2561,
    __n: usize,
) -> __allocation_result_56c1 {
    __allocation_result_56c1::new(RecyclingZoneAllocator_2561::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fa62(
    __alloc: *mut RecyclingZoneAllocator_be82,
    __n: usize,
) -> __allocation_result_0ce1 {
    __allocation_result_0ce1::new(RecyclingZoneAllocator_be82::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_86bd(
    __alloc: *mut RecyclingZoneAllocator_016b,
    __n: usize,
) -> __allocation_result_3ad0 {
    __allocation_result_3ad0::new(RecyclingZoneAllocator_016b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fcbf(
    __alloc: *mut RecyclingZoneAllocator_64b1,
    __n: usize,
) -> __allocation_result_4ab2 {
    __allocation_result_4ab2::new(RecyclingZoneAllocator_64b1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8633(
    __alloc: *mut RecyclingZoneAllocator_RegisterInfo_ptr_ptr,
    __n: usize,
) -> __allocation_result_RegisterInfo_ptr_ptr_ptr {
    __allocation_result_RegisterInfo_ptr_ptr_ptr::new(
        RecyclingZoneAllocator_RegisterInfo_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_bb9e(
    __alloc: *mut RecyclingZoneAllocator_LoopEffects_ptr_ptr,
    __n: usize,
) -> __allocation_result_LoopEffects_ptr_ptr_ptr {
    __allocation_result_LoopEffects_ptr_ptr_ptr::new(
        RecyclingZoneAllocator_LoopEffects_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e02a(
    __alloc: *mut RecyclingZoneAllocator_HandlerTableEntry_ptr,
    __n: usize,
) -> __allocation_result_HandlerTableEntry_ptr_ptr {
    __allocation_result_HandlerTableEntry_ptr_ptr::new(
        RecyclingZoneAllocator_HandlerTableEntry_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e402(
    __alloc: *mut StrongRootAllocator_usize,
    __n: usize,
) -> __allocation_result_usize_ptr {
    __allocation_result_usize_ptr::__Cr_new_usize_ptr_usize_ae65a(
        StrongRootAllocator_usize::allocate(__alloc, __n),
        __n,
    )
}

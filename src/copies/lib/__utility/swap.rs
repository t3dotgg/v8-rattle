//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::{CrashKeySize, JitCodeEvent_line_info_t};
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId};
use crate::include::v8_local_handle::{
    LocalUnchecked_Array, LocalUnchecked_Context, LocalUnchecked_Message, LocalUnchecked_Module, LocalUnchecked_Name,
    LocalUnchecked_Value, Local_Value,
};
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object, Global_String_, v8_Global_Script_12db9};
use crate::include::v8_platform::{Allocator, PageAllocator, TaskRunner};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming};
use crate::lib::__functional::function::{__policy, __policy_storage};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __Cr_shared_ptr_BackingStore_e6e27, shared_ptr_AsyncStackTrace,
    shared_ptr_Global_Value, shared_ptr_NativeModule, shared_ptr_SectionBuffer, shared_ptr_V8DebuggerScript,
    weak_ptr_NativeModule,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__tree::__tree_end_node___tree_node_base_void_ptr_ptr;
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::regex::{__empty_state_i8, __state_i8, csub_match, ssub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::variant::{variant_5f3a, variant_HistogramUpdate_4b84};
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::unique_array::{UniqueArray_CallSiteFeedback, UniqueArray_const_u8, UniqueArray_i8};
use crate::src::base::vector::{Vector_Block_ptr, Vector_const_UseInterval, Vector_const_i8};
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::bigint::bigint::Digits;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder_CompressedEntry, SafepointTableBuilder_EntryBuilder};
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::codegen::tnode::{TNode_Boolean, TNode_Number, TNode_Object, TNode_String_, TNode_UintPtrT, TNode_Word32T};
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, MoveOperands, ParallelMove, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CompareChainNode};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, LiveRangeBundle, SpillRange, TopLevelLiveRange,
};
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::node_matchers::{
    Float32Matcher, Float64Matcher, HeapObjectMatcher, Int32Matcher, Int64Matcher, Uint32Matcher, Uint64Matcher,
};
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turboshaft::graph::{Block, OperationBuffer, RandomAccessStackDominatorNode_Block};
use crate::src::compiler::turboshaft::index::{OpIndex, V_Any, V_Boolean, V_Float, V_Float64, V_Word, V_Word32};
use crate::src::compiler::turboshaft::operations::{ShiftOp, SwitchOp_Case};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35, SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    SnapshotTableEntry_OpIndex_VariableData, SnapshotTableEntry_Type_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_NoKeyData, SnapshotTableEntry_ValueNode_ptr_ObjectField,
    SnapshotTableEntry_ValueType_NoKeyData, SnapshotTableEntry_bool_NoKeyData,
    SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_SnapshotData,
    SnapshotTable_MapMaskAndOr_SnapshotData, SnapshotTable_OpIndex_VariableData_Snapshot,
    SnapshotTable_OpIndex_VariableData_SnapshotData, SnapshotTable_Type_Snapshot, SnapshotTable_Type_SnapshotData,
    SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_Snapshot, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__functional::hash::hash_NativeModule_ptr;
use crate::src::copies::lib::__functional::operations::{__Cr_less_Segment_8b330, equal_to_NativeModule_ptr, less_usize};
use crate::src::copies::lib::__hash_table::__hash_node_base_0443;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1,
    default_delete_ConsumedPreparseData, default_delete_DomainDispatcher, default_delete_Utf16CharacterStream,
    default_delete_WasmCode, default_delete_map_u32_WireBytesRef, unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace,
    unique_ptr_BlockVector, unique_ptr_BreakLocation, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_DebugSymbols,
    unique_ptr_DelayedEventBase, unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage,
    unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable, unique_ptr_InternalPropertyDescriptor,
    unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_Node, unique_ptr_ParallelItem,
    unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode,
    unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_41d9, pair_9527,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa, pair_Nestability_unique_ptr_Task,
    pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr, pair_Phi_ptr_Key, pair_String16_5977,
    pair_Tagged_String__i32, pair_VariableProxy_ptr_i32, pair_Variable_ptr_Variable_ptr, pair_a11d,
    pair_const_PendingAssessment_ptr_i32, pair_const_i8_ptr_i32, pair_const_void_ptr_const_void_ptr,
    pair_i32_Label_ptr, pair_i32_String16, pair_i32_V8StackTraceId, pair_i32_ValueNode_ptr, pair_i32_usize, pair_i8_i8,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_string_f64,
    pair_u32_CallTargetVector, pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8, pair_usize_NormalPage_ptr,
    pair_usize_const_i8_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_DeserializationUnit, vector_Part, vector_ValueType, vector_u8};
use crate::src::copies::lib::map::map_u32_WireBytesRef;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::copies::lib::tuple::{tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_u32_u32_u32};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::WasmScript_DebugSymbols;
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::frames::FrameSummary;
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
    DirectHandleUnchecked_WasmModuleObject, DirectHandleUnchecked_WasmTagObject, DirectHandleVector_AccessorPair,
    Handle_3ca6, Handle_BytecodeArray, Handle_Code, Handle_HeapObject, Handle_InState_SourceTextModule_5_6,
    Handle_JSFunction, Handle_JSObject, Handle_JSTypedArray, Handle_NativeContext, Handle_Object, Handle_PrototypeInfo,
    Handle_ScopeInfo, Handle_Script, Handle_SharedFunctionInfo, Handle_String_, Handle_TrustedObject,
};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{SegmentBase, Worklist_Tagged_HeapObject_64_Local};
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState_SweptPageState};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
use crate::src::heap::gc_tracer::GCTracer_Event;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::list::List_MutablePage;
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
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyChunk, V8DebuggerAgentImpl_CachedScript};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl_EvaluateScope_CancelToken;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::interpreter::bytecode_label::BytecodeLabels;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation};
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_DelayedEntry,
    DefaultForegroundTaskRunner_DelayedEntryCompare,
};
use crate::src::libplatform::default_job::DefaultJobState;
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunner_WorkerThread,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::logging::counters::Counters;
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range_Iterator__StackEntry;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{ControlNode, EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::shared_function_info::IsCompiledScope;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_HeapObject, Tagged_Map, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_WeakArrayList,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::parsing::parser_base::{
    ParserBase_Parser_DeclarationParsingResult_Declaration, ParserBase_PreParser_DeclarationParsingResult_Declaration,
};
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::scanner::Utf16CharacterStream;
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
use crate::src::regexp::regexp_ast::{Capture, Tree};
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
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmModule, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneVector_BlockIndex, ZoneVector_Block_ptr, ZoneVector_InstructionBlock_ptr, ZoneVector_Instruction_ptr,
    ZoneVector_OpIndex, ZoneVector_SourcePosition, ZoneVector_Type, ZoneVector_pair_i32_Node_ptr,
    internal_ZoneVector_Node_ptr_45226, internal_ZoneVector_Node_ptr_61005,
};
use crate::src::zone::zone_list::ZoneList_CharacterRange;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_Isolate_ptr_8510, flat_hash_map_Isolate_ptr_9a48,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_c5c4;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[inline]
pub unsafe fn __Cr_swap_Entry_ptr_Entry_ptr_ref_Entry_ptr_ref_41_ce30d(
    __x: *mut *mut FastIterateArray_Entry,
    __y: *mut *mut FastIterateArray_Entry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry(__x: *mut FastIterateArray_Entry, __y: *mut FastIterateArray_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LoopHeader_ptr(
    __x: *mut *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
    __y: *mut *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_State_ptr_ptr_State_ptr_ptr_ref_State_ptr_ptr_ref_41_98b45(
    __x: *mut *mut *mut Formatter_State,
    __y: *mut *mut *mut Formatter_State,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StackTraceDebugDetails_ptr(
    __x: *mut *mut StackTraceDebugDetails,
    __y: *mut *mut StackTraceDebugDetails,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_aa6b(__x: *mut flat_hash_map_Isolate_ptr_8510, __y: *mut flat_hash_map_Isolate_ptr_8510) {
    let mut t = flat_hash_map_Isolate_ptr_8510::new_flat_hash_map_Isolate_ptr_8510_ref(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_map_Isolate_ptr_8510::op_assign(__x, __y);
    flat_hash_map_Isolate_ptr_8510::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_b8d8(__x: *mut flat_hash_map_Isolate_ptr_9a48, __y: *mut flat_hash_map_Isolate_ptr_9a48) {
    let mut t = flat_hash_map_Isolate_ptr_9a48::new_flat_hash_map_Isolate_ptr_9a48_ref(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_map_Isolate_ptr_9a48::op_assign(__x, __y);
    flat_hash_map_Isolate_ptr_9a48::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_1038(__x: *mut flat_hash_set_c5c4, __y: *mut flat_hash_set_c5c4) {
    let mut t = flat_hash_set_c5c4::new_flat_hash_set_c5c4_ref(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_set_c5c4::op_assign(__x, __y);
    flat_hash_set_c5c4::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_bool_ptr(__x: *mut *mut bool, __y: *mut *mut bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_bool(__x: *mut bool, __y: *mut bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_i8_ptr_ptr_i8_ptr_ptr_ref_i8_ptr_ptr_ref_41_3db46(
    __x: *mut *mut *mut i8,
    __y: *mut *mut *mut i8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i8_ptr(__x: *mut *mut i8, __y: *mut *mut i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_u16_ptr_u16_ptr_ref_u16_ptr_ref_41_4fccb(__x: *mut *mut u16, __y: *mut *mut u16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_i8_ptr_ptr_i8_ptr_ptr_ref_i8_ptr_ptr_ref_41_88a4a(
    __x: *mut *mut *const i8,
    __y: *mut *mut *const i8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_i8_ptr(__x: *mut *const i8, __y: *mut *const i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapObjectHeader_ptr_ptr(
    __x: *mut *mut *const HeapObjectHeader,
    __y: *mut *mut *const HeapObjectHeader,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const___policy_ptr(__x: *mut *const __policy, __y: *mut *const __policy) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_PlainDate_ptr(__x: *mut *const PlainDate, __y: *mut *const PlainDate) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_ZonedDateTime_ptr(__x: *mut *const ZonedDateTime, __y: *mut *const ZonedDateTime) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CpuProfileNode_ptr_ptr(__x: *mut *mut *const CpuProfileNode, __y: *mut *mut *const CpuProfileNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3bd7(
    __x: *mut *mut *const TemplateHashMapEntry_d008,
    __y: *mut *mut *const TemplateHashMapEntry_d008,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f096(__x: *mut *const TemplateHashMapEntry_d008, __y: *mut *const TemplateHashMapEntry_d008) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ProfileNode_ptr_ptr_ProfileNode_ptr_ptr_ref_ProfileNode_ptr_ptr_ref_cc2cd(
    __x: *mut *mut *const ProfileNode,
    __y: *mut *mut *const ProfileNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_CompilationDependency_ptr(
    __x: *mut *const CompilationDependency,
    __y: *mut *const CompilationDependency,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_5126(
    __x: *mut *const RandomAccessStackDominatorNode_Block,
    __y: *mut *const RandomAccessStackDominatorNode_Block,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_ShiftOp_ptr(__x: *mut *const ShiftOp, __y: *mut *const ShiftOp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NodeBase_ptr_ptr_NodeBase_ptr_ptr_ref_NodeBase_ptr_ptr_ref_41_91c0d(
    __x: *mut *mut *const NodeBase,
    __y: *mut *mut *const NodeBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_VirtualObject_ptr_ptr_VirtualObject_ptr_ptr_ref_VirtualObject_ptr_ptr_741ad(
    __x: *mut *mut *const VirtualObject,
    __y: *mut *mut *const VirtualObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_WasmModule_ptr(__x: *mut *const WasmModule, __y: *mut *const WasmModule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_void_ptr(__x: *mut *const rt::c_void, __y: *mut *const rt::c_void) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectStatsEntry_ptr(
    __x: *mut *mut HeapStatistics_ObjectStatsEntry,
    __y: *mut *mut HeapStatistics_ObjectStatsEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PageStatistics_ptr(
    __x: *mut *mut HeapStatistics_PageStatistics,
    __y: *mut *mut HeapStatistics_PageStatistics,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SpaceStatistics_ptr(
    __x: *mut *mut HeapStatistics_SpaceStatistics,
    __y: *mut *mut HeapStatistics_SpaceStatistics,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SweptPageState_ptr(
    __x: *mut *mut SweepingState_SweptPageState,
    __y: *mut *mut SweepingState_SweptPageState,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BasePage_ptr_ptr(__x: *mut *mut *mut BasePage, __y: *mut *mut *mut BasePage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BasePage_ptr(__x: *mut *mut BasePage, __y: *mut *mut BasePage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3691(
    __x: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
    __y: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_3acef(
    __x: *mut *mut FreeList_Block,
    __y: *mut *mut FreeList_Block,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapBase_ptr_ptr(__x: *mut *mut *mut HeapBase, __y: *mut *mut *mut HeapBase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MoveListener_ptr_ptr(__x: *mut *mut *mut MoveListener, __y: *mut *mut *mut MoveListener) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NormalPage_ptr_ptr_NormalPage_ptr_ptr_ref_NormalPage_ptr_ptr_ref_4_ab531(
    __x: *mut *mut *mut NormalPage,
    __y: *mut *mut *mut NormalPage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NormalPageSpace_ptr_ptr(__x: *mut *mut *mut NormalPageSpace, __y: *mut *mut *mut NormalPageSpace) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PageMemoryRegion_ptr_ptr(
    __x: *mut *mut *mut PageMemoryRegion,
    __y: *mut *mut *mut PageMemoryRegion,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PreFinalizer_ptr(__x: *mut *mut PreFinalizer, __y: *mut *mut PreFinalizer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AllocationObserver_ptr_ptr(
    __x: *mut *mut *mut StatsCollector_AllocationObserver,
    __y: *mut *mut *mut StatsCollector_AllocationObserver,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_dc0a(
    __x: *mut *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __y: *mut *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f64_ptr(__x: *mut *mut f64, __y: *mut *mut f64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f64(__x: *mut f64, __y: *mut f64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f32_ptr(__x: *mut *mut f32, __y: *mut *mut f32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f32(__x: *mut f32, __y: *mut f32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IncrementalMarkingSchedule_ptr(
    __x: *mut *mut IncrementalMarkingSchedule,
    __y: *mut *mut IncrementalMarkingSchedule,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Local_ptr(
    __x: *mut *mut Worklist_Tagged_HeapObject_64_Local,
    __y: *mut *mut Worklist_Tagged_HeapObject_64_Local,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SegmentBase_ptr(__x: *mut *mut SegmentBase, __y: *mut *mut SegmentBase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Locale_ptr(__x: *mut *mut Locale, __y: *mut *mut Locale) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UMemory_ptr(__x: *mut *mut UMemory, __y: *mut *mut UMemory) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UnicodeString_ptr(__x: *mut *mut UnicodeString, __y: *mut *mut UnicodeString) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i32_ptr_ptr(__x: *mut *mut *mut i32, __y: *mut *mut *mut i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i32_ptr(__x: *mut *mut i32, __y: *mut *mut i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_isize_ptr(__x: *mut *mut isize, __y: *mut *mut isize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_isize(__x: *mut isize, __y: *mut isize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i16(__x: *mut i16, __y: *mut i16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i8(__x: *mut i8, __y: *mut i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___empty_state_i8_ptr(__x: *mut *mut __empty_state_i8, __y: *mut *mut __empty_state_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___policy_storage(__x: *mut __policy_storage, __y: *mut __policy_storage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c9fe(__x: *mut *mut __hash_node_base_0443, __y: *mut *mut __hash_node_base_0443) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___shared_weak_count_ptr(__x: *mut *mut __shared_weak_count, __y: *mut *mut __shared_weak_count) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___state_i8_ptr_ptr(__x: *mut *mut *mut __state_i8, __y: *mut *mut *mut __state_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___state_i8_ptr(__x: *mut *mut __state_i8, __y: *mut *mut __state_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_cf9f(
    __x: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    __y: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_aba2(
    __x: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    __y: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_csub_match_ptr(__x: *mut *mut csub_match, __y: *mut *mut csub_match) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_8973(__x: *mut default_delete_map_u32_WireBytesRef, __y: *mut default_delete_map_u32_WireBytesRef) {}

#[inline]
pub unsafe fn swap_8689(__x: *mut default_delete_ConsumedPreparseData, __y: *mut default_delete_ConsumedPreparseData) {}

#[inline]
pub unsafe fn swap_89ca(__x: *mut default_delete_Utf16CharacterStream, __y: *mut default_delete_Utf16CharacterStream) {}

#[inline]
pub unsafe fn swap_default_delete_WasmCode(__x: *mut default_delete_WasmCode, __y: *mut default_delete_WasmCode) {}

#[inline]
pub unsafe fn swap_default_delete_DomainDispatcher(
    __x: *mut default_delete_DomainDispatcher,
    __y: *mut default_delete_DomainDispatcher,
) {
}

#[inline]
pub unsafe fn swap_equal_to_NativeModule_ptr(__x: *mut equal_to_NativeModule_ptr, __y: *mut equal_to_NativeModule_ptr) {
    let t = *__x;
    equal_to_NativeModule_ptr::op_assign(__x, *__y);
    equal_to_NativeModule_ptr::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_hash_NativeModule_ptr(__x: *mut hash_NativeModule_ptr, __y: *mut hash_NativeModule_ptr) {
    let t = *__x;
    hash_NativeModule_ptr::op_assign(__x, *__y);
    hash_NativeModule_ptr::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_less_usize(__x: *mut less_usize, __y: *mut less_usize) {
    let t = *__x;
    less_usize::op_assign(__x, *__y);
    less_usize::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_less_Segment(__x: *mut __Cr_less_Segment_8b330, __y: *mut __Cr_less_Segment_8b330) {
    let t = *__x;
    __Cr_less_Segment_8b330::op_assign(__x, *__y);
    __Cr_less_Segment_8b330::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_map_u32_WireBytesRef_ptr(__x: *mut *mut map_u32_WireBytesRef, __y: *mut *mut map_u32_WireBytesRef) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i8_i8_ptr(__x: *mut *mut pair_i8_i8, __y: *mut *mut pair_i8_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_const_i8_ptr_i32_ptr(
    __x: *mut *mut pair_const_i8_ptr_i32,
    __y: *mut *mut pair_const_i8_ptr_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4a2f(
    __x: *mut *mut *mut pair_const_PendingAssessment_ptr_i32,
    __y: *mut *mut *mut pair_const_PendingAssessment_ptr_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7b1e(
    __x: *mut *mut pair_const_void_ptr_const_void_ptr,
    __y: *mut *mut pair_const_void_ptr_const_void_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_i32_ptr(__x: *mut *mut pair_i32_i32, __y: *mut *mut pair_i32_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_usize_ptr(__x: *mut *mut pair_i32_usize, __y: *mut *mut pair_i32_usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_Label_ptr_ptr(__x: *mut *mut pair_i32_Label_ptr, __y: *mut *mut pair_i32_Label_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_ValueNode_ptr_ptr(
    __x: *mut *mut pair_i32_ValueNode_ptr,
    __y: *mut *mut pair_i32_ValueNode_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_String16_ptr(__x: *mut *mut pair_i32_String16, __y: *mut *mut pair_i32_String16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_i32_V8StackTraceId_ptr_ptr(
    __x: *mut *mut *mut pair_i32_V8StackTraceId,
    __y: *mut *mut *mut pair_i32_V8StackTraceId,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_bbc4(__x: *mut *mut pair_9527, __y: *mut *mut pair_9527) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fe7a(
    __x: *mut *mut pair_shared_ptr_NativeModule_bool,
    __y: *mut *mut pair_shared_ptr_NativeModule_bool,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c1be(
    __x: *mut *mut pair_span_const_u8_span_const_u8,
    __y: *mut *mut pair_span_const_u8_span_const_u8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c903(__x: *mut *mut pair_span_const_u8_f2cd, __y: *mut *mut pair_span_const_u8_f2cd) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_f64_ptr(__x: *mut *mut pair_string_f64, __y: *mut *mut pair_string_f64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_string_ptr(__x: *mut *mut pair_string_string, __y: *mut *mut pair_string_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_u8_ptr(__x: *mut *mut pair_u32_u8, __y: *mut *mut pair_u32_u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_u32_ptr(__x: *mut *mut pair_u32_u32, __y: *mut *mut pair_u32_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_CallTargetVector_ptr(
    __x: *mut *mut pair_u32_CallTargetVector,
    __y: *mut *mut pair_u32_CallTargetVector,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_120b(
    __x: *mut *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __y: *mut *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0339(
    __x: *mut *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
    __y: *mut *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_WellKnownImport_ptr(
    __x: *mut *mut pair_u32_WellKnownImport,
    __y: *mut *mut pair_u32_WellKnownImport,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_pair_fn_void_ptr_ptr_pair_fn_void_ptr_ptr_ref_pair_fn_void_ptr_ptr_r_f5678(
    __x: *mut *mut __Cr_pair_fn_void_ptr_0232b,
    __y: *mut *mut __Cr_pair_fn_void_ptr_0232b,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_const_i8_ptr_ptr(
    __x: *mut *mut pair_usize_const_i8_ptr,
    __y: *mut *mut pair_usize_const_i8_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_u32_ptr(__x: *mut *mut pair_usize_u32, __y: *mut *mut pair_usize_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_usize_ptr_ptr(
    __x: *mut *mut *mut pair_usize_usize,
    __y: *mut *mut *mut pair_usize_usize,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_usize_ptr(__x: *mut *mut pair_usize_usize, __y: *mut *mut pair_usize_usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_NormalPage_ptr_ptr(
    __x: *mut *mut pair_usize_NormalPage_ptr,
    __y: *mut *mut pair_usize_NormalPage_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2ffa(
    __x: *mut *mut pair_Global_Context_const_i8_ptr,
    __y: *mut *mut pair_Global_Context_const_i8_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_JSDispatchHandle_u16_ptr(
    __x: *mut *mut pair_JSDispatchHandle_u16,
    __y: *mut *mut pair_JSDispatchHandle_u16,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c0b1(
    __x: *mut *mut pair_Node_ptr_PendingPhantomCallback,
    __y: *mut *mut pair_Node_ptr_PendingPhantomCallback,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7aef(__x: *mut *mut pair_41d9, __y: *mut *mut pair_41d9) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f0e2(
    __x: *mut *mut pair_Handle_Object_Handle_Object,
    __y: *mut *mut pair_Handle_Object_Handle_Object,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d8f7(__x: *mut *mut pair_a11d, __y: *mut *mut pair_a11d) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b0d8(
    __x: *mut *mut pair_Handle_String__Handle_Object,
    __y: *mut *mut pair_Handle_String__Handle_Object,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_dc4c(__x: *mut *mut pair_Literal_ptr_f5fa, __y: *mut *mut pair_Literal_ptr_f5fa) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f5e7(__x: *mut *mut pair_Literal_ptr_7e99, __y: *mut *mut pair_Literal_ptr_7e99) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_75be(
    __x: *mut *mut pair_ParallelWorkItem_MutablePage_ptr,
    __y: *mut *mut pair_ParallelWorkItem_MutablePage_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_Tagged_String__i32_ptr_ptr(
    __x: *mut *mut *mut pair_Tagged_String__i32,
    __y: *mut *mut *mut pair_Tagged_String__i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3e22(__x: *mut *mut pair_Variable_ptr_Variable_ptr, __y: *mut *mut pair_Variable_ptr_Variable_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_VariableProxy_ptr_i32_ptr(
    __x: *mut *mut pair_VariableProxy_ptr_i32,
    __y: *mut *mut pair_VariableProxy_ptr_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_Phi_ptr_Key_ptr(__x: *mut *mut pair_Phi_ptr_Key, __y: *mut *mut pair_Phi_ptr_Key) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1205(
    __x: *mut *mut *mut pair_Nestability_unique_ptr_Task,
    __y: *mut *mut *mut pair_Nestability_unique_ptr_Task,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b52e(__x: *mut *mut pair_String16_5977, __y: *mut *mut pair_String16_5977) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_pair_fn_void_ptr_ptr_pair_fn_void_ptr_ptr_ref_pair_fn_void_ptr_ptr_r_4e4af(
    __x: *mut *mut __Cr_pair_fn_void_ptr_b2c61,
    __y: *mut *mut __Cr_pair_fn_void_ptr_b2c61,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_fn_void_ptr_ptr_ptr(
    __x: *mut *mut *mut __Cr_pair_fn_void_ptr_77475,
    __y: *mut *mut *mut __Cr_pair_fn_void_ptr_77475,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_pair_fn_void_ptr_ptr_pair_fn_void_ptr_ptr_ref_pair_fn_void_ptr_ptr_r_8319b(
    __x: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __y: *mut *mut __Cr_pair_fn_void_ptr_77475,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_BackingStore_ptr_shared_ptr_BackingStore_ptr_ref_shared_ptr_Back_89bd9(
    __x: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
    __y: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_Global_Value_ptr(
    __x: *mut *mut shared_ptr_Global_Value,
    __y: *mut *mut shared_ptr_Global_Value,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_BackingStore_ptr_shared_ptr_BackingStore_ptr_ref_shared_ptr_Back_5dfb8(
    __x: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
    __y: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_NativeModule_ptr(
    __x: *mut *mut shared_ptr_NativeModule,
    __y: *mut *mut shared_ptr_NativeModule,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_SectionBuffer_ptr(
    __x: *mut *mut shared_ptr_SectionBuffer,
    __y: *mut *mut shared_ptr_SectionBuffer,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_AsyncStackTrace_ptr(
    __x: *mut *mut shared_ptr_AsyncStackTrace,
    __y: *mut *mut shared_ptr_AsyncStackTrace,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_V8DebuggerScript_ptr(
    __x: *mut *mut shared_ptr_V8DebuggerScript,
    __y: *mut *mut shared_ptr_V8DebuggerScript,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_span_const_i8_ptr(__x: *mut *mut span_const_i8, __y: *mut *mut span_const_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_span_const_u8(__x: *mut span_const_u8, __y: *mut span_const_u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ssub_match_ptr(__x: *mut *mut ssub_match, __y: *mut *mut ssub_match) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_ptr(__x: *mut *mut string, __y: *mut *mut string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_view_ptr(__x: *mut *mut string_view, __y: *mut *mut string_view) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_u32_u32_u32_ptr(__x: *mut *mut tuple_u32_u32_u32, __y: *mut *mut tuple_u32_u32_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_Flag_ptr_Flag_ptr_ptr(
    __x: *mut *mut tuple_Flag_ptr_Flag_ptr,
    __y: *mut *mut tuple_Flag_ptr_Flag_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7676(
    __x: *mut *mut tuple_Tagged_HeapObject_SlotType_usize,
    __y: *mut *mut tuple_Tagged_HeapObject_SlotType_usize,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_i8_array_ptr(__x: *mut *mut unique_ptr_i8_array, __y: *mut *mut unique_ptr_i8_array) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_BaseSpace_ptr(__x: *mut *mut unique_ptr_BaseSpace, __y: *mut *mut unique_ptr_BaseSpace) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2ffb(
    __x: *mut *mut unique_ptr_array_PersistentNode_256,
    __y: *mut *mut unique_ptr_array_PersistentNode_256,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Node_ptr(__x: *mut *mut unique_ptr_Node, __y: *mut *mut unique_ptr_Node) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_IdleTask_ptr_ptr(
    __x: *mut *mut *mut unique_ptr_IdleTask,
    __y: *mut *mut *mut unique_ptr_IdleTask,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Task_ptr_ptr(
    __x: *mut *mut *mut __Cr_unique_ptr_Task_abff1,
    __y: *mut *mut *mut __Cr_unique_ptr_Task_abff1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Task_ptr(
    __x: *mut *mut __Cr_unique_ptr_Task_abff1,
    __y: *mut *mut __Cr_unique_ptr_Task_abff1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_ParallelItem_ptr(
    __x: *mut *mut unique_ptr_ParallelItem,
    __y: *mut *mut unique_ptr_ParallelItem,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_TaskState_ptr(__x: *mut *mut unique_ptr_TaskState, __y: *mut *mut unique_ptr_TaskState) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_CpuProfile_ptr(
    __x: *mut *mut unique_ptr_CpuProfile,
    __y: *mut *mut unique_ptr_CpuProfile,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Evacuator_ptr(__x: *mut *mut unique_ptr_Evacuator, __y: *mut *mut unique_ptr_Evacuator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_HeapSnapshot_ptr(
    __x: *mut *mut unique_ptr_HeapSnapshot,
    __y: *mut *mut unique_ptr_HeapSnapshot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Scavenger_ptr(__x: *mut *mut unique_ptr_Scavenger, __y: *mut *mut unique_ptr_Scavenger) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_BlockVector_ptr(
    __x: *mut *mut unique_ptr_BlockVector,
    __y: *mut *mut unique_ptr_BlockVector,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6c5d(
    __x: *mut *mut *mut unique_ptr_TurbofanCompilationJob,
    __y: *mut *mut *mut unique_ptr_TurbofanCompilationJob,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1145(
    __x: *mut *mut unique_ptr_TurbofanCompilationJob,
    __y: *mut *mut unique_ptr_TurbofanCompilationJob,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_UpdatingItem_ptr(
    __x: *mut *mut unique_ptr_UpdatingItem,
    __y: *mut *mut unique_ptr_UpdatingItem,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9421(
    __x: *mut *mut *mut unique_ptr_DelayedEventBase,
    __y: *mut *mut *mut unique_ptr_DelayedEventBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_QueueImpl_ptr(__x: *mut *mut unique_ptr_QueueImpl, __y: *mut *mut unique_ptr_QueueImpl) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_AsyncCompileJob_ptr(
    __x: *mut *mut unique_ptr_AsyncCompileJob,
    __y: *mut *mut unique_ptr_AsyncCompileJob,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_105b(
    __x: *mut *mut unique_ptr_CompilationEventCallback,
    __y: *mut *mut unique_ptr_CompilationEventCallback,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_StackMemory_ptr(
    __x: *mut *mut unique_ptr_StackMemory,
    __y: *mut *mut unique_ptr_StackMemory,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_WasmCode_ptr(__x: *mut *mut unique_ptr_WasmCode, __y: *mut *mut unique_ptr_WasmCode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_WorkerThread_ptr(
    __x: *mut *mut unique_ptr_WorkerThread,
    __y: *mut *mut unique_ptr_WorkerThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_TraceBufferChunk_ptr(
    __x: *mut *mut unique_ptr_TraceBufferChunk,
    __y: *mut *mut unique_ptr_TraceBufferChunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9b0f(
    __x: *mut *mut *mut unique_ptr_V8ConsoleMessage,
    __y: *mut *mut *mut unique_ptr_V8ConsoleMessage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_V8DebuggerScript_ptr(
    __x: *mut *mut unique_ptr_V8DebuggerScript,
    __y: *mut *mut unique_ptr_V8DebuggerScript,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Inspectable_ptr(
    __x: *mut *mut unique_ptr_Inspectable,
    __y: *mut *mut unique_ptr_Inspectable,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_SearchMatch_ptr_unique_ptr_SearchMatch_ptr_ref_unique_ptr_Searc_390b1(
    __x: *mut *mut __Cr_unique_ptr_SearchMatch_25ae3,
    __y: *mut *mut __Cr_unique_ptr_SearchMatch_25ae3,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_BreakLocation_ptr(
    __x: *mut *mut unique_ptr_BreakLocation,
    __y: *mut *mut unique_ptr_BreakLocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_CallFrame_ptr_unique_ptr_CallFrame_ptr_ref_unique_ptr_CallFra_deb82(
    __x: *mut *mut __Cr_unique_ptr_CallFrame_bd9ae,
    __y: *mut *mut __Cr_unique_ptr_CallFrame_bd9ae,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_DebugSymbols_ptr(
    __x: *mut *mut unique_ptr_DebugSymbols,
    __y: *mut *mut unique_ptr_DebugSymbols,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Location_ptr(__x: *mut *mut unique_ptr_Location, __y: *mut *mut unique_ptr_Location) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_LocationRange_ptr(
    __x: *mut *mut unique_ptr_LocationRange,
    __y: *mut *mut unique_ptr_LocationRange,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e943(__x: *mut *mut unique_ptr_ResolvedBreakpoint, __y: *mut *mut unique_ptr_ResolvedBreakpoint) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Scope_ptr(__x: *mut *mut unique_ptr_Scope, __y: *mut *mut unique_ptr_Scope) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_ScriptPosition_ptr(
    __x: *mut *mut unique_ptr_ScriptPosition,
    __y: *mut *mut unique_ptr_ScriptPosition,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_SearchMatch_ptr_unique_ptr_SearchMatch_ptr_ref_unique_ptr_Searc_fb984(
    __x: *mut *mut __Cr_unique_ptr_SearchMatch_f5056,
    __y: *mut *mut __Cr_unique_ptr_SearchMatch_f5056,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d310(
    __x: *mut *mut unique_ptr_CollectGarbageCallback,
    __y: *mut *mut unique_ptr_CollectGarbageCallback,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_34b8(
    __x: *mut *mut unique_ptr_SamplingHeapProfileNode,
    __y: *mut *mut unique_ptr_SamplingHeapProfileNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_225e(
    __x: *mut *mut unique_ptr_SamplingHeapProfileSample,
    __y: *mut *mut unique_ptr_SamplingHeapProfileSample,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_CoverageRange_ptr(
    __x: *mut *mut unique_ptr_CoverageRange,
    __y: *mut *mut unique_ptr_CoverageRange,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_FunctionCoverage_ptr(
    __x: *mut *mut unique_ptr_FunctionCoverage,
    __y: *mut *mut unique_ptr_FunctionCoverage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_PositionTickInfo_ptr(
    __x: *mut *mut unique_ptr_PositionTickInfo,
    __y: *mut *mut unique_ptr_PositionTickInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_ProfileNode_ptr(
    __x: *mut *mut unique_ptr_ProfileNode,
    __y: *mut *mut unique_ptr_ProfileNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_ScriptCoverage_ptr(
    __x: *mut *mut unique_ptr_ScriptCoverage,
    __y: *mut *mut unique_ptr_ScriptCoverage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_CallArgument_ptr(
    __x: *mut *mut unique_ptr_CallArgument,
    __y: *mut *mut unique_ptr_CallArgument,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_CallFrame_ptr_unique_ptr_CallFrame_ptr_ref_unique_ptr_CallFra_32ec6(
    __x: *mut *mut __Cr_unique_ptr_CallFrame_2b440,
    __y: *mut *mut __Cr_unique_ptr_CallFrame_2b440,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_EntryPreview_ptr(
    __x: *mut *mut unique_ptr_EntryPreview,
    __y: *mut *mut unique_ptr_EntryPreview,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_54d7(
    __x: *mut *mut unique_ptr_InternalPropertyDescriptor,
    __y: *mut *mut unique_ptr_InternalPropertyDescriptor,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0b10(
    __x: *mut *mut unique_ptr_PrivatePropertyDescriptor,
    __y: *mut *mut unique_ptr_PrivatePropertyDescriptor,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_aa45(
    __x: *mut *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __y: *mut *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_PropertyPreview_ptr(
    __x: *mut *mut unique_ptr_PropertyPreview,
    __y: *mut *mut unique_ptr_PropertyPreview,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_RemoteObject_ptr(
    __x: *mut *mut __Cr_unique_ptr_RemoteObject_46b3c,
    __y: *mut *mut __Cr_unique_ptr_RemoteObject_46b3c,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_Domain_ptr_unique_ptr_Domain_ptr_ref_unique_ptr_Domain_ptr_ac521(
    __x: *mut *mut __Cr_unique_ptr_Domain_c2cac,
    __y: *mut *mut __Cr_unique_ptr_Domain_c2cac,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_unique_ptr_Domain_ptr_unique_ptr_Domain_ptr_ref_unique_ptr_Domain_ptr_8d4b5(
    __x: *mut *mut __Cr_unique_ptr_Domain_886c1,
    __y: *mut *mut __Cr_unique_ptr_Domain_886c1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Value_ptr(__x: *mut *mut unique_ptr_Value, __y: *mut *mut unique_ptr_Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_eba7(__x: *mut *mut unordered_map_9342, __y: *mut *mut unordered_map_9342) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c091(__x: *mut *mut variant_HistogramUpdate_4b84, __y: *mut *mut variant_HistogramUpdate_4b84) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_u8_ptr(__x: *mut *mut vector_u8, __y: *mut *mut vector_u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Part_ptr(__x: *mut *mut vector_Part, __y: *mut *mut vector_Part) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4883(
    __x: *mut *mut *mut vector_DeserializationUnit,
    __y: *mut *mut *mut vector_DeserializationUnit,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_ValueType_ptr(__x: *mut *mut vector_ValueType, __y: *mut *mut vector_ValueType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_weak_ptr_NativeModule_ptr(
    __x: *mut *mut weak_ptr_NativeModule,
    __y: *mut *mut weak_ptr_NativeModule,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PlainTime_ptr(__x: *mut *mut PlainTime, __y: *mut *mut PlainTime) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_u8_ptr(__x: *mut *mut u8, __y: *mut *mut u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_u8(__x: *mut u8, __y: *mut u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_u32_ptr(__x: *mut *mut u32, __y: *mut *mut u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_usize_ptr_ptr(__x: *mut *mut *mut usize, __y: *mut *mut *mut usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_u16_ptr_u16_ptr_ref_u16_ptr_ref_41_ce8e8(__x: *mut *mut u16, __y: *mut *mut u16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_u16(__x: *mut u16, __y: *mut u16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Allocation_ptr(
    __x: *mut *mut AllocationProfile_Allocation,
    __y: *mut *mut AllocationProfile_Allocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_ptr_Node_ptr_ptr_ref_Node_ptr_ptr_ref_41_ffac6(
    __x: *mut *mut *mut AllocationProfile_Node,
    __y: *mut *mut *mut AllocationProfile_Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Sample_ptr(__x: *mut *mut AllocationProfile_Sample, __y: *mut *mut AllocationProfile_Sample) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_e091c(
    __x: *mut *mut Allocator,
    __y: *mut *mut Allocator,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_7c798(
    __x: *mut *mut ArrayBuffer_Allocator,
    __y: *mut *mut ArrayBuffer_Allocator,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CompiledWasmModule_ptr(__x: *mut *mut CompiledWasmModule, __y: *mut *mut CompiledWasmModule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CpuProfileDeoptFrame_ptr(__x: *mut *mut CpuProfileDeoptFrame, __y: *mut *mut CpuProfileDeoptFrame) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CpuProfileDeoptInfo_ptr(__x: *mut *mut CpuProfileDeoptInfo, __y: *mut *mut CpuProfileDeoptInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_ArrayBuffer_ptr(__x: *mut *mut Global_ArrayBuffer, __y: *mut *mut Global_ArrayBuffer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_Object_ptr(__x: *mut *mut Global_Object, __y: *mut *mut Global_Object) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_String__ptr(__x: *mut *mut Global_String_, __y: *mut *mut Global_String_) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_Script_ptr(__x: *mut *mut v8_Global_Script_12db9, __y: *mut *mut v8_Global_Script_12db9) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapStatsUpdate_ptr(__x: *mut *mut HeapStatsUpdate, __y: *mut *mut HeapStatsUpdate) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_line_info_t_ptr(__x: *mut *mut JitCodeEvent_line_info_t, __y: *mut *mut JitCodeEvent_line_info_t) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Local_Value_ptr(__x: *mut *mut Local_Value, __y: *mut *mut Local_Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MemoryRange_ptr(__x: *mut *mut MemoryRange, __y: *mut *mut MemoryRange) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PageAllocator_ptr(__x: *mut *mut PageAllocator, __y: *mut *mut PageAllocator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_8ea63(
    __x: *mut *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __y: *mut *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StartupData_ptr(__x: *mut *mut StartupData, __y: *mut *mut StartupData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TaskRunner_ptr(__x: *mut *mut TaskRunner, __y: *mut *mut TaskRunner) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmStreaming_ptr(__x: *mut *mut WasmStreaming, __y: *mut *mut WasmStreaming) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AddressRegion_ptr(__x: *mut *mut AddressRegion, __y: *mut *mut AddressRegion) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_5538(__x: *mut *mut DiscriminatedUnion_f0d8, __y: *mut *mut DiscriminatedUnion_f0d8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JSDispatchHandle_ptr(__x: *mut *mut JSDispatchHandle, __y: *mut *mut JSDispatchHandle) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UniqueArray_i8_ptr(__x: *mut *mut UniqueArray_i8, __y: *mut *mut UniqueArray_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UniqueArray_const_u8_ptr(__x: *mut *mut UniqueArray_const_u8, __y: *mut *mut UniqueArray_const_u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UniqueArray_CallSiteFeedback(
    __x: *mut UniqueArray_CallSiteFeedback,
    __y: *mut UniqueArray_CallSiteFeedback,
) {
    let mut t = rt::room!(UniqueArray_CallSiteFeedback);
    UniqueArray_CallSiteFeedback::ctor_CallSiteFeedback(&raw mut t, __x);
    let ___t = rt::guard(&raw mut t);
    UniqueArray_CallSiteFeedback::op_assign_CallSiteFeedback(__x, __y);
    UniqueArray_CallSiteFeedback::op_assign_CallSiteFeedback(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Vector_const_i8_ptr(__x: *mut *mut Vector_const_i8, __y: *mut *mut Vector_const_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Vector_const_UseInterval(__x: *mut Vector_const_UseInterval, __y: *mut Vector_const_UseInterval) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Vector_Block_ptr(__x: *mut Vector_Block_ptr, __y: *mut Vector_Block_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Digits(__x: *mut Digits, __y: *mut Digits) {
    let mut t = *__x;
    Digits::op_assign(__x, __y);
    Digits::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn __Cr_swap_BreakLocation_ptr_BreakLocation_ptr_ref_BreakLocation_ptr_ref_41_7a7d8(
    __x: *mut *mut BreakLocation,
    __y: *mut *mut BreakLocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DebugSymbols_ptr(__x: *mut *mut WasmScript_DebugSymbols, __y: *mut *mut WasmScript_DebugSymbols) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ParallelItem_ptr_ptr(__x: *mut *mut *mut ParallelItem, __y: *mut *mut *mut ParallelItem) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Part_ptr(__x: *mut *mut Part, __y: *mut *mut Part) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PatternData_ptr(__x: *mut *mut PatternData, __y: *mut *mut PatternData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PatternItem_ptr(__x: *mut *mut PatternItem, __y: *mut *mut PatternItem) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SharedFunctionInfoAndCount_ptr(
    __x: *mut *mut SharedFunctionInfoAndCount,
    __y: *mut *mut SharedFunctionInfoAndCount,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SharedFunctionInfoAndCount(
    __x: *mut SharedFunctionInfoAndCount,
    __y: *mut SharedFunctionInfoAndCount,
) {
    let mut t = *__x;
    SharedFunctionInfoAndCount::op_assign(__x, __y);
    SharedFunctionInfoAndCount::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_AllocationObserverCounter_ptr(
    __x: *mut *mut AllocationCounter_AllocationObserverCounter,
    __y: *mut *mut AllocationCounter_AllocationObserverCounter,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AllocationTraceNode_ptr_ptr(
    __x: *mut *mut *mut AllocationTraceNode,
    __y: *mut *mut *mut AllocationTraceNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FunctionInfo_ptr_ptr(
    __x: *mut *mut *mut AllocationTracker_FunctionInfo,
    __y: *mut *mut *mut AllocationTracker_FunctionInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NewCompiledDataForCachedSfi_ptr(
    __x: *mut *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
    __y: *mut *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BackingStore_ptr(__x: *mut *mut BackingStore, __y: *mut *mut BackingStore) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_BreakLocation_ptr_BreakLocation_ptr_ref_BreakLocation_ptr_ref_41_0f46c(
    __x: *mut *mut crate::src::debug::debug::BreakLocation,
    __y: *mut *mut crate::src::debug::debug::BreakLocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BreakLocation(
    __x: *mut crate::src::debug::debug::BreakLocation,
    __y: *mut crate::src::debug::debug::BreakLocation,
) {
    let mut t = *__x;
    crate::src::debug::debug::BreakLocation::op_assign(__x, __y);
    crate::src::debug::debug::BreakLocation::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Builtin_ptr(__x: *mut *mut Builtin, __y: *mut *mut Builtin) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinDensitySlot_ptr(
    __x: *mut *mut BuiltinsSorter_BuiltinDensitySlot,
    __y: *mut *mut BuiltinsSorter_BuiltinDensitySlot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinDensitySlot(
    __x: *mut BuiltinsSorter_BuiltinDensitySlot,
    __y: *mut BuiltinsSorter_BuiltinDensitySlot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_1c1f5(
    __x: *mut *mut ChunkedStream_u8_Chunk,
    __y: *mut *mut ChunkedStream_u8_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_9efd1(
    __x: *mut *mut ChunkedStream_u16_Chunk,
    __y: *mut *mut ChunkedStream_u16_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Cluster_ptr_ptr(__x: *mut *mut *mut Cluster, __y: *mut *mut *mut Cluster) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Cluster_ptr(__x: *mut *mut Cluster, __y: *mut *mut Cluster) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CodeCommentEntry_ptr(__x: *mut *mut CodeCommentEntry, __y: *mut *mut CodeCommentEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CodeEntry_ptr_ptr(__x: *mut *mut *mut CodeEntry, __y: *mut *mut *mut CodeEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CodeEntryAndPosition_ptr(__x: *mut *mut CodeEntryAndPosition, __y: *mut *mut CodeEntryAndPosition) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CompilationStatistics_ptr(
    __x: *mut *mut CompilationStatistics,
    __y: *mut *mut CompilationStatistics,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConsumedPreparseData_ptr(__x: *mut *mut ConsumedPreparseData, __y: *mut *mut ConsumedPreparseData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ContextWorklistPair_ptr(__x: *mut *mut ContextWorklistPair, __y: *mut *mut ContextWorklistPair) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Counters_ptr(__x: *mut *mut Counters, __y: *mut *mut Counters) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CoverageBlock_ptr(__x: *mut *mut CoverageBlock, __y: *mut *mut CoverageBlock) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CoverageBlock(__x: *mut CoverageBlock, __y: *mut CoverageBlock) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CoverageFunction_ptr(__x: *mut *mut CoverageFunction, __y: *mut *mut CoverageFunction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CoverageScript_ptr(__x: *mut *mut CoverageScript, __y: *mut *mut CoverageScript) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SampleInfo_ptr_ptr(
    __x: *mut *mut *mut CpuProfile_SampleInfo,
    __y: *mut *mut *mut CpuProfile_SampleInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ContextChainElement_ptr(
    __x: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __y: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeferredFinalizationJobData_ptr(
    __x: *mut *mut DeferredFinalizationJobData,
    __y: *mut *mut DeferredFinalizationJobData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeoptimizationLiteral_ptr_ptr(
    __x: *mut *mut *mut DeoptimizationLiteral,
    __y: *mut *mut *mut DeoptimizationLiteral,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ValueToMaterialize_ptr(
    __x: *mut *mut Deoptimizer_ValueToMaterialize,
    __y: *mut *mut Deoptimizer_ValueToMaterialize,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_UnresolvedForwardRef_ptr_UnresolvedForwardRef_ptr_ref_UnresolvedForwardR_93880(
    __x: *mut *mut Deserializer_Isolate_UnresolvedForwardRef,
    __y: *mut *mut Deserializer_Isolate_UnresolvedForwardRef,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_UnresolvedForwardRef_ptr_UnresolvedForwardRef_ptr_ref_UnresolvedForwardR_e3157(
    __x: *mut *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
    __y: *mut *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_835a(
    __x: *mut *mut DirectHandleUnchecked_AccessorInfo,
    __y: *mut *mut DirectHandleUnchecked_AccessorInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_eb80(
    __x: *mut *mut DirectHandleUnchecked_AccessorPair,
    __y: *mut *mut DirectHandleUnchecked_AccessorPair,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DirectHandleUnchecked_BigInt_ptr(
    __x: *mut *mut DirectHandleUnchecked_BigInt,
    __y: *mut *mut DirectHandleUnchecked_BigInt,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d6db(
    __x: *mut *mut DirectHandleUnchecked_ExposedTrustedObject,
    __y: *mut *mut DirectHandleUnchecked_ExposedTrustedObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0d08(
    __x: *mut *mut DirectHandleUnchecked_FeedbackCell,
    __y: *mut *mut DirectHandleUnchecked_FeedbackCell,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a574(
    __x: *mut *mut DirectHandleUnchecked_FeedbackVector,
    __y: *mut *mut DirectHandleUnchecked_FeedbackVector,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e270(
    __x: *mut *mut DirectHandleUnchecked_FunctionTemplateInfo,
    __y: *mut *mut DirectHandleUnchecked_FunctionTemplateInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ebac(
    __x: *mut *mut DirectHandleUnchecked_HeapObject,
    __y: *mut *mut DirectHandleUnchecked_HeapObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_68ee(
    __x: *mut *mut DirectHandleUnchecked_InstructionStream,
    __y: *mut *mut DirectHandleUnchecked_InstructionStream,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d114(
    __x: *mut *mut DirectHandleUnchecked_InterceptorInfo,
    __y: *mut *mut DirectHandleUnchecked_InterceptorInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_11a0(
    __x: *mut *mut DirectHandleUnchecked_InternalizedString,
    __y: *mut *mut DirectHandleUnchecked_InternalizedString,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7603(
    __x: *mut *mut DirectHandleUnchecked_JSMessageObject,
    __y: *mut *mut DirectHandleUnchecked_JSMessageObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fe04(
    __x: *mut *mut DirectHandleUnchecked_JSPromise,
    __y: *mut *mut DirectHandleUnchecked_JSPromise,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c5ed(
    __x: *mut *mut DirectHandleUnchecked_JSReceiver,
    __y: *mut *mut DirectHandleUnchecked_JSReceiver,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DirectHandleUnchecked_Map_ptr(
    __x: *mut *mut DirectHandleUnchecked_Map,
    __y: *mut *mut DirectHandleUnchecked_Map,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DirectHandleUnchecked_Object_ptr(
    __x: *mut *mut DirectHandleUnchecked_Object,
    __y: *mut *mut DirectHandleUnchecked_Object,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DirectHandleUnchecked_Script_ptr(
    __x: *mut *mut DirectHandleUnchecked_Script,
    __y: *mut *mut DirectHandleUnchecked_Script,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4aa5(
    __x: *mut *mut DirectHandleUnchecked_SourceTextModule,
    __y: *mut *mut DirectHandleUnchecked_SourceTextModule,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1e0c(__x: *mut *mut DirectHandleUnchecked_String_, __y: *mut *mut DirectHandleUnchecked_String_) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_30c4(
    __x: *mut *mut DirectHandleUnchecked_WasmModuleObject,
    __y: *mut *mut DirectHandleUnchecked_WasmModuleObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e15d(
    __x: *mut *mut DirectHandleUnchecked_WasmTagObject,
    __y: *mut *mut DirectHandleUnchecked_WasmTagObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DirectHandleVector_AccessorPair(
    __x: *mut DirectHandleVector_AccessorPair,
    __y: *mut DirectHandleVector_AccessorPair,
) {
    let mut t = DirectHandleVector_AccessorPair::new(__x);
    let ___t = rt::guard(&raw mut t);
    DirectHandleVector_AccessorPair::op_assign(__x, __y);
    DirectHandleVector_AccessorPair::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ElementsKind_ptr(__x: *mut *mut ElementsKind, __y: *mut *mut ElementsKind) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Edge_ptr_Edge_ptr_ref_Edge_ptr_ref_41_7f055(
    __x: *mut *mut EmbedderGraphImpl_Edge,
    __y: *mut *mut EmbedderGraphImpl_Edge,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EntrySourceLocation_ptr(__x: *mut *mut EntrySourceLocation, __y: *mut *mut EntrySourceLocation) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExternalPointerSlot_ptr(__x: *mut *mut ExternalPointerSlot, __y: *mut *mut ExternalPointerSlot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_71a8(
    __x: *mut *mut FinalizeUnoptimizedCompilationData,
    __y: *mut *mut FinalizeUnoptimizedCompilationData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Flag_ptr_ptr(__x: *mut *mut *mut Flag, __y: *mut *mut *mut Flag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FrameSummary(__x: *mut FrameSummary, __y: *mut FrameSummary) {
    let mut t = *__x;
    let ___t = rt::guard(&raw mut t);
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FunctionLiteral_ptr_ptr(__x: *mut *mut *mut FunctionLiteral, __y: *mut *mut *mut FunctionLiteral) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_CallbackData_ptr_CallbackData_ptr_ref_CallbackData_ptr_ref_41_a201a(
    __x: *mut *mut GCCallbacks_CallbackData,
    __y: *mut *mut GCCallbacks_CallbackData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_CallbackData_ptr_CallbackData_ptr_ref_CallbackData_ptr_ref_41_d7b81(
    __x: *mut *mut GCCallbacksInSafepoint_CallbackData,
    __y: *mut *mut GCCallbacksInSafepoint_CallbackData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Event(__x: *mut GCTracer_Event, __y: *mut GCTracer_Event) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_ptr_Node_ptr_ptr_ref_Node_ptr_ptr_ref_41_187b0(
    __x: *mut *mut *mut GlobalHandles_Node,
    __y: *mut *mut *mut GlobalHandles_Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PendingPhantomCallback_ptr(
    __x: *mut *mut GlobalHandles_PendingPhantomCallback,
    __y: *mut *mut GlobalHandles_PendingPhantomCallback,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_BytecodeArray_ptr(__x: *mut *mut Handle_BytecodeArray, __y: *mut *mut Handle_BytecodeArray) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_Code_ptr(__x: *mut *mut Handle_Code, __y: *mut *mut Handle_Code) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_HeapObject_ptr(__x: *mut *mut Handle_HeapObject, __y: *mut *mut Handle_HeapObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_JSFunction_ptr(__x: *mut *mut Handle_JSFunction, __y: *mut *mut Handle_JSFunction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_JSObject_ptr(__x: *mut *mut Handle_JSObject, __y: *mut *mut Handle_JSObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_JSTypedArray_ptr(__x: *mut *mut Handle_JSTypedArray, __y: *mut *mut Handle_JSTypedArray) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_bbe0(
    __x: *mut *mut *mut Handle_InState_SourceTextModule_5_6,
    __y: *mut *mut *mut Handle_InState_SourceTextModule_5_6,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_NativeContext_ptr(__x: *mut *mut Handle_NativeContext, __y: *mut *mut Handle_NativeContext) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_Object_ptr(__x: *mut *mut Handle_Object, __y: *mut *mut Handle_Object) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_PrototypeInfo_ptr(__x: *mut *mut Handle_PrototypeInfo, __y: *mut *mut Handle_PrototypeInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_ScopeInfo_ptr(__x: *mut *mut Handle_ScopeInfo, __y: *mut *mut Handle_ScopeInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_Script_ptr(__x: *mut *mut Handle_Script, __y: *mut *mut Handle_Script) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_SharedFunctionInfo_ptr(
    __x: *mut *mut Handle_SharedFunctionInfo,
    __y: *mut *mut Handle_SharedFunctionInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_String_(__x: *mut Handle_String_, __y: *mut Handle_String_) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_TrustedObject_ptr_ptr(
    __x: *mut *mut *mut Handle_TrustedObject,
    __y: *mut *mut *mut Handle_TrustedObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_859e(__x: *mut *mut Handle_3ca6, __y: *mut *mut Handle_3ca6) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapEntry_ptr_ptr(__x: *mut *mut *mut HeapEntry, __y: *mut *mut *mut HeapEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapGraphEdge_ptr_ptr(__x: *mut *mut *mut HeapGraphEdge, __y: *mut *mut *mut HeapGraphEdge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b25d(
    __x: *mut *mut *mut HeapObjectAllocationTracker,
    __y: *mut *mut *mut HeapObjectAllocationTracker,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EntryInfo_ptr(__x: *mut *mut HeapObjectsMap_EntryInfo, __y: *mut *mut HeapObjectsMap_EntryInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TimeInterval_ptr(
    __x: *mut *mut HeapObjectsMap_TimeInterval,
    __y: *mut *mut HeapObjectsMap_TimeInterval,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IsCompiledScope_ptr(__x: *mut *mut IsCompiledScope, __y: *mut *mut IsCompiledScope) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Isolate_ptr_ptr(__x: *mut *mut *mut Isolate, __y: *mut *mut *mut Isolate) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_JsonContinuation_ptr_JsonContinuation_ptr_ref_JsonContinuation_ptr_r_0f35f(
    __x: *mut *mut JsonParser_u8_JsonContinuation,
    __y: *mut *mut JsonParser_u8_JsonContinuation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_JsonContinuation_ptr_JsonContinuation_ptr_ref_JsonContinuation_ptr_r_48583(
    __x: *mut *mut JsonParser_u16_JsonContinuation,
    __y: *mut *mut JsonParser_u16_JsonContinuation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JumpInfo_ptr(
    __x: *mut *mut JumpOptimizationInfo_JumpInfo,
    __y: *mut *mut JumpOptimizationInfo_JumpInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JumpTableInfoEntry_ptr(__x: *mut *mut JumpTableInfoEntry, __y: *mut *mut JumpTableInfoEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LargePage_ptr_ptr(__x: *mut *mut *mut LargePage, __y: *mut *mut *mut LargePage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Job_ptr_ptr(
    __x: *mut *mut *mut LazyCompileDispatcher_Job,
    __y: *mut *mut *mut LazyCompileDispatcher_Job,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Array_ptr(__x: *mut *mut LocalUnchecked_Array, __y: *mut *mut LocalUnchecked_Array) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Context_ptr(
    __x: *mut *mut LocalUnchecked_Context,
    __y: *mut *mut LocalUnchecked_Context,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Message_ptr(
    __x: *mut *mut LocalUnchecked_Message,
    __y: *mut *mut LocalUnchecked_Message,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Module_ptr(
    __x: *mut *mut LocalUnchecked_Module,
    __y: *mut *mut LocalUnchecked_Module,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Name_ptr(__x: *mut *mut LocalUnchecked_Name, __y: *mut *mut LocalUnchecked_Name) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Value_ptr(__x: *mut *mut LocalUnchecked_Value, __y: *mut *mut LocalUnchecked_Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LogEventListener_ptr_ptr(
    __x: *mut *mut *mut LogEventListener,
    __y: *mut *mut *mut LogEventListener,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MachineType_ptr(__x: *mut *mut MachineType, __y: *mut *mut MachineType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PooledVirtualMemory_ptr(
    __x: *mut *mut MemoryPool_PooledVirtualMemory,
    __y: *mut *mut MemoryPool_PooledVirtualMemory,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MigrationObserver_ptr_ptr(
    __x: *mut *mut *mut MigrationObserver,
    __y: *mut *mut *mut MigrationObserver,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MutablePage_ptr_ptr(__x: *mut *mut *mut MutablePage, __y: *mut *mut *mut MutablePage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NormalPage_ptr_ptr_NormalPage_ptr_ptr_ref_NormalPage_ptr_ptr_ref_4_b5bce(
    __x: *mut *mut *mut crate::src::heap::normal_page::NormalPage,
    __y: *mut *mut *mut crate::src::heap::normal_page::NormalPage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NormalPage_ptr(
    __x: *mut *mut crate::src::heap::normal_page::NormalPage,
    __y: *mut *mut crate::src::heap::normal_page::NormalPage,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NumberFormatSpan_ptr(__x: *mut *mut NumberFormatSpan, __y: *mut *mut NumberFormatSpan) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NumberFormatSpan(__x: *mut NumberFormatSpan, __y: *mut NumberFormatSpan) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ObjectData_ptr_ObjectData_ptr_ref_ObjectData_ptr_ref_41_93ded(
    __x: *mut *mut ObjectStats_ObjectData,
    __y: *mut *mut ObjectStats_ObjectData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectData(__x: *mut ObjectStats_ObjectData, __y: *mut ObjectStats_ObjectData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InlinedFunctionHolder_ptr(
    __x: *mut *mut OptimizedCompilationInfo_InlinedFunctionHolder,
    __y: *mut *mut OptimizedCompilationInfo_InlinedFunctionHolder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Declaration_ptr_Declaration_ptr_ref_Declaration_ptr_ref_41_1e835(
    __x: *mut *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
    __y: *mut *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Declaration_ptr_Declaration_ptr_ref_Declaration_ptr_ref_41_80965(
    __x: *mut *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
    __y: *mut *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PerClientSafepointData_ptr(
    __x: *mut *mut PerClientSafepointData,
    __y: *mut *mut PerClientSafepointData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PinnedObjectEntry_ptr(__x: *mut *mut PinnedObjectEntry, __y: *mut *mut PinnedObjectEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PooledPage_ptr(__x: *mut *mut PooledPage, __y: *mut *mut PooledPage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Position_ptr(__x: *mut *mut Position, __y: *mut *mut Position) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PrivateMember_ptr(__x: *mut *mut PrivateMember, __y: *mut *mut PrivateMember) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ProfileNode_ptr_ptr_ProfileNode_ptr_ptr_ref_ProfileNode_ptr_ptr_ref_22879(
    __x: *mut *mut *mut ProfileNode,
    __y: *mut *mut *mut ProfileNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExternalPointerRegistryEntry_ptr(
    __x: *mut *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    __y: *mut *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TrustedPointerRegistryEntry_ptr(
    __x: *mut *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    __y: *mut *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ReadOnlyPage_ptr_ptr(__x: *mut *mut *mut ReadOnlyPage, __y: *mut *mut *mut ReadOnlyPage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CompressedEntry_ptr_ptr(
    __x: *mut *mut *mut SafepointTableBuilder_CompressedEntry,
    __y: *mut *mut *mut SafepointTableBuilder_CompressedEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_EntryBuilder_ptr_EntryBuilder_ptr_ref_EntryBuilder_ptr_ref_41_9eb93(
    __x: *mut *mut SafepointTableBuilder_EntryBuilder,
    __y: *mut *mut SafepointTableBuilder_EntryBuilder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Scope_ptr_ptr(__x: *mut *mut *mut Scope, __y: *mut *mut *mut Scope) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Segment_ptr_Segment_ptr_ref_Segment_ptr_ref_41_78c6d(
    __x: *mut *mut SegmentedTable_f810_Segment,
    __y: *mut *mut SegmentedTable_f810_Segment,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Segment_ptr_Segment_ptr_ref_Segment_ptr_ref_41_8e808(
    __x: *mut *mut SegmentedTable_63dc_Segment,
    __y: *mut *mut SegmentedTable_63dc_Segment,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Segment_ptr_Segment_ptr_ref_Segment_ptr_ref_41_088b8(
    __x: *mut *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
    __y: *mut *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Segment_ptr_Segment_ptr_ref_Segment_ptr_ref_41_6a475(
    __x: *mut *mut SegmentedTable_6649_Segment,
    __y: *mut *mut SegmentedTable_6649_Segment,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Stream_ptr(
    __x: *mut *mut SegmentsIterator_Segment_CompactionResult_Stream,
    __y: *mut *mut SegmentsIterator_Segment_CompactionResult_Stream,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_89c6(
    __x: *mut *mut SerializeEmbedderFieldsCallback,
    __y: *mut *mut SerializeEmbedderFieldsCallback,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BackrefLocation_ptr(
    __x: *mut *mut Serializer_BackrefLocation,
    __y: *mut *mut Serializer_BackrefLocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SerializableContext_ptr(
    __x: *mut *mut SnapshotCreatorImpl_SerializableContext,
    __y: *mut *mut SnapshotCreatorImpl_SerializableContext,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_48478(
    __x: *mut *mut *mut SnapshotData,
    __y: *mut *mut *mut SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourcePositionInfo_ptr(__x: *mut *mut SourcePositionInfo, __y: *mut *mut SourcePositionInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourcePositionTuple_ptr(
    __x: *mut *mut SourcePositionTable_SourcePositionTuple,
    __y: *mut *mut SourcePositionTable_SourcePositionTuple,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourceScopeInfo_ptr(__x: *mut *mut SourceScopeInfo, __y: *mut *mut SourceScopeInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourceScopeUse_ptr(__x: *mut *mut SourceScopeUse, __y: *mut *mut SourceScopeUse) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConcurrentMajorSweeper_ptr(
    __x: *mut *mut Sweeper_ConcurrentMajorSweeper,
    __y: *mut *mut Sweeper_ConcurrentMajorSweeper,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConcurrentMinorSweeper_ptr(
    __x: *mut *mut Sweeper_ConcurrentMinorSweeper,
    __y: *mut *mut Sweeper_ConcurrentMinorSweeper,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_0b4b5(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Boolean>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Boolean>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_8d5e3(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode_Boolean>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode_Boolean>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_0f943(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Object>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Object>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_9cf2b(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_String_>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_String_>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_261f3(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_UintPtrT>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_UintPtrT>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_6c70d(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Number>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Number>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_ba123(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode_Number>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode_Number>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_f481c(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Word32T>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Word32T>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_Context_ptr(__x: *mut *mut Tagged_Context, __y: *mut *mut Tagged_Context) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_HeapObject_ptr(__x: *mut *mut Tagged_HeapObject, __y: *mut *mut Tagged_HeapObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_Object_ptr(__x: *mut *mut Tagged_Object, __y: *mut *mut Tagged_Object) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_SharedFunctionInfo_ptr(
    __x: *mut *mut Tagged_SharedFunctionInfo,
    __y: *mut *mut Tagged_SharedFunctionInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_WeakArrayList_ptr(__x: *mut *mut Tagged_WeakArrayList, __y: *mut *mut Tagged_WeakArrayList) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TaggedImpl_1_usize_ptr(__x: *mut *mut TaggedImpl_1_usize, __y: *mut *mut TaggedImpl_1_usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TracedNodeBlock_ptr_ptr(__x: *mut *mut *mut TracedNodeBlock, __y: *mut *mut *mut TracedNodeBlock) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_iterator_ptr(__x: *mut *mut TranslatedFrame_iterator, __y: *mut *mut TranslatedFrame_iterator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectPosition_ptr(
    __x: *mut *mut TranslatedState_ObjectPosition,
    __y: *mut *mut TranslatedState_ObjectPosition,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TrustedPointerTableEntry_ptr_ptr(
    __x: *mut *mut *mut TrustedPointerTableEntry,
    __y: *mut *mut *mut TrustedPointerTableEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_67aa(
    __x: *mut *mut *mut *mut TurbofanCompilationJob,
    __y: *mut *mut *mut *mut TurbofanCompilationJob,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TurbofanCompilationJob_ptr(
    __x: *mut *mut TurbofanCompilationJob,
    __y: *mut *mut TurbofanCompilationJob,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypedSlot_ptr(__x: *mut *mut TypedSlots_TypedSlot, __y: *mut *mut TypedSlots_TypedSlot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Utf16CharacterStream_ptr(__x: *mut *mut Utf16CharacterStream, __y: *mut *mut Utf16CharacterStream) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_7739d(
    __x: *mut *mut Utf8ExternalStreamingStream_Chunk,
    __y: *mut *mut Utf8ExternalStreamingStream_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Variable_ptr_ptr(__x: *mut *mut *mut Variable, __y: *mut *mut *mut Variable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Variable_ptr(__x: *mut *mut Variable, __y: *mut *mut Variable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_VirtualMemory_ptr(__x: *mut *mut VirtualMemory, __y: *mut *mut VirtualMemory) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_XMMRegister(__x: *mut XMMRegister, __y: *mut XMMRegister) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MarkingItem_ptr(
    __x: *mut *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __y: *mut *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Zone_ptr_ptr(__x: *mut *mut *mut Zone, __y: *mut *mut *mut Zone) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Zone_ptr(__x: *mut *mut Zone, __y: *mut *mut Zone) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ZoneList_CharacterRange(__x: *mut ZoneList_CharacterRange, __y: *mut ZoneList_CharacterRange) {
    let mut t = rt::room!(ZoneList_CharacterRange);
    ZoneList_CharacterRange::ctor(&raw mut t, __x);
    ZoneList_CharacterRange::op_assign(__x, __y);
    ZoneList_CharacterRange::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_pair_i32_Node_ptr(
    __x: *mut ZoneVector_pair_i32_Node_ptr,
    __y: *mut ZoneVector_pair_i32_Node_ptr,
) {
    let mut t = rt::room!(ZoneVector_pair_i32_Node_ptr);
    ZoneVector_pair_i32_Node_ptr::ctor(&raw mut t, __x);
    ZoneVector_pair_i32_Node_ptr::op_assign(__x, __y);
    ZoneVector_pair_i32_Node_ptr::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_SourcePosition(__x: *mut ZoneVector_SourcePosition, __y: *mut ZoneVector_SourcePosition) {
    let mut t = rt::room!(ZoneVector_SourcePosition);
    ZoneVector_SourcePosition::ctor(&raw mut t, __x);
    ZoneVector_SourcePosition::op_assign(__x, __y);
    ZoneVector_SourcePosition::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_Instruction_ptr(
    __x: *mut ZoneVector_Instruction_ptr,
    __y: *mut ZoneVector_Instruction_ptr,
) {
    let mut t = rt::room!(ZoneVector_Instruction_ptr);
    ZoneVector_Instruction_ptr::ctor(&raw mut t, __x);
    ZoneVector_Instruction_ptr::op_assign(__x, __y);
    ZoneVector_Instruction_ptr::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_622b(
    __x: *mut *mut ZoneVector_InstructionBlock_ptr,
    __y: *mut *mut ZoneVector_InstructionBlock_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ZoneVector_Node_ptr_ptr(
    __x: *mut *mut internal_ZoneVector_Node_ptr_45226,
    __y: *mut *mut internal_ZoneVector_Node_ptr_45226,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ZoneVector_Block_ptr(__x: *mut ZoneVector_Block_ptr, __y: *mut ZoneVector_Block_ptr) {
    let mut t = rt::room!(ZoneVector_Block_ptr);
    ZoneVector_Block_ptr::internal_ctor_ZoneVector_Block_ptr_ref_ecf56(&raw mut t, __x);
    ZoneVector_Block_ptr::internal_op_assign_ZoneVector_Block_ptr_ref_7c3ca(__x, __y);
    ZoneVector_Block_ptr::internal_op_assign_ZoneVector_Block_ptr_ref_7c3ca(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_BlockIndex(__x: *mut ZoneVector_BlockIndex, __y: *mut ZoneVector_BlockIndex) {
    let mut t = rt::room!(ZoneVector_BlockIndex);
    ZoneVector_BlockIndex::ctor(&raw mut t, __x);
    ZoneVector_BlockIndex::op_assign(__x, __y);
    ZoneVector_BlockIndex::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_OpIndex(__x: *mut ZoneVector_OpIndex, __y: *mut ZoneVector_OpIndex) {
    let mut t = rt::room!(ZoneVector_OpIndex);
    ZoneVector_OpIndex::ctor(&raw mut t, __x);
    ZoneVector_OpIndex::op_assign(__x, __y);
    ZoneVector_OpIndex::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_Type(__x: *mut ZoneVector_Type, __y: *mut ZoneVector_Type) {
    let mut t = rt::room!(ZoneVector_Type);
    ZoneVector_Type::ctor(&raw mut t, __x);
    ZoneVector_Type::op_assign(__x, __y);
    ZoneVector_Type::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ZoneVector_Node_ptr(
    __x: *mut internal_ZoneVector_Node_ptr_61005,
    __y: *mut internal_ZoneVector_Node_ptr_61005,
) {
    let mut t = rt::room!(internal_ZoneVector_Node_ptr_61005);
    internal_ZoneVector_Node_ptr_61005::internal_ctor_ZoneVector_Node_ptr_ref_db217(&raw mut t, __x);
    internal_ZoneVector_Node_ptr_61005::internal_op_assign_ZoneVector_Node_ptr_ref_f08cf(__x, __y);
    internal_ZoneVector_Node_ptr_61005::internal_op_assign_ZoneVector_Node_ptr_ref_f08cf(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_BaselineCompilerTask_ptr(__x: *mut *mut BaselineCompilerTask, __y: *mut *mut BaselineCompilerTask) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BasicBlock_ptr_ptr_ptr(__x: *mut *mut *mut *mut BasicBlock, __y: *mut *mut *mut *mut BasicBlock) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_4_f8733(
    __x: *mut *mut *mut BasicBlock,
    __y: *mut *mut *mut BasicBlock,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BasicBlock_ptr(__x: *mut *mut BasicBlock, __y: *mut *mut BasicBlock) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Float64Matcher(__x: *mut Float64Matcher, __y: *mut Float64Matcher) {
    let mut t = *__x;
    Float64Matcher::op_assign(__x, __y);
    Float64Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_LoopStackEntry_ptr_ptr(
    __x: *mut *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __y: *mut *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExceptionHandler_ptr_ptr(
    __x: *mut *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __y: *mut *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IteratorsStates_ptr_ptr(
    __x: *mut *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __y: *mut *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CaseInfo(__x: *mut CaseInfo, __y: *mut CaseInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3e0f(
    __x: *mut *mut *mut CodeAssemblerExceptionHandlerLabel,
    __y: *mut *mut *mut CodeAssemblerExceptionHandlerLabel,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DFSStackEntry_ptr_ptr(
    __x: *mut *mut *mut ControlEquivalence_DFSStackEntry,
    __y: *mut *mut *mut ControlEquivalence_DFSStackEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeoptimizationExit_ptr_ptr_ptr(
    __x: *mut *mut *mut *mut DeoptimizationExit,
    __y: *mut *mut *mut *mut DeoptimizationExit,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeoptimizationExit_ptr(__x: *mut *mut DeoptimizationExit, __y: *mut *mut DeoptimizationExit) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Edge_ptr_Edge_ptr_ref_Edge_ptr_ref_41_a6ebf(__x: *mut *mut Edge, __y: *mut *mut Edge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NodeState_ptr_ptr_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_41_9fe8a(
    __x: *mut *mut *mut EffectGraphReducer_NodeState,
    __y: *mut *mut *mut EffectGraphReducer_NodeState,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Float32Matcher(__x: *mut Float32Matcher, __y: *mut Float32Matcher) {
    let mut t = *__x;
    Float32Matcher::op_assign(__x, __y);
    Float32Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn __Cr_swap_NodeState_ptr_ptr_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_41_0d775(
    __x: *mut *mut *mut GraphReducer_NodeState,
    __y: *mut *mut *mut GraphReducer_NodeState,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapObjectMatcher(__x: *mut HeapObjectMatcher, __y: *mut HeapObjectMatcher) {
    let mut t = *__x;
    HeapObjectMatcher::op_assign(__x, __y);
    HeapObjectMatcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Instruction_ptr(__x: *mut *mut Instruction, __y: *mut *mut Instruction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InstructionOperand_ptr(__x: *mut *mut InstructionOperand, __y: *mut *mut InstructionOperand) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ScheduleGraphNode_ptr(
    __x: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __y: *mut *mut InstructionScheduler_ScheduleGraphNode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Int32Matcher(__x: *mut Int32Matcher, __y: *mut Int32Matcher) {
    let mut t = *__x;
    Int32Matcher::op_assign(__x, __y);
    Int32Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Int64Matcher(__x: *mut Int64Matcher, __y: *mut Int64Matcher) {
    let mut t = *__x;
    Int64Matcher::op_assign(__x, __y);
    Int64Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Uint32Matcher(__x: *mut Uint32Matcher, __y: *mut Uint32Matcher) {
    let mut t = *__x;
    Uint32Matcher::op_assign(__x, __y);
    Uint32Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Uint64Matcher(__x: *mut Uint64Matcher, __y: *mut Uint64Matcher) {
    let mut t = *__x;
    Uint64Matcher::op_assign(__x, __y);
    Uint64Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_JSHeapBroker_ptr(__x: *mut *mut JSHeapBroker, __y: *mut *mut JSHeapBroker) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LifetimePosition(__x: *mut LifetimePosition, __y: *mut LifetimePosition) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LiveRange_ptr(__x: *mut *mut LiveRange, __y: *mut *mut LiveRange) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LiveRangeBundle_ptr(__x: *mut *mut LiveRangeBundle, __y: *mut *mut LiveRangeBundle) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MapRef(__x: *mut MapRef, __y: *mut MapRef) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MoveOperands_ptr_ptr(__x: *mut *mut *mut MoveOperands, __y: *mut *mut *mut MoveOperands) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MoveOperands_ptr(__x: *mut *mut MoveOperands, __y: *mut *mut MoveOperands) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Node_ptr_ptr_ptr(__x: *mut *mut *mut *mut Node, __y: *mut *mut *mut *mut Node) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_ptr_Node_ptr_ptr_ref_Node_ptr_ptr_ref_41_b5493(
    __x: *mut *mut *mut Node,
    __y: *mut *mut *mut Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_Node_ptr_ref_Node_ptr_ref_41_c0a40(__x: *mut *mut Node, __y: *mut *mut Node) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ObjectData_ptr_ObjectData_ptr_ref_ObjectData_ptr_ref_41_c0821(
    __x: *mut *mut ObjectData,
    __y: *mut *mut ObjectData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OsrHelper_ptr(__x: *mut *mut OsrHelper, __y: *mut *mut OsrHelper) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ParallelMove_ptr(__x: *mut *mut ParallelMove, __y: *mut *mut ParallelMove) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NodeState_ptr_ptr_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_41_4801c(
    __x: *mut *mut *mut RepresentationSelector_NodeState,
    __y: *mut *mut *mut RepresentationSelector_NodeState,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RpoNumber_ptr_ptr(__x: *mut *mut *mut RpoNumber, __y: *mut *mut *mut RpoNumber) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RpoNumber(__x: *mut RpoNumber, __y: *mut RpoNumber) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SpillRange_ptr(__x: *mut *mut SpillRange, __y: *mut *mut SpillRange) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TopLevelLiveRange_ptr(__x: *mut *mut TopLevelLiveRange, __y: *mut *mut TopLevelLiveRange) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StatsScope_ptr_ptr(
    __x: *mut *mut *mut ZoneStats_StatsScope,
    __y: *mut *mut *mut ZoneStats_StatsScope,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CompareChainNode_ptr(__x: *mut *mut CompareChainNode, __y: *mut *mut CompareChainNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189(__x: *mut *mut Block, __y: *mut *mut Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GeneratorSplitEdge_ptr(
    __x: *mut *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
    __y: *mut *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OpIndex_ptr_ptr(__x: *mut *mut *mut OpIndex, __y: *mut *mut *mut OpIndex) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OpIndex(__x: *mut OpIndex, __y: *mut OpIndex) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OperationBuffer(__x: *mut OperationBuffer, __y: *mut OperationBuffer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_4cee1(
    __x: *mut *mut *mut SnapshotTable_bool_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_bool_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_af98e(
    __x: *mut *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_d6c7f(
    __x: *mut *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_0c3d5(
    __x: *mut *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __y: *mut *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a7c7f(
    __x: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    __y: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_20a7c(
    __x: *mut *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_83162(
    __x: *mut *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __y: *mut *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_63dcd(
    __x: *mut *mut *mut SnapshotTable_8e6a_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_8e6a_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a69b8(
    __x: *mut SnapshotTable_Type_Snapshot,
    __y: *mut SnapshotTable_Type_Snapshot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_1684d(
    __x: *mut *mut *mut SnapshotTable_Type_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_Type_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_9f52d(
    __x: *mut *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_db1d2(
    __x: *mut *mut *mut FieldValuesTable_SnapshotData,
    __y: *mut *mut *mut FieldValuesTable_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a2811(
    __x: *mut SnapshotTable_ValueType_Snapshot,
    __y: *mut SnapshotTable_ValueType_Snapshot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_09861(
    __x: *mut *mut *mut SnapshotTable_ValueType_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_ValueType_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_203e(
    __x: *mut *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_bool_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b06c(
    __x: *mut *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0f09(
    __x: *mut *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a698(
    __x: *mut *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __y: *mut *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_864c(
    __x: *mut *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __y: *mut *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1f1e(
    __x: *mut *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __y: *mut *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_dda7(__x: *mut *mut *mut SnapshotTableEntry_9c35, __y: *mut *mut *mut SnapshotTableEntry_9c35) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f084(
    __x: *mut *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_Type_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a51c(
    __x: *mut *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d39c(
    __x: *mut *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __y: *mut *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e907(
    __x: *mut *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Case(__x: *mut SwitchOp_Case, __y: *mut SwitchOp_Case) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Boolean(__x: *mut V_Boolean, __y: *mut V_Boolean) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Any(__x: *mut V_Any, __y: *mut V_Any) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Float64(__x: *mut V_Float64, __y: *mut V_Float64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Float(__x: *mut V_Float, __y: *mut V_Float) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Word(__x: *mut V_Word, __y: *mut V_Word) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V_Word32(__x: *mut V_Word32, __y: *mut V_Word32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_List_MutablePage(__x: *mut List_MutablePage, __y: *mut List_MutablePage) {
    let mut t = List_MutablePage::new_List_MutablePage_ref(__x);
    List_MutablePage::op_assign(__x, __y);
    List_MutablePage::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_BytecodeLabels_ptr(__x: *mut *mut BytecodeLabels, __y: *mut *mut BytecodeLabels) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RegisterInfo_ptr_ptr_ptr(
    __x: *mut *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __y: *mut *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_4_2b4e1(
    __x: *mut *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __y: *mut *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ControlNode_ptr(__x: *mut *mut ControlNode, __y: *mut *mut ControlNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeferredCodeInfo_ptr_ptr(
    __x: *mut *mut *mut DeferredCodeInfo,
    __y: *mut *mut *mut DeferredCodeInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EagerDeoptInfo_ptr_ptr(__x: *mut *mut *mut EagerDeoptInfo, __y: *mut *mut *mut EagerDeoptInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StackEntry_ptr(
    __x: *mut *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
    __y: *mut *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LazyDeoptInfo_ptr_ptr(__x: *mut *mut *mut LazyDeoptInfo, __y: *mut *mut *mut LazyDeoptInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LoopUsedNodes_ptr(
    __x: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __y: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LoopEffects_ptr_ptr_ptr(__x: *mut *mut *mut *mut LoopEffects, __y: *mut *mut *mut *mut LoopEffects) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HandlerTableEntry_ptr_ptr(
    __x: *mut *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __y: *mut *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_ptr_Node_ptr_ptr_ref_Node_ptr_ptr_ref_41_cba95(
    __x: *mut *mut *mut crate::src::maglev::maglev_ir::Node,
    __y: *mut *mut *mut crate::src::maglev::maglev_ir::Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Node_ptr_Node_ptr_ref_Node_ptr_ref_41_a9ae9(
    __x: *mut *mut crate::src::maglev::maglev_ir::Node,
    __y: *mut *mut crate::src::maglev::maglev_ir::Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_NodeBase_ptr_ptr_NodeBase_ptr_ptr_ref_NodeBase_ptr_ptr_ref_41_04a11(
    __x: *mut *mut *mut NodeBase,
    __y: *mut *mut *mut NodeBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SpillSlotInfo_ptr(
    __x: *mut *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __y: *mut *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ValueNode_ptr(__x: *mut *mut ValueNode, __y: *mut *mut ValueNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_VirtualObject_ptr_ptr_VirtualObject_ptr_ptr_ref_VirtualObject_ptr_ptr_eaba7(
    __x: *mut *mut *mut VirtualObject,
    __y: *mut *mut *mut VirtualObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_17b1d(
    __x: *mut *mut Recorder,
    __y: *mut *mut Recorder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BytecodeArgument_ptr(__x: *mut *mut BytecodeArgument, __y: *mut *mut BytecodeArgument) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BytecodeArgumentCheck_ptr(
    __x: *mut *mut BytecodeArgumentCheck,
    __y: *mut *mut BytecodeArgumentCheck,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BytecodeArgumentMapping_ptr(
    __x: *mut *mut BytecodeArgumentMapping,
    __y: *mut *mut BytecodeArgumentMapping,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Capture_ptr(__x: *mut *mut Capture, __y: *mut *mut Capture) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tree_ptr(__x: *mut *mut Tree, __y: *mut *mut Tree) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BigUnit_ptr(
    __x: *mut *mut CompilationUnitQueues_BigUnit,
    __y: *mut *mut CompilationUnitQueues_BigUnit,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NonblockingPriorityUnit_ptr(
    __x: *mut *mut CompilationUnitQueues_NonblockingPriorityUnit,
    __y: *mut *mut CompilationUnitQueues_NonblockingPriorityUnit,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_EntryBuilder_ptr_EntryBuilder_ptr_ref_EntryBuilder_ptr_ref_41_6e322(
    __x: *mut *mut DebugSideTableBuilder_EntryBuilder,
    __y: *mut *mut DebugSideTableBuilder_EntryBuilder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WeakScriptHandle_ptr(__x: *mut *mut WeakScriptHandle, __y: *mut *mut WeakScriptHandle) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NameMap_ptr(__x: *mut *mut NameMap, __y: *mut *mut NameMap) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CanonicalTypeIndex_ptr(__x: *mut *mut CanonicalTypeIndex, __y: *mut *mut CanonicalTypeIndex) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CustomSectionOffset_ptr(__x: *mut *mut CustomSectionOffset, __y: *mut *mut CustomSectionOffset) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CachedDebuggingCode_ptr(
    __x: *mut *mut DebugInfoImpl_CachedDebuggingCode,
    __y: *mut *mut DebugInfoImpl_CachedDebuggingCode,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CachedDebuggingCode(
    __x: *mut DebugInfoImpl_CachedDebuggingCode,
    __y: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    let mut t = rt::room!(DebugInfoImpl_CachedDebuggingCode);
    DebugInfoImpl_CachedDebuggingCode::ctor(&raw mut t, __x);
    let ___t = rt::guard(&raw mut t);
    DebugInfoImpl_CachedDebuggingCode::op_assign(__x, __y);
    DebugInfoImpl_CachedDebuggingCode::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn __Cr_swap_Entry_ptr_Entry_ptr_ref_Entry_ptr_ref_41_0e8ac(
    __x: *mut *mut DebugSideTable_Entry,
    __y: *mut *mut DebugSideTable_Entry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Value_ptr(__x: *mut *mut DebugSideTable_Entry_Value, __y: *mut *mut DebugSideTable_Entry_Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeserializationUnit_ptr(__x: *mut *mut DeserializationUnit, __y: *mut *mut DeserializationUnit) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GlobalTraceEntry_ptr(__x: *mut *mut GlobalTraceEntry, __y: *mut *mut GlobalTraceEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InliningTree_ptr_ptr(__x: *mut *mut *mut InliningTree, __y: *mut *mut *mut InliningTree) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LabelInfo_ptr(__x: *mut *mut LabelInfo, __y: *mut *mut LabelInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LiftoffRegister(__x: *mut LiftoffRegister, __y: *mut LiftoffRegister) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Slot(__x: *mut LiftoffStackSlots_Slot, __y: *mut LiftoffStackSlots_Slot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MemoryTraceEntry_ptr(__x: *mut *mut MemoryTraceEntry, __y: *mut *mut MemoryTraceEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ModuleTypeIndex_ptr(__x: *mut *mut ModuleTypeIndex, __y: *mut *mut ModuleTypeIndex) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Line_ptr(__x: *mut *mut MultiLineStringBuilder_Line, __y: *mut *mut MultiLineStringBuilder_Line) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NativeModule_ptr(__x: *mut *mut NativeModule, __y: *mut *mut NativeModule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CodeSpaceData_ptr(
    __x: *mut *mut NativeModule_CodeSpaceData,
    __y: *mut *mut NativeModule_CodeSpaceData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RecGroup_ptr(__x: *mut *mut OffsetsProvider_RecGroup, __y: *mut *mut OffsetsProvider_RecGroup) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RefTypeKind_ptr(__x: *mut *mut RefTypeKind, __y: *mut *mut RefTypeKind) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StreamingDecoder_ptr(__x: *mut *mut StreamingDecoder, __y: *mut *mut StreamingDecoder) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeDefinition_ptr(__x: *mut *mut TypeDefinition, __y: *mut *mut TypeDefinition) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_UnpublishedWasmCode_ptr(__x: *mut *mut UnpublishedWasmCode, __y: *mut *mut UnpublishedWasmCode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ValueType_ptr(__x: *mut *mut ValueType, __y: *mut *mut ValueType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmCode_ptr_ptr(__x: *mut *mut *mut WasmCode, __y: *mut *mut *mut WasmCode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmCode_ptr(__x: *mut *mut WasmCode, __y: *mut *mut WasmCode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmCompilationResult_ptr(
    __x: *mut *mut WasmCompilationResult,
    __y: *mut *mut WasmCompilationResult,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmCompilationUnit_ptr(__x: *mut *mut WasmCompilationUnit, __y: *mut *mut WasmCompilationUnit) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmDataSegment_ptr(__x: *mut *mut WasmDataSegment, __y: *mut *mut WasmDataSegment) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmElemSegment_ptr(__x: *mut *mut WasmElemSegment, __y: *mut *mut WasmElemSegment) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmExport_ptr(__x: *mut *mut WasmExport, __y: *mut *mut WasmExport) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmExport(__x: *mut WasmExport, __y: *mut WasmExport) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmFunction_ptr(__x: *mut *mut WasmFunction, __y: *mut *mut WasmFunction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmFunctionBuilder_ptr_ptr(
    __x: *mut *mut *mut WasmFunctionBuilder,
    __y: *mut *mut *mut WasmFunctionBuilder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmGlobal_ptr(__x: *mut *mut WasmGlobal, __y: *mut *mut WasmGlobal) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmImport_ptr(__x: *mut *mut WasmImport, __y: *mut *mut WasmImport) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmInitExpr_ptr(__x: *mut *mut WasmInitExpr, __y: *mut *mut WasmInitExpr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmMemory_ptr(__x: *mut *mut WasmMemory, __y: *mut *mut WasmMemory) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmModule_ptr(__x: *mut *mut WasmModule, __y: *mut *mut WasmModule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmModuleCoverageData_ptr(
    __x: *mut *mut WasmModuleCoverageData,
    __y: *mut *mut WasmModuleCoverageData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmStringRefLiteral_ptr(__x: *mut *mut WasmStringRefLiteral, __y: *mut *mut WasmStringRefLiteral) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmTable_ptr(__x: *mut *mut WasmTable, __y: *mut *mut WasmTable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmTag_ptr(__x: *mut *mut WasmTag, __y: *mut *mut WasmTag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmWrapperHandle_ptr(__x: *mut *mut WasmWrapperHandle, __y: *mut *mut WasmWrapperHandle) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WellKnownImport_ptr(__x: *mut *mut WellKnownImport, __y: *mut *mut WellKnownImport) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WireBytesRef_ptr(__x: *mut *mut WireBytesRef, __y: *mut *mut WireBytesRef) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WireBytesStorage_ptr(__x: *mut *mut WireBytesStorage, __y: *mut *mut WireBytesStorage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExportData_ptr(__x: *mut *mut ExportData, __y: *mut *mut ExportData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1506(
    __x: *mut *mut GarbageCollectionFullMainThreadIncrementalMark,
    __y: *mut *mut GarbageCollectionFullMainThreadIncrementalMark,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2fd1(
    __x: *mut *mut GarbageCollectionFullMainThreadIncrementalSweep,
    __y: *mut *mut GarbageCollectionFullMainThreadIncrementalSweep,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_9e2f3(
    __x: *mut *mut crate::include::v8_metrics::Recorder,
    __y: *mut *mut crate::include::v8_metrics::Recorder,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DefaultForegroundTaskRunner_ptr(
    __x: *mut *mut DefaultForegroundTaskRunner,
    __y: *mut *mut DefaultForegroundTaskRunner,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DelayedEntry_ptr(
    __x: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
    __y: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DelayedEntryCompare(
    __x: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    __y: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
}

#[inline]
pub unsafe fn swap_DefaultJobState_ptr(__x: *mut *mut DefaultJobState, __y: *mut *mut DefaultJobState) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3b88(__x: *mut *mut DefaultWorkerThreadsTaskRunner, __y: *mut *mut DefaultWorkerThreadsTaskRunner) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WorkerThread_ptr_ptr(
    __x: *mut *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    __y: *mut *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Sampler_ptr_ptr(__x: *mut *mut *mut Sampler, __y: *mut *mut *mut Sampler) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DomainDispatcher_ptr(__x: *mut *mut DomainDispatcher, __y: *mut *mut DomainDispatcher) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Segment_ptr_Segment_ptr_ref_Segment_ptr_ref_41_8353d(
    __x: *mut *mut ErrorSupport_Segment,
    __y: *mut *mut ErrorSupport_Segment,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EnvelopeEncoder_ptr(__x: *mut *mut EnvelopeEncoder, __y: *mut *mut EnvelopeEncoder) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_State_ptr_ptr_State_ptr_ptr_ref_State_ptr_ptr_ref_41_e6ab6(
    __x: *mut *mut *mut State,
    __y: *mut *mut *mut State,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EntryMirror_ptr(__x: *mut *mut EntryMirror, __y: *mut *mut EntryMirror) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AsyncStackTrace_ptr(__x: *mut *mut AsyncStackTrace, __y: *mut *mut AsyncStackTrace) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DisassemblyChunk_ptr(__x: *mut *mut DisassemblyChunk, __y: *mut *mut DisassemblyChunk) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EvaluateCallback_ptr(__x: *mut *mut EvaluateCallback, __y: *mut *mut EvaluateCallback) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InjectedScript_ptr(__x: *mut *mut InjectedScript, __y: *mut *mut InjectedScript) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InspectedContext_ptr(__x: *mut *mut InspectedContext, __y: *mut *mut InspectedContext) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InternalPropertyMirror_ptr(
    __x: *mut *mut InternalPropertyMirror,
    __y: *mut *mut InternalPropertyMirror,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PrivatePropertyMirror_ptr(
    __x: *mut *mut PrivatePropertyMirror,
    __y: *mut *mut PrivatePropertyMirror,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PropertyMirror_ptr(__x: *mut *mut PropertyMirror, __y: *mut *mut PropertyMirror) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StackFrame_ptr(__x: *mut *mut StackFrame, __y: *mut *mut StackFrame) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_String16_ptr(__x: *mut *mut String16, __y: *mut *mut String16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CachedScript_ptr_ptr(
    __x: *mut *mut *mut V8DebuggerAgentImpl_CachedScript,
    __y: *mut *mut *mut V8DebuggerAgentImpl_CachedScript,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8DebuggerBarrier_ptr(__x: *mut *mut V8DebuggerBarrier, __y: *mut *mut V8DebuggerBarrier) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8DebuggerScript_ptr(__x: *mut *mut V8DebuggerScript, __y: *mut *mut V8DebuggerScript) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapSnapshotTask_ptr_ptr(
    __x: *mut *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __y: *mut *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CancelToken_ptr(
    __x: *mut *mut V8InspectorImpl_EvaluateScope_CancelToken,
    __y: *mut *mut V8InspectorImpl_EvaluateScope_CancelToken,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8InspectorSessionImpl_ptr(
    __x: *mut *mut V8InspectorSessionImpl,
    __y: *mut *mut V8InspectorSessionImpl,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ProfileDescriptor_ptr(
    __x: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __y: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8StackFrame_ptr(__x: *mut *mut V8StackFrame, __y: *mut *mut V8StackFrame) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8StackTraceId_ptr(__x: *mut *mut V8StackTraceId, __y: *mut *mut V8StackTraceId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8StackTraceImpl_ptr(__x: *mut *mut V8StackTraceImpl, __y: *mut *mut V8StackTraceImpl) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ContainerState_ptr(
    __x: *mut *mut ValueParserHandler_ContainerState,
    __y: *mut *mut ValueParserHandler_ContainerState,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DictionaryValue_ptr_ptr(__x: *mut *mut *mut DictionaryValue, __y: *mut *mut *mut DictionaryValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_05c80(
    __x: *mut Option<unsafe fn(*const __policy_storage)>,
    __y: *mut Option<unsafe fn(*const __policy_storage)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_13fed(
    __x: *mut Option<unsafe fn(*const __policy_storage, i32, *mut span_const_u8, *mut span_const_u8, *mut string_view)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, i32, *mut span_const_u8, *mut span_const_u8, *mut string_view)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_faa92(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut variant_5f3a)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut variant_5f3a)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_c2b02(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number, *mut TNode_Object)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Number, *mut TNode_Object)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_95f36(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Tagged_Map)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Tagged_Map)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_7508c(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fn_ptr(
    __x: *mut *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __y: *mut *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_8a6a2(
    __x: *mut Option<unsafe fn(*const __policy_storage, *const i8, CrashKeySize) -> *mut rt::c_void>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *const i8, CrashKeySize) -> *mut rt::c_void>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_void_ptr_ptr(__x: *mut *mut *mut rt::c_void, __y: *mut *mut *mut rt::c_void) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

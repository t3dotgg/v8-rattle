// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue, ValueParserHandler_ContainerState};
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::{
    __Cr_dtor_c8e9a, ctor_Locale_ref_NumberFormat_ptr_UDateRelativeDateTi, icu_78_ctor_Locale_ref_4c688,
    icu_78_ctor_Locale_ref_dbbe4, icu_78_ctor_UnicodeString_ref_6bcf6, icu_78_ctor_UnicodeString_ref_9c910,
    icu_78_ctor_b53b6, number_ctor_LocalizedNumberFormatter_ref_e0363, number_dtor_cb80a,
};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorClient, V8StackTraceId};
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::Local;
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScope_Type};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Platform, TaskPriority, TaskRunner};
use crate::include::v8_profiler::{AllocationProfile_Node, CpuProfileDeoptInfo, HeapStatsUpdate};
use crate::include::v8_promise::Promise_Resolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_667c0, __policy_storage};
use crate::lib::__hash_table::{
    __hash_node, __hash_node_013d, __hash_node_08ec, __hash_node_0e35, __hash_node_29fa, __hash_node_301c,
    __hash_node_4776, __hash_node_4a94, __hash_node_4e92, __hash_node_5227, __hash_node_54bb, __hash_node_5591,
    __hash_node_55d5, __hash_node_63f1, __hash_node_67c9, __hash_node_7615, __hash_node_911d, __hash_node_98e3,
    __hash_node_a6ad, __hash_node_b561, __hash_node_bd3b, __hash_node_be0e, __hash_node_d494, __hash_node_d8d5,
    __hash_node_e151, __hash_node_ebb4, __hash_node_f869, __hash_node_string_void_ptr,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    allocator, allocator_0066, allocator_28b7, allocator_2b16, allocator_3772, allocator_37d1, allocator_4deb,
    allocator_55cf, allocator_5c83, allocator_6b4e, allocator_6c1c, allocator_85cf, allocator_8a49, allocator_9b4d,
    allocator___hash_node_String16_void_ptr, allocator___hash_node_u32_void_ptr,
    allocator___tree_node_String16_void_ptr, allocator_c2e5, allocator_c6d6, allocator_ce01, allocator_ce6d,
    allocator_dbf3, allocator_e3d5, allocator_e916, allocator_f4fb, allocator_f909, allocator_fb1f, allocator_fc35,
    allocator_fe2d,
};
use crate::lib::__memory::construct_at::{__Cr_construct_at_T_T_35_d9053, construct_at_SourceLocation};
use crate::lib::__memory::shared_ptr::{shared_ptr, shared_ptr_UniqueArray_const_u8, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_JobTask_1a2db,
    __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3,
    __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1, unique_ptr_4834, unique_ptr_AllocationNode,
    unique_ptr_AssumptionsJournal, unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector,
    unique_ptr_BreakIterator, unique_ptr_BreakLocation, unique_ptr_BytecodeSequenceNode, unique_ptr_CallArgument,
    unique_ptr_CollectGarbageCallback, unique_ptr_CompilationEventCallback, unique_ptr_CoverageRange,
    unique_ptr_CppMarkingState, unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSideTable,
    unique_ptr_DebugSymbols, unique_ptr_DelayedEventBase, unique_ptr_DictionaryValue,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage,
    unique_ptr_Global_Script, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_InternalPropertyDescriptor,
    unique_ptr_IsolateInfo, unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_LogCodesTask,
    unique_ptr_NativeModuleInfo, unique_ptr_Node, unique_ptr_PageMemoryRegion, unique_ptr_ParallelItem,
    unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_ProtocolPromiseHandler, unique_ptr_QueueImpl,
    unique_ptr_RememberedSetUpdatingItem, unique_ptr_ResolvedBreakpoint, unique_ptr_Sample,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UnoptimizedCompilationJob,
    unique_ptr_UpdatingItem, unique_ptr_V8ConsoleMessage, unique_ptr_V8ConsoleMessageStorage,
    unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode, unique_ptr_WasmStreamingImpl,
    unique_ptr_WorkerThread, unique_ptr_b4f2, unique_ptr_i8_array,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_weak_ptr_NativeModule};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_Segment_007c, __tree_node_05fb, __tree_node_0f1e, __tree_node_1ad7,
    __tree_node_2b94, __tree_node_3bdf, __tree_node_3e1f, __tree_node_53ab, __tree_node_5e68, __tree_node_73e4,
    __tree_node_817c, __tree_node_84b9, __tree_node_97ae, __tree_node_97bc, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u32_bool_void_ptr, __tree_node___value_type_u8_u8_void_ptr, __tree_node_a66a,
    __tree_node_adf4, __tree_node_b09d, __tree_node_b1f7, __tree_node_b6a4, __tree_node_bc6c, __tree_node_cc8f,
    __tree_node_e851, __tree_node_f711, __tree_node_f713, __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{
    pair, pair_0cf4, pair_1640, pair_3afd, pair_6a94, pair_71cf, pair_82de, pair_9527,
    pair_Global_Context_const_i8_ptr, pair_Handle_String__Handle_Cell, pair_Isolate_ptr_3e0a,
    pair_Node_ptr_ZoneCompactSet_MapRef, pair_const_JSDispatchHandle_u32, pair_const_RpoNumber_2ac4,
    pair_const_String16_041c, pair_const_i32_71f1, pair_const_i32_Global_Value, pair_const_i32_Handle_ScopeInfo,
    pair_const_i32_Handle_Script, pair_const_i32_SmallVector_i32_32, pair_const_i32_Tagged_ScopeInfo,
    pair_const_i32_f71e, pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32,
    pair_const_pair_usize_usize_u32, pair_const_string_InstanceType, pair_const_string_MeasureUnit,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_const_string,
    pair_const_string_d470, pair_const_string_efc8, pair_const_string_i32, pair_const_string_pair_usize_usize,
    pair_const_string_unique_ptr_Calendar, pair_const_string_usize, pair_const_string_vector_Flag_ptr,
    pair_const_u32_NameMap, pair_const_u32_e47d, pair_const_usize_Global_Context, pair_shared_ptr_NativeModule_bool,
    pair_span_const_u8_f2cd, pair_u32_CallTargetVector,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_c13ac, __Cr_vector_pair_fn_void_ptr_13e9a, vector_BigO, vector_DeserializationUnit,
    vector_JsType, vector_Part, vector_UniqueArray_i8, vector_WeakScriptHandle, vector_pair_u32_CallTargetVector,
};
use crate::lib::forward_list::__forward_list_node;
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
use crate::lib::regex::{__state_i8, sub_match};
use crate::lib::set::set_i32;
use crate::lib::source_location::{__Cr_source_location___impl_value_48dbe, source_location};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, Locale_vtable};
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
use crate::lib::third_party::icu::source::common::unicode::unistr::{UnicodeString, UnicodeString_vtable};
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::{MeasureUnit, MeasureUnit_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    RelativeDateTimeFormatter, RelativeDateTimeFormatter_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::UDateRelativeDateTimeFormatterStyle;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_Value, temporal_rs_Unit,
};
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_pair_usize_usize_ref_de7e6, tuple_8fad, tuple_Flag_ptr_Flag_ptr,
    tuple_Isolate_ptr_ref_f986, tuple_JSDispatchHandle_ref, tuple_SlotKind_i32_const_void_ptr,
    tuple_Tagged_HeapObject_SlotType_usize, tuple_ValueNode_ptr_i32, tuple_pair_i32_String16_ref,
};
use crate::lib::unordered_map::{
    CallProbabilities, unordered_map_9342, unordered_map_i32_set_Builtin, unordered_map_string_i32,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{
    IsNewGenerationTag, SharedFlagTag, ValidationFlagTag, __hash_value_type_FunctionSig_ModuleTypeIndex,
    __hash_value_type_Handle_String__Handle_Object, __hash_value_type_JSDispatchHandle_u32,
    __hash_value_type_RpoNumber_ZoneVector_Record, __hash_value_type_String16_716b, __hash_value_type_a458,
    __hash_value_type_c768, __hash_value_type_i32_948b, __hash_value_type_i32_Global_Value,
    __hash_value_type_i32_Handle_ScopeInfo, __hash_value_type_i32_SmallVector_i32_32,
    __hash_value_type_i32_Tagged_ScopeInfo, __hash_value_type_i32_shared_ptr_WasmWrapperHandle,
    __hash_value_type_string_InstanceType, __hash_value_type_string_i32, __hash_value_type_string_vector_Flag_ptr,
    __hash_value_type_usize_Global_Context, __value_type_Capture_ptr_ZoneList_i32_ptr, __value_type_Isolate_ptr_b0c6,
    __value_type_Node_ptr_ZoneCompactSet_MapRef, __value_type_bf72, __value_type_const_string_MeasureUnit,
    __value_type_const_string_const_string, __value_type_i32_Handle_Script, __value_type_pair_i32_String16_f64,
    __value_type_pair_i32_String16_i32, __value_type_pair_usize_usize_u32, __value_type_string_OrderedStats,
    __value_type_string_PhaseStats, __value_type_string_pair_usize_usize, __value_type_string_usize,
    __value_type_u32_NameMap, __value_type_u32_Vector_InliningTree_ptr,
};
use crate::src::ast::ast::{Block, JumpStatement, Suspend, SwitchStatement, Throw, VariableProxy};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{ClassScope, ClassScope_HeritageParsingScope, Scope};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::platform::platform::{Stack_StackSlot, Thread_Priority};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_be768};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, CpuFeatureScope, JumpOptimizationInfo_JumpInfo};
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::{
    DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler, internal_PerThreadAssertScopeEmpty_4cc17,
    internal_PerThreadAssertScopeEmpty_a2f5d, internal_PerThreadAssertScopeEmpty_b2a27,
};
use crate::src::common::code_memory_access::ThreadIsolation_JitPageReference;
use crate::src::common::globals::{AllocationSpace, AllocationType, CompactionSpaceKind, Executability};
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, TopLevelLiveRange,
};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessMap;
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::{CodeAssemblerCompilationJob_TFDataAndPipeline, CodeAssemblerTurboshaftCompilationJob};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_9a5c, Assembler_GraphVisitor, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00,
    Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2, Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c,
    Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86, Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128,
    Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6,
    Assembler_GraphVisitor_WasmRevecReducer, Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d,
    Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf,
    Assembler_GraphVisitor_c47c, Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor,
    Assembler_ee4f, CatchScopeImpl,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{MemoryAnalyzer, MemoryAnalyzer_AllocationFolding};
use crate::src::compiler::turboshaft::phase::{
    BuiltinComponent, CodegenComponent, GraphComponent, InstructionComponent, PipelineData, RegisterComponent,
    TurboshaftPipelineKind,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseData;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::debug::debug::{Debug, DisableTemporaryObjectTracking, SuppressDebug};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::SideEffectCheckScope;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationCounter;
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_InternalScope, StatsCollector_ScopeId,
};
use crate::src::heap::cppgc_internal::sweeper::{SweepingState, SweepingState_SweptPageState};
use crate::src::heap::cppgc_js::cpp_heap::{
    CppgcPlatformAdapter, SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_GCType, GCCallbacks_CallbackData,
};
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{LinearAreaOriginalData, MainAllocator, MainAllocator_InGCTag};
use crate::src::heap::mark_compact::{ProfilingMigrationObserver, RememberedSetUpdatingItem};
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_allocator::MemoryAllocator_MemoryChunkAllocationResult;
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::minor_mark_sweep::{
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::{CompactionSpace, CompactionSpace_DestinationHeap, OldSpace};
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry,
};
use crate::src::heap::safepoint::{
    GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointScope, IsolateSafepointScope, PerClientSafepointData,
    SafepointScope,
};
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet};
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::heap::sweeper::{Sweeper, Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
use crate::src::ic::ic_stats::ICInfo;
use crate::src::inspector::injected_script::{InjectedScript, InjectedScript_ProtocolPromiseHandler};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::Binary;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::{
    DisassemblyChunk, V8DebuggerAgentImpl_BreakpointInfo, V8DebuggerAgentImpl_CachedScript,
};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::interpreter::bytecode_generator::{
    BytecodeGenerator, BytecodeGenerator_ContextScope, BytecodeGenerator_CurrentScope,
    BytecodeGenerator_HoleCheckElisionScope,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::json::json_stringifier::FastJsonStringifier;
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_vtable,
};
use crate::src::libplatform::default_job::{DefaultJobState, DefaultJobState_vtable};
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunner_vtable,
};
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{InlinedAllocation, NodeBase, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursor, KnownNodeAspects, LoopInvariantPropertyFilter};
use crate::src::maglev::maglev_map_inference::MapInference;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_PendingSplice, SubgraphBase_3fd1_LabelForTrackingInterpreterFrameState, SubgraphBase_Label,
    SubgraphBase_Variable,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_date_time_format::{
    PatternData, PatternData_vtable, PatternItem, PatternItem_vtable, PatternMap, PatternMap_vtable,
};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSPrototype, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::parsing::scanner_character_streams::{
    Utf8ExternalStreamingStream_Chunk, Utf8ExternalStreamingStream_StreamPosition,
};
use crate::src::profiler::allocation_tracker::AllocationTracker_ScriptData;
use crate::src::profiler::heap_snapshot_generator::{
    EntrySourceLocation, HeapEntry, HeapEntry_Type, HeapGraphEdge, HeapGraphEdge_Type, HeapObjectsMap_EntryInfo,
    HeapObjectsMap_TimeInterval, HeapSnapshot, V8HeapExplorer_NativeContextTagInfo,
};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
use crate::src::regexp::regexp_ast::{Capture, Lookaround};
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_d881_CompactionResult;
use crate::src::sandbox::external_pointer_table::SegmentsIterator_Segment_CompactionResult_Stream;
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler};
use crate::src::wasm::baseline::liftoff_compiler::{
    DebugSideTableBuilder_EntryBuilder, LiftoffCompiler, LiftoffCompiler_TraceFunctionExit, MovableLabel,
};
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoder_NoValidationTag_LiftoffCompiler;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::{BodyGen, BodyGen_GeneratorRecursionScope, ExportData};
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit,
    CompileLazyTimingScope,
};
use crate::src::wasm::streaming_decoder::{StreamingDecoder_SectionBuffer, StreamingDecoder_SectionBuffer_vtable};
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder_Line;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModuleWireBytesStorage, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{
    DebugInfoImpl_CachedDebuggingCode, DebugInfoImpl_PerIsolateDebugData, DebugSideTable_Entry,
    DebugSideTable_Entry_Value,
};
use crate::src::wasm::wasm_engine::{
    NativeModuleCache_Key, WasmEngine_IsolateInfo_CodeToLogPerModule,
    WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle,
};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncCompilationResolver_vtable, AsyncInstantiateCompileResultResolver,
    AsyncInstantiateCompileResultResolver_vtable, WasmModuleCompilation_Impl_Resolver,
};
use crate::src::wasm::wasm_module::{
    AdaptiveMap, CallTarget, FunctionTypeFeedback, TypeDefinition, WasmDataSegment, WasmFunction, WasmMemory,
    WasmModule, WasmStringRefLiteral, WasmTable, WireBytesRef,
};
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocator_0b7b, ZoneAllocator_0bbb, ZoneAllocator_19d4, ZoneAllocator_2b9a, ZoneAllocator_3017,
    ZoneAllocator_7cd5, ZoneAllocator_92ec, ZoneAllocator_f9a1,
};
use crate::src::zone::zone_containers::{ZoneSet, ZoneVector, ZoneVector_pair_Variable_OpIndex, internal_ZoneMap_10317};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

// construct_at

#[inline]
pub unsafe fn construct_at_d929(
    __location: *mut StackTraceDebugDetails,
    p1: *mut StackTraceDebugDetails,
) -> *mut StackTraceDebugDetails {
    StackTraceDebugDetails::ctor_StackTraceDebugDetails_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_SpaceStatistics_7226(
    __location: *mut HeapStatistics_SpaceStatistics,
) -> *mut HeapStatistics_SpaceStatistics {
    HeapStatistics_SpaceStatistics::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_SpaceStatistics_191d(
    __location: *mut HeapStatistics_SpaceStatistics,
    p1: *mut HeapStatistics_SpaceStatistics,
) -> *mut HeapStatistics_SpaceStatistics {
    HeapStatistics_SpaceStatistics::ctor_SpaceStatistics_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_StackStartScope_24ec(
    __location: *mut StackStartScope,
    stack_start: *mut rt::c_void,
) -> *mut StackStartScope {
    StackStartScope::ctor(__location, stack_start);
    __location
}

#[inline]
pub unsafe fn construct_at_SweepingState_SweepingState_ptr(__location: *mut SweepingState) -> *mut SweepingState {
    *__location = rt::zeroed!(SweepingState);
    SweepingState::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_SweptPageState_b0ec(
    __location: *mut SweepingState_SweptPageState,
    p1: *mut SweepingState_SweptPageState,
) -> *mut SweepingState_SweptPageState {
    SweepingState_SweptPageState::ctor_SweptPageState_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Local_Local_ptr(
    __location: *mut Worklist_Local<Tagged_HeapObject, 64>,
    other: *mut Worklist_Local<Tagged_HeapObject, 64>,
) -> *mut Worklist_Local<Tagged_HeapObject, 64> {
    Worklist_Local::<Tagged_HeapObject, 64>::ctor(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_Locale_Locale_ref_Locale_ptr(__location: *mut Locale, __args: *const Locale) -> *mut Locale {
    icu_78_ctor_Locale_ref_4c688(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Locale_Locale_Locale_ptr(__location: *mut Locale, __args: *mut Locale) -> *mut Locale {
    icu_78_ctor_Locale_ref_dbbe4(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_MeasureUnit_MeasureUnit_ptr(__location: *mut MeasureUnit) -> *mut MeasureUnit {
    icu_78_ctor_b53b6(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_75c4(
    __location: *mut RelativeDateTimeFormatter,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> *mut RelativeDateTimeFormatter {
    ctor_Locale_ref_NumberFormat_ptr_UDateRelativeDateTi(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_UnicodeString_00e8(
    __location: *mut UnicodeString,
    __args: *const UnicodeString,
) -> *mut UnicodeString {
    icu_78_ctor_UnicodeString_ref_9c910(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_UnicodeString_46ab(
    __location: *mut UnicodeString,
    __args: *mut UnicodeString,
) -> *mut UnicodeString {
    icu_78_ctor_UnicodeString_ref_6bcf6(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4a8b(
    __location: *mut LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> *mut LocalizedNumberFormatter {
    number_ctor_LocalizedNumberFormatter_ref_e0363(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_aa0c(
    __location: *mut __hash_node_b561,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_b561>,
    __args: *const NodeBase,
    __args_2: V<Any>,
) -> *mut __hash_node_b561 {
    __hash_node_b561::ctor_6123(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_2d8f(
    __location: *mut __hash_node_a6ad,
    __hash: usize,
    __na: allocator<__hash_node_a6ad>,
    __args: *mut WasmCode,
    __args_2: *mut unique_ptr_DebugSideTable,
) -> *mut __hash_node_a6ad {
    __hash_node_a6ad::ctor_ba21(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_ff86(
    __location: *mut __hash_node<__hash_value_type_a458, pair_3afd>,
    __hash: usize,
    __na: allocator_6b4e,
    __args: *const WasmCode,
    __args_2: *mut UniqueArray<u8>,
) -> *mut __hash_node<__hash_value_type_a458, pair_3afd> {
    __hash_node::<__hash_value_type_a458, pair_3afd>::ctor_9b03(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_38ff(
    __location: *mut __hash_node_5227,
    __hash: usize,
    __na: allocator<__hash_node_5227>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_5227 {
    __hash_node_5227::ctor_a662(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_fa63(
    __location: *mut __hash_node_5227,
    __hash: usize,
    __na: allocator<__hash_node_5227>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_5227 {
    __hash_node_5227::ctor_dd1b(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0ecf(
    __location: *mut __hash_node_bd3b,
    __hash: usize,
    __na: allocator<__hash_node_bd3b>,
    __args: i32,
    __args_2: *mut set_i32,
) -> *mut __hash_node_bd3b {
    __hash_node_bd3b::ctor_fe02(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_2f37(
    __location: *mut __hash_node<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e>,
    __hash: usize,
    __na: allocator_3772,
    __args: i32,
    __args_2: *mut shared_ptr<WasmWrapperHandle>,
) -> *mut __hash_node<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e> {
    __hash_node::<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e>::ctor_575d(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0546(
    __location: *mut __hash_node<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value>,
    __hash: usize,
    __na: allocator_fb1f,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value> {
    __hash_node::<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value>::ctor_2f76(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_24ea(
    __location: *mut __hash_node<__hash_value_type_i32_948b, pair_const_i32_71f1>,
    __hash: usize,
    __na: *mut ZoneAllocator_f9a1,
    __args: *mut pair_const_i32_71f1,
) -> *mut __hash_node<__hash_value_type_i32_948b, pair_const_i32_71f1> {
    __hash_node::<__hash_value_type_i32_948b, pair_const_i32_71f1>::ctor_1ee8(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6bfe(
    __location: *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
    __hash: usize,
    __na: allocator_85cf,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32> {
    __hash_node::<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>::ctor_d6f9(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ef86(
    __location: *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
    __hash: usize,
    __na: allocator_85cf,
    __args: i32,
    __args_2: *mut base_SmallVector_fb147<i32, 32>,
) -> *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32> {
    __hash_node::<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>::ctor_6879(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b354(
    __location: *mut __hash_node_0e35,
    __hash: usize,
    __na: allocator<__hash_node_0e35>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: *mut tuple_8fad,
) -> *mut __hash_node_0e35 {
    __hash_node_0e35::ctor_0326(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0fb7(
    __location: *mut __hash_node<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo>,
    __hash: usize,
    __na: allocator_8a49,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo> {
    __hash_node::<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo>::ctor_2b3b(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4a0c(
    __location: *mut __hash_node<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo>,
    __hash: usize,
    __na: allocator_fe2d,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo> {
    __hash_node::<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo>::ctor_0dc2(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_123f(
    __location: *mut __hash_node_d8d5,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_d8d5>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_d8d5 {
    __hash_node_d8d5::ctor_35c5(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a140(
    __location: *mut __hash_node_5591,
    __hash: usize,
    __na: allocator<__hash_node_5591>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_5591 {
    __hash_node_5591::ctor_abb4(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_616d(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __hash: usize,
    __na: allocator_5c83,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    __hash_node::<__hash_value_type_string_i32, pair_const_string_i32>::ctor_aa0c(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_327d(
    __location: *mut __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr>,
    __hash: usize,
    __na: allocator_e3d5,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr> {
    __hash_node::<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr>::ctor_8edf(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b7d7(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __hash: usize,
    __na: allocator_5c83,
    __args: *mut basic_string<i8>,
    __args_2: *mut Builtin,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    __hash_node::<__hash_value_type_string_i32, pair_const_string_i32>::ctor_e35d(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_fd24(
    __location: *mut __hash_node<__hash_value_type_string_InstanceType, pair_const_string_InstanceType>,
    __hash: usize,
    __na: allocator_0066,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_InstanceType, pair_const_string_InstanceType> {
    __hash_node::<__hash_value_type_string_InstanceType, pair_const_string_InstanceType>::ctor_b860(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_2c3f(
    __location: *mut __hash_node_7615,
    __hash: usize,
    __na: allocator<__hash_node_7615>,
    __args: i32,
    __args_2: *mut vector_BigO,
) -> *mut __hash_node_7615 {
    __hash_node_7615::ctor_7f62(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_b343(
    __location: *mut __hash_node_4e92,
    __hash: usize,
    __na: allocator<__hash_node_4e92>,
    __args: i32,
    __args_2: *mut usize,
) -> *mut __hash_node_4e92 {
    __hash_node_4e92::ctor_547d(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_9aa9(
    __location: *mut __hash_node_54bb,
    __hash: usize,
    __na: allocator<__hash_node_54bb>,
    __args: u32,
    __args_2: *mut BranchHintMap,
) -> *mut __hash_node_54bb {
    __hash_node_54bb::ctor_6476(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_8128(
    __location: *mut __hash_node_d494,
    __hash: usize,
    __na: allocator<__hash_node_d494>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_d494 {
    __hash_node_d494::ctor_5dcc(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0539(
    __location: *mut __hash_node_d494,
    __hash: usize,
    __na: allocator<__hash_node_d494>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_d494 {
    __hash_node_d494::ctor_8f5d(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_9b08(
    __location: *mut __hash_node_d494,
    __hash: usize,
    __na: allocator<__hash_node_d494>,
    __args: u32,
    __args_2: *mut FunctionTypeFeedback,
) -> *mut __hash_node_d494 {
    __hash_node_d494::ctor_73e4(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_5af2(
    __location: *mut __hash_node_08ec,
    __hash: usize,
    __na: allocator<__hash_node_08ec>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const usize>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_08ec {
    __hash_node_08ec::ctor_50a1(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e850(
    __location: *mut __hash_node_08ec,
    __hash: usize,
    __na: allocator<__hash_node_08ec>,
    __args: *mut pair<usize, unique_ptr_i8_array>,
) -> *mut __hash_node_08ec {
    __hash_node_08ec::ctor_390d(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f428(
    __location: *mut __hash_node<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context>,
    __hash: usize,
    __na: allocator_2b16,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut usize>,
    __args_3: tuple_Isolate_ptr_ref_f986,
) -> *mut __hash_node<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context> {
    __hash_node::<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context>::ctor_d31a(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_62a3(
    __location: *mut __hash_node_98e3,
    __hash: usize,
    __na: allocator<__hash_node_98e3>,
    __args: usize,
    __args_2: *mut rt::c_void,
) -> *mut __hash_node_98e3 {
    __hash_node_98e3::ctor_5021(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_518e(
    __location: *mut __hash_node<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32>,
    __hash: usize,
    __na: allocator_ce01,
    __args: piecewise_construct_t,
    __args_2: tuple_JSDispatchHandle_ref,
    __args_3: __Cr_tuple_39ed7<*mut u32>,
) -> *mut __hash_node<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32> {
    __hash_node::<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32>::ctor_4fdf(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_613c(
    __location: *mut __hash_node_301c,
    __hash: usize,
    __na: allocator<__hash_node_301c>,
    __args: Builtin,
    __args_2: i32,
) -> *mut __hash_node_301c {
    __hash_node_301c::ctor_97f6(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_26a8(
    __location: *mut __hash_node<__hash_value_type_Handle_String__Handle_Object, pair_1640>,
    __hash: usize,
    __na: *mut ZoneAllocator_19d4,
    __args: pair_Handle_String__Handle_Cell,
) -> *mut __hash_node<__hash_value_type_Handle_String__Handle_Object, pair_1640> {
    __hash_node::<__hash_value_type_Handle_String__Handle_Object, pair_1640>::ctor_44f6(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4ee5(
    __location: *mut __hash_node_55d5,
    __hash: usize,
    __na: allocator<__hash_node_55d5>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut InstanceType>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_55d5 {
    __hash_node_55d5::ctor_da7a(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_cbb0(
    __location: *mut __hash_node_55d5,
    __hash: usize,
    __na: allocator<__hash_node_55d5>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const InstanceType>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_55d5 {
    __hash_node_55d5::ctor_35d0(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c81b(
    __location: *mut __hash_node_ebb4,
    __hash: usize,
    __na: allocator<__hash_node_ebb4>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_ebb4 {
    __hash_node_ebb4::ctor_a792(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d17d(
    __location: *mut __hash_node_ebb4,
    __hash: usize,
    __na: allocator<__hash_node_ebb4>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut *mut Isolate>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_ebb4 {
    __hash_node_ebb4::ctor_1179(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b5fa(
    __location: *mut __hash_node_013d,
    __hash: usize,
    __na: allocator<__hash_node_013d>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut *mut MutablePage>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_013d {
    __hash_node_013d::ctor_c7fd(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e742(
    __location: *mut __hash_node<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de>,
    __hash: usize,
    __na: *mut ZoneAllocator_3017,
    __args: *const Signature<ValueType>,
    __args_2: ModuleTypeIndex,
) -> *mut __hash_node<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de> {
    __hash_node::<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de>::ctor_ba1f(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1b79(
    __location: *mut __hash_node<__hash_value_type_c768, pair_0cf4>,
    __hash: usize,
    __na: allocator_fc35,
    __args: internal_Tagged_c3d49<EphemeronHashTable>,
    __args_2: *mut flat_hash_set_i32_Hash_i32_e113,
) -> *mut __hash_node<__hash_value_type_c768, pair_0cf4> {
    __hash_node::<__hash_value_type_c768, pair_0cf4>::ctor_3bda(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_7ef4(
    __location: *mut __hash_node<__hash_value_type_c768, pair_0cf4>,
    __hash: usize,
    __na: allocator_fc35,
    __args: *mut pair_0cf4,
) -> *mut __hash_node<__hash_value_type_c768, pair_0cf4> {
    __hash_node::<__hash_value_type_c768, pair_0cf4>::ctor_fe63(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_9e0b(
    __location: *mut __hash_node_be0e,
    __hash: usize,
    __na: allocator<__hash_node_be0e>,
    __args: Tagged_JSPrototype,
    __args_2: V8HeapExplorer_NativeContextTagInfo,
) -> *mut __hash_node_be0e {
    __hash_node_be0e::ctor_89dd(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_059c(
    __location: *mut __hash_node_e151,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_e151>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Node>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_e151 {
    __hash_node_e151::ctor_b33c(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3342(
    __location: *mut __hash_node_f869,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_f869>,
    __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> *mut __hash_node_f869 {
    __hash_node_f869::ctor_149b(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d998(
    __location: *mut __hash_node<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4>,
    __hash: usize,
    __na: *mut ZoneAllocator_0bbb,
    __args: *mut pair_const_RpoNumber_2ac4,
) -> *mut __hash_node<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4> {
    __hash_node::<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4>::ctor_ec88(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_da78(
    __location: *mut __hash_node_63f1,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_63f1>,
    __args: *mut pair<OpIndex, BaseData>,
) -> *mut __hash_node_63f1 {
    __hash_node_63f1::ctor_24da(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d25d(
    __location: *mut __hash_node_4776,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node_4776>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut OpIndex>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_4776 {
    __hash_node_4776::ctor_1170(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1181(
    __location: *mut __hash_node_911d,
    __hash: usize,
    __na: allocator<__hash_node_911d>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut *mut NativeModule>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_911d {
    __hash_node_911d::ctor_8a70(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1389(
    __location: *mut __hash_node_911d,
    __hash: usize,
    __na: allocator<__hash_node_911d>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut NativeModule>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_911d {
    __hash_node_911d::ctor_64ce(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0a24(
    __location: *mut __hash_node<__hash_value_type_String16_716b, pair_const_String16_041c>,
    __hash: usize,
    __na: allocator_6c1c,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_String16_716b, pair_const_String16_041c> {
    __hash_node::<__hash_value_type_String16_716b, pair_const_String16_041c>::ctor_2571(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_150b(
    __location: *mut __hash_node_67c9,
    __hash: usize,
    __na: allocator<__hash_node_67c9>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_67c9 {
    __hash_node_67c9::ctor_1536(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0a5e(
    __location: *mut __hash_node_4a94,
    __hash: usize,
    __na: allocator<__hash_node_4a94>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_4a94 {
    __hash_node_4a94::ctor_75c8(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3c7b(
    __location: *mut __hash_node_4a94,
    __hash: usize,
    __na: allocator<__hash_node_4a94>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_4a94 {
    __hash_node_4a94::ctor_7b8a(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_af0a(
    __location: *mut __hash_node_29fa,
    __hash: usize,
    __na: allocator<__hash_node_29fa>,
    __args: *mut shared_ptr<WasmWrapperHandle>,
) -> *mut __hash_node_29fa {
    __hash_node_29fa::ctor_4b93(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_fb77(
    __location: *mut __hash_node_string_void_ptr,
    __hash: usize,
    __na: allocator<__hash_node_string_void_ptr>,
    __args: *const basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    __hash_node_string_void_ptr::ctor_5a80(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_bbaf(
    __location: *mut __hash_node<u32, u32>,
    __hash: usize,
    __na: allocator___hash_node_u32_void_ptr,
    __args: i32,
) -> *mut __hash_node<u32, u32> {
    __hash_node::<u32, u32>::ctor_0451(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_bc04(
    __location: *mut __hash_node<String16, String16>,
    __hash: usize,
    __na: allocator___hash_node_String16_void_ptr,
    __args: *const String16,
) -> *mut __hash_node<String16, String16> {
    __hash_node::<String16, String16>::ctor_f4b2(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5134(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: *mut pair<*const i8, *const i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_d72f(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e3cc(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    __na: allocator_dbf3,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit> {
    __Cr___tree_node_c55ed::<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>::ctor_2466(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c5c5(
    __location: *mut __tree_node_b1f7,
    __na: allocator<__tree_node_b1f7>,
    __args: *mut u8,
    __args_2: *mut PageMemoryRegion,
) -> *mut __tree_node_b1f7 {
    __tree_node_b1f7::ctor_6420(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_3df1(
    __location: *mut __tree_node_a66a,
    __na: allocator<__tree_node_a66a>,
    __args: *mut *const rt::c_void,
    __args_2: *mut *mut rt::c_void,
) -> *mut __tree_node_a66a {
    __tree_node_a66a::ctor_2307(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_b326(
    __location: *mut __tree_node_53ab,
    __na: *mut ZoneAllocator<__tree_node_53ab>,
    __args: i32,
    __args_2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
) -> *mut __tree_node_53ab {
    __tree_node_53ab::ctor_c1c4(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_bd70(
    __location: *mut __tree_node_cc8f,
    __na: allocator<__tree_node_cc8f>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_cc8f {
    __tree_node_cc8f::ctor_5611(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c820(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __na: allocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_0153(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_cda0(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __na: *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args: u32,
    __args_2: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_50d1(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_0e6e(
    __location: *mut __tree_node_84b9,
    __na: allocator<__tree_node_84b9>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_84b9 {
    __tree_node_84b9::ctor_3615(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_80ba(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
    __na: allocator_e916,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script> {
    __Cr___tree_node_c55ed::<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>::ctor_7260(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_fee1(
    __location: *mut __tree_node_f713,
    __na: allocator<__tree_node_f713>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_f713 {
    __tree_node_f713::ctor_49d2(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3a4f(
    __location: *mut __tree_node_1ad7,
    __na: allocator<__tree_node_1ad7>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_1ad7 {
    __tree_node_1ad7::ctor_2d82(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_95d3(
    __location: *mut __tree_node_05fb,
    __na: allocator<__tree_node_05fb>,
    __args: isize,
    __args_2: *mut InjectedScript_ProtocolPromiseHandler,
) -> *mut __tree_node_05fb {
    __tree_node_05fb::ctor_853c(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_e2ed(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
    __na: allocator_c2e5,
    __args: piecewise_construct_t,
    __args_2: tuple_pair_i32_String16_ref,
    __args_3: __Cr_tuple_39ed7<*mut f64>,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64> {
    __Cr___tree_node_c55ed::<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>::ctor_f155(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1e8e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
    __na: allocator_55cf,
    __args: piecewise_construct_t,
    __args_2: tuple_pair_i32_String16_ref,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32> {
    __Cr___tree_node_c55ed::<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>::ctor_3ce4(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7b15(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
    __na: allocator_9b4d,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_pair_usize_usize_ref_de7e6,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32> {
    __Cr___tree_node_c55ed::<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>::ctor_3579(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7873(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>,
    __na: allocator_ce6d,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize> {
    __Cr___tree_node_c55ed::<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>::ctor_1d8e(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3ac8(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_b457(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c967(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_bda3(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b580(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    __na: allocator_28b7,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    __Cr___tree_node_c55ed::<__value_type_string_usize, pair_const_string_usize>::ctor_1c04(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8f8a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    __na: allocator_c6d6,
    __args: *mut pair_const_string_OrderedStats,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats> {
    __Cr___tree_node_c55ed::<__value_type_string_OrderedStats, pair_const_string_OrderedStats>::ctor_006d(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_feda(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    __na: allocator_f909,
    __args: *mut pair_const_string_PhaseStats,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats> {
    __Cr___tree_node_c55ed::<__value_type_string_PhaseStats, pair_const_string_PhaseStats>::ctor_46e9(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9c41(
    __location: *mut __tree_node_73e4,
    __na: *mut ZoneAllocator<__tree_node_73e4>,
    __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
) -> *mut __tree_node_73e4 {
    __tree_node_73e4::ctor_41c0(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a59e(
    __location: *mut __tree_node___value_type_u8_u8_void_ptr,
    __na: allocator<__tree_node___value_type_u8_u8_void_ptr>,
    __args: u8,
    __args_2: i32,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    __tree_node___value_type_u8_u8_void_ptr::ctor_7c56(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_9188(
    __location: *mut __tree_node___value_type_u32_bool_void_ptr,
    __na: *mut ZoneAllocator<__tree_node___value_type_u32_bool_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    __tree_node___value_type_u32_bool_void_ptr::ctor_a164(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8a40(
    __location: *mut __tree_node_0f1e,
    __na: allocator<__tree_node_0f1e>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const u32>,
    __args_3: __Cr_tuple_39ed7<*mut usize>,
) -> *mut __tree_node_0f1e {
    __tree_node_0f1e::ctor_fdd3(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_db32(
    __location: *mut __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
    __na: *mut ZoneAllocator_7cd5,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d> {
    __Cr___tree_node_c55ed::<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>::ctor_ea21(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f50a(
    __location: *mut __tree_node_97ae,
    __na: *mut ZoneAllocator<__tree_node_97ae>,
    __args: u32,
    __args_2: *mut Zone,
) -> *mut __tree_node_97ae {
    __tree_node_97ae::ctor_9ebb(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_1893(
    __location: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    __na: allocator_4deb,
    __args: *mut pair_const_u32_NameMap,
) -> *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap> {
    __Cr___tree_node_c55ed::<__value_type_u32_NameMap, pair_const_u32_NameMap>::ctor_c507(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_df4e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    __na: allocator_f4fb,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a> {
    __Cr___tree_node_c55ed::<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>::ctor_7154(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8766(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    __na: allocator_f4fb,
    __args: *mut pair_Isolate_ptr_3e0a,
) -> *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a> {
    __Cr___tree_node_c55ed::<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>::ctor_ed69(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4f2c(
    __location: *mut __tree_node_adf4,
    __na: allocator<__tree_node_adf4>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_adf4 {
    __tree_node_adf4::ctor_53b3(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7aa5(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut Throw,
    __args_2: *mut ThrowSourceRanges,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_bce0(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_67c2(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut SwitchStatement,
    __args_2: *mut SwitchStatementSourceRanges,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_654e(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_39a3(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut Suspend,
    __args_2: *mut SuspendSourceRanges,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_a8d9(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_7d24(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut Block,
    __args_2: *mut BlockSourceRanges,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_8ac6(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_2ab9(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut JumpStatement,
    __args_2: *mut JumpStatementSourceRanges,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_aaca(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_056e(
    __location: *mut __tree_node_5e68,
    __na: *mut ZoneAllocator<__tree_node_5e68>,
    __args: MoveKey,
    __args_2: i32,
) -> *mut __tree_node_5e68 {
    __tree_node_5e68::ctor_3ad0(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_40aa(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_Node_ptr_ZoneCompactSet_MapRef,
        pair_Node_ptr_ZoneCompactSet_MapRef,
    >,
    __na: *mut ZoneAllocator_92ec,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Node>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef> {
    __Cr___tree_node_c55ed::<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>::ctor_5064(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_21e0(
    __location: *mut __tree_node_f711,
    __na: *mut ZoneAllocator<__tree_node_f711>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Node>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_f711 {
    __tree_node_f711::ctor_566f(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_52e9(
    __location: *mut __tree_node_b09d,
    __na: *mut ZoneAllocator<__tree_node_b09d>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
) -> *mut __tree_node_b09d {
    __tree_node_b09d::ctor_50da(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7ba3(
    __location: *mut __tree_node_b09d,
    __na: *mut ZoneAllocator<__tree_node_b09d>,
    __args: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
) -> *mut __tree_node_b09d {
    __tree_node_b09d::ctor_5af3(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_27cd(
    __location: *mut __tree_node_817c,
    __na: *mut ZoneAllocator<__tree_node_817c>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const OpIndex>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_817c {
    __tree_node_817c::ctor_fdf8(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0e4b(
    __location: *mut __tree_node_97bc,
    __na: allocator<__tree_node_97bc>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const OpIndex>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_97bc {
    __tree_node_97bc::ctor_b2ec(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ac62(
    __location: *mut __tree_node_bc6c,
    __na: allocator<__tree_node_bc6c>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const OpIndex>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_bc6c {
    __tree_node_bc6c::ctor_8ad2(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3d8e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf>,
    __na: *mut ZoneAllocator_0b7b,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
    __args_3: __Cr_tuple_39ed7<*mut *mut Zone>,
) -> *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf> {
    __Cr___tree_node_c55ed::<__value_type_bf72, pair_71cf>::ctor_c9db(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8a3d(
    __location: *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf>,
    __na: *mut ZoneAllocator_0b7b,
    __args: *mut InlinedAllocation,
    __args_2: *mut Zone,
) -> *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf> {
    __Cr___tree_node_c55ed::<__value_type_bf72, pair_71cf>::ctor_836a(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_ff5a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
    __na: *mut ZoneAllocator_2b9a,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Capture>,
    __args_3: __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
) -> *mut __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94> {
    __Cr___tree_node_c55ed::<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>::ctor_c467(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_76eb(
    __location: *mut __tree_node_e851,
    __na: allocator<__tree_node_e851>,
    __args: *const NativeModuleCache_Key,
    __args_2: *mut optional_weak_ptr_NativeModule,
) -> *mut __tree_node_e851 {
    __tree_node_e851::ctor_72c8(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_0023(
    __location: *mut __tree_node_e851,
    __na: allocator<__tree_node_e851>,
    __args: *mut NativeModuleCache_Key,
    __args_2: *const nullopt_t,
) -> *mut __tree_node_e851 {
    __tree_node_e851::ctor_447c(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_96f2(
    __location: *mut __tree_node_b6a4,
    __na: allocator<__tree_node_b6a4>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_b6a4 {
    __tree_node_b6a4::ctor_c169(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_48a9(
    __location: *mut __tree_node_2b94,
    __na: allocator<__tree_node_2b94>,
    __args: *const String16,
    __args_2: *mut unique_ptr_Location,
) -> *mut __tree_node_2b94 {
    __tree_node_2b94::ctor_945b(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_6a41(
    __location: *mut __tree_node_3e1f,
    __na: allocator<__tree_node_3e1f>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_3e1f {
    __tree_node_3e1f::ctor_f339(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_acb5(
    __location: *mut __tree_node_string_void_ptr,
    __na: allocator<__tree_node_string_void_ptr>,
    __args: *const basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_41f7(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7ef5(
    __location: *mut __tree_node_string_void_ptr,
    __na: allocator<__tree_node_string_void_ptr>,
    __args: *mut basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_1cda(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8550(
    __location: *mut __Cr___tree_node_c55ed<String16, String16>,
    __na: allocator___tree_node_String16_void_ptr,
    __args: *const String16,
) -> *mut __Cr___tree_node_c55ed<String16, String16> {
    __Cr___tree_node_c55ed::<String16, String16>::ctor_88f4(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_optional_Value_f29d(
    __location: *mut __Cr_optional_15d95<u32>,
    __v: *const __Cr_optional_15d95<temporal_rs_Unit>,
) -> *mut __Cr_optional_15d95<u32> {
    __Cr_optional_15d95::<u32>::ctor_Unit_0(__location, __v);
    __location
}

#[inline]
pub unsafe fn construct_at_0d6e(
    __location: *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr> {
    pair::<i32, map_i32_V8InspectorSessionImpl_ptr>::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_430fa(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_10de(
    __location: *mut pair<i32, set_i32>,
    __u1: i32,
    __u2: *mut set_i32,
) -> *mut pair<i32, set_i32> {
    pair::<i32, set_i32>::ctor_i32_ref_set_Builtin_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_6e91(
    __location: *mut pair_const_i32_71f1,
    p1: *mut pair_const_i32_71f1,
) -> *mut pair_const_i32_71f1 {
    pair_const_i32_71f1::ctor_pair_const_i32_71f1_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2a76(
    __location: *mut pair_const_i32_SmallVector_i32_32,
    __u1: i32,
    __u2: *mut base_SmallVector_fb147<i32, 32>,
) -> *mut pair_const_i32_SmallVector_i32_32 {
    pair_const_i32_SmallVector_i32_32::ctor_i32_ref_SmallVector_i32_32_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_263c(
    __location: *mut pair<i32, AllocationTracker_ScriptData>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut i32>,
    __second_args: tuple_8fad,
) -> *mut pair<i32, AllocationTracker_ScriptData> {
    pair::<i32, AllocationTracker_ScriptData>::ctor_i32_ref_588a(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_fa4d(
    __location: *mut pair<i32, String16>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, String16> {
    pair::<i32, String16>::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_feeef(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1e61(
    __location: *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, V8ConsoleMessageStorage_PerContextData> {
    pair::<i32, V8ConsoleMessageStorage_PerContextData>::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_89384(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_b605(
    __location: *mut pair_const_pair_i32_String16_f64,
    __pc: piecewise_construct_t,
    __first_args: tuple_pair_i32_String16_ref,
    __second_args: __Cr_tuple_39ed7<*mut f64>,
) -> *mut pair_const_pair_i32_String16_f64 {
    pair_const_pair_i32_String16_f64::ctor_pair_i32_String16_ref_f64_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_ea8e(
    __location: *mut pair_const_pair_i32_String16_i32,
    __pc: piecewise_construct_t,
    __first_args: tuple_pair_i32_String16_ref,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_pair_i32_String16_i32 {
    pair_const_pair_i32_String16_i32::ctor_pair_i32_String16_ref_piecewise_construct_t_tuple_pair_i32_String16_r(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d0b9(
    __location: *mut pair_const_string_const_string,
    __p: *mut pair<*const i8, *const i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_const_i8_ptr_const_i8_ptr_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_1c2a(
    __location: *mut pair_const_string_MeasureUnit,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_MeasureUnit {
    pair_const_string_MeasureUnit::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_315ea(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_97da(
    __location: *mut pair_const_string_i32,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_9d032(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cfdc(
    __location: *mut pair_const_string_pair_usize_usize,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_pair_usize_usize {
    pair_const_string_pair_usize_usize::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f07ee(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_74a5(
    __location: *mut pair_const_string_const_string,
    __p: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_string_string_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_9dc1(
    __location: *mut pair_const_string_const_string,
    __t1: *const basic_string<i8>,
    __t2: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_44ee(__location, __t1, __t2);
    __location
}

#[inline]
pub unsafe fn construct_at_65ad(
    __location: *mut pair_const_string_const_string,
    p1: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_pair_const_string_string_ref_f990e(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2df2(
    __location: *mut pair_const_string_vector_Flag_ptr,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_vector_Flag_ptr {
    pair_const_string_vector_Flag_ptr::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_d0e34(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1718(
    __location: *mut pair_const_string_usize,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_usize {
    pair_const_string_usize::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_730ed(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3929(
    __location: *mut pair_const_string_i32,
    __u1: *mut basic_string<i8>,
    __u2: *mut Builtin,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::__Cr_ctor_string_ref_T_155_d32c7(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_4cff(
    __location: *mut pair_const_string_OrderedStats,
    __p: *mut pair_const_string_OrderedStats,
) -> *mut pair_const_string_OrderedStats {
    pair_const_string_OrderedStats::ctor_string_OrderedStats_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_38d9(
    __location: *mut pair_const_string_PhaseStats,
    __p: *mut pair_const_string_PhaseStats,
) -> *mut pair_const_string_PhaseStats {
    pair_const_string_PhaseStats::ctor_string_PhaseStats_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_c6b0(
    __location: *mut pair_const_string_InstanceType,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_InstanceType {
    pair_const_string_InstanceType::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_15f7b(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cad0(
    __location: *mut pair<u32, vector_UniqueArray_i8>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const u32>,
    __second_args: __Cr_tuple_39ed7<*mut usize>,
) -> *mut pair<u32, vector_UniqueArray_i8> {
    pair::<u32, vector_UniqueArray_i8>::ctor_u32_ref_usize_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_af74(
    __location: *mut pair_const_u32_NameMap,
    __p: *mut pair_const_u32_NameMap,
) -> *mut pair_const_u32_NameMap {
    pair_const_u32_NameMap::ctor_u32_NameMap_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_2722(
    __location: *mut pair<u32, BranchHintMap>,
    __u1: u32,
    __u2: *mut BranchHintMap,
) -> *mut pair<u32, BranchHintMap> {
    pair::<u32, BranchHintMap>::ctor_u32_ref_BranchHintMap_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_9261(
    __location: *mut pair<u32, FunctionTypeFeedback>,
    __u1: u32,
    __u2: *mut FunctionTypeFeedback,
) -> *mut pair<u32, FunctionTypeFeedback> {
    pair::<u32, FunctionTypeFeedback>::ctor_u32_ref_FunctionTypeFeedback_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_8474(
    __location: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    p1: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> *mut pair<PropertyAccessTarget, PropertyAccessInfo> {
    pair::<PropertyAccessTarget, PropertyAccessInfo>::ctor_pair_454e_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_42f9(
    __location: *mut pair<OpIndex, BaseData>,
    p1: *mut pair<OpIndex, BaseData>,
) -> *mut pair<OpIndex, BaseData> {
    pair::<OpIndex, BaseData>::ctor_pair_const_OpIndex_BaseData_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_26e5(
    __location: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __u1: *const NativeModuleCache_Key,
    __u2: *mut optional_weak_ptr_NativeModule,
) -> *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule> {
    pair::<NativeModuleCache_Key, optional_weak_ptr_NativeModule>::ctor_Key_ref_6c7d(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_8ed4(
    __location: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __u1: *mut NativeModuleCache_Key,
    __u2: *const nullopt_t,
) -> *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule> {
    pair::<NativeModuleCache_Key, optional_weak_ptr_NativeModule>::ctor_Key_ref_nullopt_t_ref_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_7c4e(
    __location: *mut pair_3afd,
    __u1: *const WasmCode,
    __u2: *mut UniqueArray<u8>,
) -> *mut pair_3afd {
    pair_3afd::ctor_WasmCode_ptr_ref_d90f(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_0881(
    __location: *mut pair_const_String16_041c,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_String16_041c {
    pair_const_String16_041c::__Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__3952f(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f0c6(
    __location: *mut pair<String16, unique_ptr_Location>,
    __u1: *const String16,
    __u2: *mut unique_ptr_Location,
) -> *mut pair<String16, unique_ptr_Location> {
    pair::<String16, unique_ptr_Location>::ctor_String16_ref_T_155(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_eae7(
    __location: *mut pair<String16, unordered_set_i32>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, unordered_set_i32> {
    pair::<String16, unordered_set_i32>::__Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__f892d(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_de40(
    __location: *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo> {
    pair::<String16, V8DebuggerAgentImpl_BreakpointInfo>::__Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__a5acd(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_05f5(
    __location: *mut pair<String16, *mut PropertyPreview>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, *mut PropertyPreview> {
    pair::<String16, *mut PropertyPreview>::__Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__235eb(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_06d2(
    __location: *mut pair<String16, *mut PropertyPreview>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, *mut PropertyPreview> {
    pair::<String16, *mut PropertyPreview>::__Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__7473e(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_079a(
    __location: *mut pair<i32, String16>,
    p1: *mut pair<i32, String16>,
) -> *mut pair<i32, String16> {
    pair::<i32, String16>::ctor_pair_i32_String16_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2315(
    __location: *mut pair_const_string_const_string,
    p1: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_pair_string_string_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_ac5f(
    __location: *mut pair_u32_CallTargetVector,
    __u1: u32,
    __u2: *mut base_SmallVector_fb147<CallTarget, 4>,
) -> *mut pair_u32_CallTargetVector {
    pair_u32_CallTargetVector::ctor_u32_ref_CallTargetVector_ref_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_68d2(
    __location: *mut pair_Global_Context_const_i8_ptr,
    __u1: *mut Global<Context>,
    __u2: *mut *const i8,
) -> *mut pair_Global_Context_const_i8_ptr {
    pair_Global_Context_const_i8_ptr::ctor_Global_Context_i8_ptr_ref_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_a265(
    __location: *mut pair_Global_Context_const_i8_ptr,
    p1: *mut pair_Global_Context_const_i8_ptr,
) -> *mut pair_Global_Context_const_i8_ptr {
    pair_Global_Context_const_i8_ptr::ctor_pair_Global_Context_const_i8_ptr_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_55c7(
    __location: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
    __second_args: __Cr_tuple_39ed7<*mut i32>,
) -> *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote> {
    pair::<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>::ctor_b950(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6e05(
    __location: *mut pair_71cf,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
    __second_args: __Cr_tuple_39ed7<*mut *mut Zone>,
) -> *mut pair_71cf {
    pair_71cf::ctor_d084(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_2bb8(
    __location: *mut pair_71cf,
    __u1: *mut InlinedAllocation,
    __u2: *mut Zone,
) -> *mut pair_71cf {
    pair_71cf::ctor_49a2(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_01ae(
    __location: *mut pair<String16, unique_ptr_DictionaryValue>,
    p1: *mut pair<String16, unique_ptr_DictionaryValue>,
) -> *mut pair<String16, unique_ptr_DictionaryValue> {
    pair::<String16, unique_ptr_DictionaryValue>::ctor_pair_String16_5977_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr_string_ptr_i8_ptr_allocator_i8_ref_35(
    __location: *mut basic_string<i8>,
    __s: *const i8,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor_0(__location, __s, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr_string_ptr_i8_ptr_usize_allocator_i8_ref_35(
    __location: *mut basic_string<i8>,
    __s: *const i8,
    __n: usize,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor_i8_ptr(__location, __s, __n, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr_string_ref(
    __location: *mut basic_string<i8>,
    __str: *const basic_string<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(__location, __str);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr_string_view_ref(
    __location: *mut basic_string<i8>,
    __t: basic_string_view<i8, char_traits_i8>,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor_string_view_0(__location, __t, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_string_view_6d00(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    rt::new_at(__location, <basic_string<i8>>::to_string_view(__args))
}

#[inline]
pub unsafe fn construct_at_34d9(
    __location: *mut unordered_map_9342,
    __u: *mut unordered_map_9342,
) -> *mut unordered_map_9342 {
    unordered_map_9342::ctor(__location, __u);
    __location
}

#[inline]
pub unsafe fn construct_at_361d(
    __location: *mut __Cr_vector_pair_fn_void_ptr_13e9a,
    __x: *const __Cr_vector_pair_fn_void_ptr_13e9a,
) -> *mut __Cr_vector_pair_fn_void_ptr_13e9a {
    __Cr_vector_pair_fn_void_ptr_13e9a::__Cr_ctor_T_0fdd7(__location, __x);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_u8_vector_u8_ptr___wrap_iter_const_u8_ptr(
    __location: *mut vector_JsType,
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
) -> *mut vector_JsType {
    vector_JsType::__Cr_ctor_T_T_211_1a8e7(__location, __first, __last);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_u8_vector_u8_ptr(
    __location: *mut vector_JsType,
    __x: *const vector_JsType,
) -> *mut vector_JsType {
    vector_JsType::__Cr_ctor_T_02379(__location, __x);
    __location
}

#[inline]
pub unsafe fn construct_at_bfa8(
    __location: *mut CompiledWasmModule,
    p1: *mut CompiledWasmModule,
) -> *mut CompiledWasmModule {
    CompiledWasmModule::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_MicrotasksScope_c4ba(
    __location: *mut MicrotasksScope,
    isolate: *mut crate::include::v8_isolate::Isolate,
    microtask_queue: *mut MicrotaskQueue,
    type_: MicrotasksScope_Type,
) -> *mut MicrotasksScope {
    MicrotasksScope::ctor_Isolate_ptr(__location, isolate, microtask_queue, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_WasmStreaming_2192(
    __location: *mut WasmStreaming,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> *mut WasmStreaming {
    WasmStreaming::ctor(__location, unique_ptr_WasmStreamingImpl::new(__args));
    __location
}

#[inline]
pub unsafe fn construct_at_42f0(__location: *mut RandomNumberGenerator, seed: isize) -> *mut RandomNumberGenerator {
    RandomNumberGenerator::ctor_isize(__location, seed);
    __location
}

#[inline]
pub unsafe fn construct_at_e4b0(
    __location: *mut base_SmallVector_fb147<OpIndex, 2>,
) -> *mut base_SmallVector_fb147<OpIndex, 2> {
    *__location = rt::zeroed!(base_SmallVector_fb147<OpIndex, 2>);
    <base_SmallVector_fb147<OpIndex, 2>>::ctor::<{ base_kInlineSize_be768 }>(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_UniqueArray_i8_5fb2(
    __location: *mut UniqueArray<i8>,
    other: *mut UniqueArray<i8>,
) -> *mut UniqueArray<i8> {
    <UniqueArray<i8>>::base_ctor_T_79_06f03(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_7a9f(
    __location: *mut UniqueArray<u8, *const u8>,
    other: *mut UniqueArray<u8, *const u8>,
) -> *mut UniqueArray<u8, *const u8> {
    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_BreakLocation_BreakLocation_ptr(
    __location: *mut BreakLocation,
    line_number: i32,
    column_number: i32,
    type_: BreakLocationType,
) -> *mut BreakLocation {
    BreakLocation::ctor(__location, line_number, column_number, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_f7c4(
    __location: *mut SideEffectCheckScope,
    isolate: *mut crate::include::v8_isolate::Isolate,
) -> *mut SideEffectCheckScope {
    SideEffectCheckScope::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_1787(
    __location: *mut AsyncCompilationResolver,
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<Promise_Resolver>,
) -> *mut AsyncCompilationResolver {
    AsyncCompilationResolver::ctor(__location, isolate, context, promise_resolver);
    __location
}

#[inline]
pub unsafe fn construct_at_3e7f(
    __location: *mut AsyncInstantiateCompileResultResolver,
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<Promise_Resolver>,
    imports: Local<Value>,
) -> *mut AsyncInstantiateCompileResultResolver {
    AsyncInstantiateCompileResultResolver::ctor(__location, isolate, context, promise_resolver, imports);
    __location
}

#[inline]
pub unsafe fn construct_at_49f6(
    __location: *mut DefaultInSandboxAllocator,
    sandbox: *mut Sandbox,
) -> *mut DefaultInSandboxAllocator {
    DefaultInSandboxAllocator::ctor(__location, sandbox);
    __location
}

#[inline]
pub unsafe fn construct_at_Part_Part_ptr(__location: *mut Part, p1: *mut Part) -> *mut Part {
    Part::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_PatternData_PatternData_ptr(
    __location: *mut PatternData,
    p1: *const PatternData,
) -> *mut PatternData {
    PatternData::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_PatternItem_PatternItem_ptr(
    __location: *mut PatternItem,
    p1: *const PatternItem,
) -> *mut PatternItem {
    PatternItem::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_0c07(
    __location: *mut SweepingOnMutatorThreadForGlobalHandlesScope,
    isolate: *mut Isolate,
) -> *mut SweepingOnMutatorThreadForGlobalHandlesScope {
    SweepingOnMutatorThreadForGlobalHandlesScope::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_5d34(
    __location: *mut WeakProcessingForGlobalHandlesScope,
    traced_handles: *mut TracedHandles,
) -> *mut WeakProcessingForGlobalHandlesScope {
    WeakProcessingForGlobalHandlesScope::ctor(__location, traced_handles);
    __location
}

#[inline]
pub unsafe fn construct_at_BitVector_BitVector_ptr(
    __location: *mut BitVector,
    length: i32,
    zone: *mut Zone,
) -> *mut BitVector {
    BitVector::ctor_i32(__location, length, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_CodeCommentEntry_f802(
    __location: *mut CodeCommentEntry,
    p1: *mut CodeCommentEntry,
) -> *mut CodeCommentEntry {
    CodeCommentEntry::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_CompactionSpace_3222(
    __location: *mut CompactionSpace,
    heap: *mut Heap,
    id: AllocationSpace,
    executable: Executability,
    compaction_space_kind: CompactionSpaceKind,
    destination_heap: CompactionSpace_DestinationHeap,
) -> *mut CompactionSpace {
    CompactionSpace::ctor(__location, heap, id, executable, compaction_space_kind, destination_heap);
    __location
}

#[inline]
pub unsafe fn construct_at_Counters_Counters_ptr(__location: *mut Counters, isolate: *mut Isolate) -> *mut Counters {
    Counters::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_CoverageFunction_3fd6(
    __location: *mut CoverageFunction,
    p1: *const CoverageFunction,
) -> *mut CoverageFunction {
    CoverageFunction::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_a29a(
    __location: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    p1: *const DebugEvaluate_ContextBuilder_ContextChainElement,
) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
    DebugEvaluate_ContextBuilder_ContextChainElement::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_edb2(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut Isolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut unique_ptr_UnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    rt::new_at(
        __location,
        DeferredFinalizationJobData::new_Isolate_ptr(
            __args,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(__args_3),
            unique_ptr_UnoptimizedCompilationJob::new(__args_4),
        ),
    )
}

#[inline]
pub unsafe fn construct_at_e138(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut LocalIsolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut unique_ptr_UnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    DeferredFinalizationJobData::ctor(
        __location,
        __args,
        __args_3,
        unique_ptr_UnoptimizedCompilationJob::new(__args_4),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_77af(__location: *mut DisallowJavascriptExecution) -> *mut DisallowJavascriptExecution {
    DisallowJavascriptExecution::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_c7c2(
    __location: *mut DisallowSideEffectsInInterruptHandler,
    isolate: *mut Isolate,
) -> *mut DisallowSideEffectsInInterruptHandler {
    DisallowSideEffectsInInterruptHandler::ctor_Isolate_ptr(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_511a(
    __location: *mut EmbedderStackStateScope,
    heap: *mut Heap,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> *mut EmbedderStackStateScope {
    EmbedderStackStateScope::ctor(__location, heap, origin, stack_state);
    __location
}

#[inline]
pub unsafe fn construct_at_d6ef(
    __location: *mut FastJsonStringifier<u16>,
    isolate: *mut Isolate,
) -> *mut FastJsonStringifier<u16> {
    FastJsonStringifier::<u16>::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_FeedbackNexus_FeedbackNexus_ptr(
    __location: *mut FeedbackNexus,
    isolate: *mut Isolate,
    vector: Handle<FeedbackVector>,
    slot: FeedbackSlot,
) -> *mut FeedbackNexus {
    FeedbackNexus::ctor(__location, isolate, vector, slot);
    __location
}

#[inline]
pub unsafe fn construct_at_d47f(
    __location: *mut FinalizeUnoptimizedCompilationData,
    isolate: *mut LocalIsolate,
    function_handle: Handle<SharedFunctionInfo>,
    coverage_info: MaybeHandle<CoverageInfo>,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) -> *mut FinalizeUnoptimizedCompilationData {
    FinalizeUnoptimizedCompilationData::ctor(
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
pub unsafe fn construct_at_052d(
    __location: *mut GlobalSafepointScope,
    initiator: *mut Isolate,
) -> *mut GlobalSafepointScope {
    GlobalSafepointScope::ctor(__location, initiator);
    __location
}

#[inline]
pub unsafe fn construct_at_HandlerTable_HandlerTable_ptr(
    __location: *mut HandlerTable,
    bytecode_array: internal_Tagged_c3d49<BytecodeArray>,
) -> *mut HandlerTable {
    HandlerTable::ctor_Tagged_BytecodeArray(__location, bytecode_array);
    __location
}

#[inline]
pub unsafe fn construct_at_HeapEntry_HeapEntry_ptr(
    __location: *mut HeapEntry,
    snapshot: *mut HeapSnapshot,
    index: i32,
    type_: HeapEntry_Type,
    name: *const i8,
    id: u32,
    self_size: usize,
    trace_node_id: u32,
) -> *mut HeapEntry {
    HeapEntry::ctor(__location, snapshot, index, type_, name, id, self_size, trace_node_id);
    __location
}

#[inline]
pub unsafe fn construct_at_HeapGraphEdge_HeapGraphEdge_ptr(
    __location: *mut HeapGraphEdge,
    type_: HeapGraphEdge_Type,
    index: i32,
    from: *mut HeapEntry,
    to: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    HeapGraphEdge::ctor(__location, type_, index, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_HeapGraphEdge_HeapGraphEdge_ptr_i8_ptr(
    __location: *mut HeapGraphEdge,
    type_: HeapGraphEdge_Type,
    name: *const i8,
    from: *mut HeapEntry,
    to: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    HeapGraphEdge::ctor_i8_ptr(__location, type_, name, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_ICInfo_ICInfo_ptr(__location: *mut ICInfo) -> *mut ICInfo {
    ICInfo::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_0607(
    __location: *mut IcuBreakIteratorWithText,
    __args: *mut unique_ptr_BreakIterator,
) -> *mut IcuBreakIteratorWithText {
    IcuBreakIteratorWithText::ctor(__location, unique_ptr_BreakIterator::new(__args));
    __location
}

#[inline]
pub unsafe fn construct_at_3dce(
    __location: *mut IcuBreakIteratorWithText,
    __args: *mut Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle<String_>,
) -> *mut IcuBreakIteratorWithText {
    IcuBreakIteratorWithText::ctor_Isolate_ptr(__location, __args, unique_ptr_BreakIterator::new(__args_3), *__args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_63b7(__location: *mut IsolateSafepointScope, heap: *mut Heap) -> *mut IsolateSafepointScope {
    IsolateSafepointScope::ctor(__location, heap);
    __location
}

#[inline]
pub unsafe fn construct_at_fd4f(__location: *mut LinearAreaOriginalData) -> *mut LinearAreaOriginalData {
    *__location = rt::zeroed!(LinearAreaOriginalData);
    LinearAreaOriginalData::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_MainAllocator_MainAllocator_ptr_LocalHeap_ptr(
    __location: *mut MainAllocator,
    heap: *mut LocalHeap,
    space: *mut SpaceWithLinearArea,
    is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
    allocation_info: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    MainAllocator::ctor_LocalHeap_ptr(__location, heap, space, is_new_generation, allocation_info);
    __location
}

#[inline]
pub unsafe fn construct_at_MainAllocator_MainAllocator_ptr(
    __location: *mut MainAllocator,
    heap: *mut Heap,
    space: *mut SpaceWithLinearArea,
    p3: MainAllocator_InGCTag,
) -> *mut MainAllocator {
    MainAllocator::ctor(__location, heap, space, p3);
    __location
}

#[inline]
pub unsafe fn construct_at_Local_865f(
    __location: *mut MarkingWorklists_Local,
    __args: *mut MarkingWorklists,
) -> *mut MarkingWorklists_Local {
    MarkingWorklists_Local::ctor(
        __location,
        __args,
        unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e2d8(
    __location: *mut MemoryAllocator_MemoryChunkAllocationResult,
    p1: *mut MemoryAllocator_MemoryChunkAllocationResult,
) -> *mut MemoryAllocator_MemoryChunkAllocationResult {
    MemoryAllocator_MemoryChunkAllocationResult::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5a5f(
    __location: *mut MemoryPool_PooledVirtualMemory,
    p1: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    MemoryPool_PooledVirtualMemory::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_OFStream_OFStream_ptr(__location: *mut OFStream, f: *mut _IO_FILE) -> *mut OFStream {
    OFStream::ctor(__location, f);
    __location
}

#[inline]
pub unsafe fn construct_at_3d08(__location: *mut OperationsBarrier) -> *mut OperationsBarrier {
    *__location = rt::zeroed!(OperationsBarrier);
    OperationsBarrier::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_ParkedMutexGuard_d281(
    __location: *mut ParkedMutexGuard,
    local_isolate: *mut LocalIsolate,
    mutex: *mut Mutex,
) -> *mut ParkedMutexGuard {
    ParkedMutexGuard::ctor_LocalIsolate_ptr(__location, local_isolate, mutex);
    __location
}

#[inline]
pub unsafe fn construct_at_0611(
    __location: *mut PerClientSafepointData,
    isolate: *mut Isolate,
) -> *mut PerClientSafepointData {
    PerClientSafepointData::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_a0b5(
    __location: *mut PerClientSafepointData,
    p1: *mut PerClientSafepointData,
) -> *mut PerClientSafepointData {
    PerClientSafepointData::ctor_PerClientSafepointData_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_PooledPage_PooledPage_ptr(
    __location: *mut PooledPage,
    p1: *mut PooledPage,
) -> *mut PooledPage {
    PooledPage::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_SafepointScope_b58a(
    __location: *mut SafepointScope,
    initiator: *mut Isolate,
    p2: GlobalSafepointForSharedSpaceIsolateTag,
) -> *mut SafepointScope {
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(__location, initiator, p2);
    __location
}

#[inline]
pub unsafe fn construct_at_StdoutStream_StdoutStream_ptr(__location: *mut StdoutStream) -> *mut StdoutStream {
    StdoutStream::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_VirtualMemory_VirtualMemory_ptr(
    __location: *mut VirtualMemory,
    other: *mut VirtualMemory,
) -> *mut VirtualMemory {
    VirtualMemory::ctor_VirtualMemory_ref(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_Zone_Zone_ptr(
    __location: *mut Zone,
    allocator: *mut AccountingAllocator,
    name: *const i8,
) -> *mut Zone {
    Zone::ctor(__location, allocator, name);
    __location
}

#[inline]
pub unsafe fn construct_at_ZoneMap_i32_i32_ba0b(
    __location: *mut internal_ZoneMap_10317<i32, i32>,
    p1: *mut internal_ZoneMap_10317<i32, i32>,
) -> *mut internal_ZoneMap_10317<i32, i32> {
    internal_ZoneMap_10317::<i32, i32>::ctor_ZoneMap_i32_i32_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_ZoneMap_i32_i32_3743(
    __location: *mut internal_ZoneMap_10317<i32, i32>,
    zone: *mut Zone,
) -> *mut internal_ZoneMap_10317<i32, i32> {
    internal_ZoneMap_10317::<i32, i32>::ctor(__location, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_7eaa(
    __location: *mut ZoneVector_pair_Variable_OpIndex,
    other: *const ZoneVector_pair_Variable_OpIndex,
) -> *mut ZoneVector_pair_Variable_OpIndex {
    ZoneVector_pair_Variable_OpIndex::ctor_ZoneVector_pair_Variable_OpIndex_ref(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_b2fa(
    __location: *mut ZoneVector_pair_Variable_OpIndex,
    other: *mut ZoneVector_pair_Variable_OpIndex,
) -> *mut ZoneVector_pair_Variable_OpIndex {
    ZoneVector_pair_Variable_OpIndex::internal_ctor_T_526a1(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_a981(
    __location: *mut BytecodeOffsetIterator,
    mapping_table: Handle<TrustedByteArray>,
    bytecodes: Handle<BytecodeArray>,
) -> *mut BytecodeOffsetIterator {
    BytecodeOffsetIterator::ctor(__location, mapping_table, bytecodes);
    __location
}

#[inline]
pub unsafe fn construct_at_51b3(
    __location: *mut CodeAssemblerCompilationJob_TFDataAndPipeline,
    job: *mut CodeAssemblerCompilationJob,
) -> *mut CodeAssemblerCompilationJob_TFDataAndPipeline {
    CodeAssemblerCompilationJob_TFDataAndPipeline::ctor(__location, job);
    __location
}

#[inline]
pub unsafe fn construct_at_NodeOriginTable_722c(
    __location: *mut NodeOriginTable,
    graph: *mut TFGraph,
) -> *mut NodeOriginTable {
    NodeOriginTable::ctor_TFGraph_ptr(__location, graph);
    __location
}

#[inline]
pub unsafe fn construct_at_OsrHelper_OsrHelper_ptr(
    __location: *mut OsrHelper,
    info: *mut OptimizedCompilationInfo,
) -> *mut OsrHelper {
    OsrHelper::ctor(__location, info);
    __location
}

#[inline]
pub unsafe fn construct_at_dca6(
    __location: *mut FixedOpIndexSidetable<u8>,
    p1: *mut FixedOpIndexSidetable<u8>,
) -> *mut FixedOpIndexSidetable<u8> {
    FixedOpIndexSidetable::<u8>::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_MemoryAnalyzer_095c(
    __location: *mut MemoryAnalyzer,
    data: *mut PipelineData,
    phase_zone: *mut Zone,
    input_graph: *const Graph,
    allocation_folding: MemoryAnalyzer_AllocationFolding,
    is_wasm: bool,
) -> *mut MemoryAnalyzer {
    MemoryAnalyzer::ctor(__location, data, phase_zone, input_graph, allocation_folding, is_wasm);
    __location
}

#[inline]
pub unsafe fn construct_at_PipelineData_PipelineData_ptr(
    __location: *mut PipelineData,
    zone_stats: *mut ZoneStats,
    pipeline_kind: TurboshaftPipelineKind,
    isolate: *mut Isolate,
    info: *mut OptimizedCompilationInfo,
    assembler_options: *const AssemblerOptions,
    start_source_position: i32,
) -> *mut PipelineData {
    PipelineData::ctor(__location, zone_stats, pipeline_kind, isolate, info, assembler_options, start_source_position);
    __location
}

#[inline]
pub unsafe fn construct_at_UseMap_UseMap_ptr(
    __location: *mut UseMap,
    graph: *const Graph,
    zone: *mut Zone,
) -> *mut UseMap {
    UseMap::ctor(__location, graph, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_GraphComponent_7393(
    __location: *mut GraphComponent,
    __args: *mut ZoneWithName,
) -> *mut GraphComponent {
    rt::temp!(t_2, ZoneWithName);
    ZoneWithName::ctor(t_2.p(), __args);
    GraphComponent::ctor(__location, t_2.live());
    __location
}

#[inline]
pub unsafe fn construct_at_ContextScope_ContextScope_ptr(
    __location: *mut BytecodeGenerator_ContextScope,
    generator: *mut BytecodeGenerator,
    scope: *mut Scope,
    outer_context_reg: Register,
) -> *mut BytecodeGenerator_ContextScope {
    BytecodeGenerator_ContextScope::ctor(__location, generator, scope, outer_context_reg);
    __location
}

#[inline]
pub unsafe fn construct_at_LoopUsedNodes_LoopUsedNodes_ptr(
    __location: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    p1: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
    LiveRangeAndNextUseProcessor_LoopUsedNodes::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_c6fd(
    __location: *mut MaglevGraphLabellerScope,
    graph_labeller: *mut MaglevGraphLabeller,
) -> *mut MaglevGraphLabellerScope {
    MaglevGraphLabellerScope::ctor(__location, graph_labeller);
    __location
}

#[inline]
pub unsafe fn construct_at_PendingSplice_PendingSplice_ptr(
    __location: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    p1: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
) -> *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer> {
    MaglevReducer_PendingSplice::<MaglevGraphOptimizer>::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Recorder_Recorder_ptr(__location: *mut Recorder) -> *mut Recorder {
    *__location = rt::zeroed!(Recorder);
    Recorder::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_460d(
    __location: *mut LiftoffCompiler_TraceFunctionExit,
    compiler: *mut LiftoffCompiler,
    decoder: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler,
) -> *mut LiftoffCompiler_TraceFunctionExit {
    LiftoffCompiler_TraceFunctionExit::ctor(__location, compiler, decoder);
    __location
}

#[inline]
pub unsafe fn construct_at_c85e(
    __location: *mut NativeModuleWireBytesStorage,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> *mut NativeModuleWireBytesStorage {
    rt::new_at(__location, NativeModuleWireBytesStorage::new(shared_ptr_UniqueArray_const_u8::__Cr_new_T_8c1f9(__args)))
}

#[inline]
pub unsafe fn construct_at_WeakScriptHandle_ee2a(
    __location: *mut WeakScriptHandle,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
) -> *mut WeakScriptHandle {
    WeakScriptHandle::ctor(__location, script, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_NameMap_NameMap_ptr(
    __location: *mut AdaptiveMap<WireBytesRef>,
    other: *mut AdaptiveMap<WireBytesRef>,
) -> *mut AdaptiveMap<WireBytesRef> {
    AdaptiveMap::<WireBytesRef>::ctor(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_5f12(
    __location: *mut DebugInfoImpl_CachedDebuggingCode,
    p1: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    DebugInfoImpl_CachedDebuggingCode::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_50be(
    __location: *mut UnpublishedWasmCode,
    __args: *mut unique_ptr_WasmCode,
    __args_3: *mut unique_ptr_AssumptionsJournal,
) -> *mut UnpublishedWasmCode {
    rt::new_at(__location, {
        let mut v_2 = rt::room!(UnpublishedWasmCode);
        v_2.code = unique_ptr_WasmCode::new(__args);
        v_2.assumptions = unique_ptr_AssumptionsJournal::new(__args_3);
        v_2.for_deopt = false;
        v_2
    })
}

#[inline]
pub unsafe fn construct_at_fc6e(
    __location: *mut WasmCompilationResult,
    p1: *mut WasmCompilationResult,
) -> *mut WasmCompilationResult {
    WasmCompilationResult::ctor_WasmCompilationResult_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_WasmModule_WasmModule_ptr(__location: *mut WasmModule) -> *mut WasmModule {
    WasmModule::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_135e(
    __location: *mut WasmModuleCoverageData,
    declared_function_count: u32,
) -> *mut WasmModuleCoverageData {
    WasmModuleCoverageData::ctor(__location, declared_function_count);
    __location
}

#[inline]
pub unsafe fn construct_at_972b(
    __location: *mut WasmWrapperHandle,
    addr: usize,
    signature_hash: usize,
) -> *mut WasmWrapperHandle {
    WasmWrapperHandle::ctor(__location, addr, signature_hash);
    __location
}

#[inline]
pub unsafe fn construct_at_ExportData_ExportData_ptr(
    __location: *mut ExportData,
    p1: *mut ExportData,
) -> *mut ExportData {
    ExportData::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_06ba(
    __location: *mut DefaultForegroundTaskRunner,
    idle_task_support: IdleTaskSupport,
    time_function: Option<unsafe fn() -> f64>,
) -> *mut DefaultForegroundTaskRunner {
    DefaultForegroundTaskRunner::ctor(__location, idle_task_support, time_function);
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_68fe(
    __location: *mut DefaultJobState,
    __args: *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(__location, __args, __Cr_unique_ptr_JobTask_1a2db::new(__args_3), *__args_4, *__args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_122e(
    __location: *mut DefaultWorkerThreadsTaskRunner,
    thread_pool_size: u32,
    time_function: Option<unsafe fn() -> f64>,
    priority: Thread_Priority,
) -> *mut DefaultWorkerThreadsTaskRunner {
    DefaultWorkerThreadsTaskRunner::ctor(__location, thread_pool_size, time_function, priority);
    __location
}

#[inline]
pub unsafe fn construct_at_InjectedScript_7561(
    __location: *mut InjectedScript,
    p1: *mut InspectedContext,
    sessionId: i32,
) -> *mut InjectedScript {
    InjectedScript::ctor(__location, p1, sessionId);
    __location
}

#[inline]
pub unsafe fn construct_at_6a19(
    __location: *mut InternalPropertyMirror,
    p1: *mut InternalPropertyMirror,
) -> *mut InternalPropertyMirror {
    InternalPropertyMirror::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_e645(
    __location: *mut PrivatePropertyMirror,
    p1: *mut PrivatePropertyMirror,
) -> *mut PrivatePropertyMirror {
    PrivatePropertyMirror::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_PropertyMirror_9165(
    __location: *mut PropertyMirror,
    p1: *mut PropertyMirror,
) -> *mut PropertyMirror {
    PropertyMirror::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_StackFrame_StackFrame_ptr(
    __location: *mut StackFrame,
    functionName: *mut String16,
    scriptId: i32,
    sourceURL: *mut String16,
    lineNumber: i32,
    columnNumber: i32,
    hasSourceURLComment: bool,
    isScriptOpaque: bool,
) -> *mut StackFrame {
    StackFrame::ctor(
        __location,
        functionName,
        scriptId,
        sourceURL,
        lineNumber,
        columnNumber,
        hasSourceURLComment,
        isScriptOpaque,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_String16_String16_ptr(__location: *mut String16) -> *mut String16 {
    String16::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_String16_String16_ptr_String16_ptr_i8_ptr_35(
    __location: *mut String16,
    characters: *const i8,
) -> *mut String16 {
    String16::ctor_i8_ptr(__location, characters);
    __location
}

#[inline]
pub unsafe fn construct_at_String16_String16_ptr_String16_ptr_i8_ptr_usize_35(
    __location: *mut String16,
    characters: *const i8,
    size: usize,
) -> *mut String16 {
    String16::ctor_i8_ptr_usize(__location, characters, size);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_String16_String16_ptr_String16_ptr_String16_ref_35_59d73(
    __location: *mut String16,
    p1: *const String16,
) -> *mut String16 {
    String16::v8_inspector_ctor_String16_ref_58ce5(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_String16_String16_ptr_String16_ptr_String16_ref_35_e330b(
    __location: *mut String16,
    p1: *mut String16,
) -> *mut String16 {
    String16::v8_inspector_ctor_String16_ref_63135(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_CachedScript_CachedScript_ptr(
    __location: *mut V8DebuggerAgentImpl_CachedScript,
    p1: *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut V8DebuggerAgentImpl_CachedScript {
    V8DebuggerAgentImpl_CachedScript::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5788(
    __location: *mut V8DebuggerBarrier,
    client: *mut V8InspectorClient,
    contextGroupId: i32,
) -> *mut V8DebuggerBarrier {
    V8DebuggerBarrier::ctor(__location, client, contextGroupId);
    __location
}

#[inline]
pub unsafe fn construct_at_AsyncCallbacks_1a59(
    __location: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
) -> *mut V8HeapProfilerAgentImpl_AsyncCallbacks {
    *__location = rt::zeroed!(V8HeapProfilerAgentImpl_AsyncCallbacks);
    V8HeapProfilerAgentImpl_AsyncCallbacks::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_a5d9(
    __location: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    p1: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    V8ProfilerAgentImpl_ProfileDescriptor::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_V8StackTraceId_9c04(__location: *mut V8StackTraceId) -> *mut V8StackTraceId {
    V8StackTraceId::ctor(__location);
    __location
}

#[inline]
pub unsafe fn __construct_at_33bd(
    __location: *mut StackTraceDebugDetails,
    __args: *mut StackTraceDebugDetails,
) -> *mut StackTraceDebugDetails {
    construct_at_d929(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bool_bool_ptr(__location: *mut bool) -> *mut bool {
    __Cr_construct_at_T_T_35_d9053::<bool>(__location, false)
}

#[inline]
pub unsafe fn __construct_at_bool_FlagValue_bool_ref_bool_ptr(
    __location: *mut bool,
    __args: FlagValue<bool>,
) -> *mut bool {
    __Cr_construct_at_T_T_35_d9053::<bool>(__location, __args.to_bool())
}

#[inline]
pub unsafe fn __construct_at_i8_i8_ptr(__location: *mut i8) -> *mut i8 {
    __Cr_construct_at_T_T_35_d9053::<i8>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_PageStatistics_ac65(
    __location: *mut HeapStatistics_PageStatistics,
) -> *mut HeapStatistics_PageStatistics {
    __Cr_construct_at_T_T_35_d9053::<HeapStatistics_PageStatistics>(__location, HeapStatistics_PageStatistics::new())
}

#[inline]
pub unsafe fn __construct_at_PageStatistics_2bc1(
    __location: *mut HeapStatistics_PageStatistics,
    __args: *mut HeapStatistics_PageStatistics,
) -> *mut HeapStatistics_PageStatistics {
    __Cr_construct_at_T_T_35_d9053::<HeapStatistics_PageStatistics>(
        __location,
        HeapStatistics_PageStatistics::new_PageStatistics_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_SpaceStatistics_90d7(
    __location: *mut HeapStatistics_SpaceStatistics,
) -> *mut HeapStatistics_SpaceStatistics {
    construct_at_SpaceStatistics_7226(__location)
}

#[inline]
pub unsafe fn __construct_at_SpaceStatistics_86ee(
    __location: *mut HeapStatistics_SpaceStatistics,
    __args: *mut HeapStatistics_SpaceStatistics,
) -> *mut HeapStatistics_SpaceStatistics {
    construct_at_SpaceStatistics_191d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StackStartScope_dbcc(
    __location: *mut StackStartScope,
    __args: Stack_StackSlot,
) -> *mut StackStartScope {
    construct_at_StackStartScope_24ec(__location, __args.to_void_ptr())
}

#[inline]
pub unsafe fn __construct_at_SweepingState_SweepingState_ptr(__location: *mut SweepingState) -> *mut SweepingState {
    construct_at_SweepingState_SweepingState_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_SweptPageState_6dbb(
    __location: *mut SweepingState_SweptPageState,
    __args: *mut SweepingState_SweptPageState,
) -> *mut SweepingState_SweptPageState {
    construct_at_SweptPageState_b0ec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6895(
    __location: *mut BasicPersistent<crate::src::execution::microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
    __args: *mut BasicPersistent<crate::src::execution::microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
) -> *mut BasicPersistent<crate::src::execution::microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    construct_at_SourceLocation::<crate::src::execution::microtask_queue::MicrotaskQueue, WeakPersistentPolicy>(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48dbe.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_4f43(
    __location: *mut StatsCollector_InternalScope<0, 0>,
    __args: *mut StatsCollector,
    __args_3: StatsCollector_ScopeId,
) -> *mut StatsCollector_InternalScope<0, 0> {
    __Cr_construct_at_T_T_35_d9053::<StatsCollector_InternalScope<0, 0>>(
        __location,
        StatsCollector_InternalScope::<0, 0>::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_f64_i32_f64_ptr(__location: *mut f64, __args: i32) -> *mut f64 {
    __Cr_construct_at_T_T_35_d9053::<f64>(__location, __args as f64)
}

#[inline]
pub unsafe fn __construct_at_Local_7379(
    __location: *mut Worklist_Local<Tagged_HeapObject, 64>,
    __args: *mut Worklist<Tagged_HeapObject, 64>,
) -> *mut Worklist_Local<Tagged_HeapObject, 64> {
    __Cr_construct_at_T_T_35_d9053::<Worklist_Local<Tagged_HeapObject, 64>>(
        __location,
        Worklist_Local::<Tagged_HeapObject, 64>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Local_Local_Local_ptr(
    __location: *mut Worklist_Local<Tagged_HeapObject, 64>,
    __args: *mut Worklist_Local<Tagged_HeapObject, 64>,
) -> *mut Worklist_Local<Tagged_HeapObject, 64> {
    construct_at_Local_Local_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Locale_Locale_ref_Locale_ptr(
    __location: *mut Locale,
    __args: *const Locale,
) -> *mut Locale {
    construct_at_Locale_Locale_ref_Locale_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Locale_Locale_Locale_ptr(__location: *mut Locale, __args: *mut Locale) -> *mut Locale {
    construct_at_Locale_Locale_Locale_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MeasureUnit_MeasureUnit_ptr(__location: *mut MeasureUnit) -> *mut MeasureUnit {
    construct_at_MeasureUnit_MeasureUnit_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_f53e(
    __location: *mut RelativeDateTimeFormatter,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> *mut RelativeDateTimeFormatter {
    construct_at_75c4(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_UnicodeString_8b46(
    __location: *mut UnicodeString,
    __args: *const UnicodeString,
) -> *mut UnicodeString {
    construct_at_UnicodeString_00e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_UnicodeString_cf14(
    __location: *mut UnicodeString,
    __args: *mut UnicodeString,
) -> *mut UnicodeString {
    construct_at_UnicodeString_46ab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ba5c(
    __location: *mut LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> *mut LocalizedNumberFormatter {
    construct_at_4a8b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_i32_ptr(__location: *mut i32) -> *mut i32 {
    __Cr_construct_at_T_T_35_d9053::<i32>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_isize_isize_ptr(__location: *mut isize) -> *mut isize {
    __Cr_construct_at_T_T_35_d9053::<isize>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_21b9(
    __location: *mut __forward_list_node<*const AstRawString>,
    __args: *mut __forward_list_node<*const AstRawString>,
) -> *mut __forward_list_node<*const AstRawString> {
    __Cr_construct_at_T_T_35_d9053::<__forward_list_node<*const AstRawString>>(
        __location,
        __forward_list_node::<*const AstRawString>::new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_b21b(
    __location: *mut __hash_node_b561,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_b561>,
    __args_4: *const NodeBase,
    __args_5: V<Any>,
) -> *mut __hash_node_b561 {
    construct_at_aa0c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ba31(
    __location: *mut __hash_node_a6ad,
    __args: i32,
    __args_3: allocator<__hash_node_a6ad>,
    __args_4: *mut WasmCode,
    __args_5: *mut unique_ptr_DebugSideTable,
) -> *mut __hash_node_a6ad {
    construct_at_2d8f(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b433(
    __location: *mut __hash_node<__hash_value_type_a458, pair_3afd>,
    __args: usize,
    __args_3: allocator_6b4e,
    __args_4: *const WasmCode,
    __args_5: *mut UniqueArray<u8>,
) -> *mut __hash_node<__hash_value_type_a458, pair_3afd> {
    construct_at_ff86(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5c8a(
    __location: *mut __hash_node_5227,
    __args: usize,
    __args_3: allocator<__hash_node_5227>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_5227 {
    construct_at_fa63(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_9707(
    __location: *mut __hash_node_5227,
    __args: usize,
    __args_3: allocator<__hash_node_5227>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_5227 {
    construct_at_38ff(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_8541(
    __location: *mut __hash_node_bd3b,
    __args: usize,
    __args_3: allocator<__hash_node_bd3b>,
    __args_4: i32,
    __args_5: *mut set_i32,
) -> *mut __hash_node_bd3b {
    construct_at_0ecf(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_4914(
    __location: *mut __hash_node<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e>,
    __args: usize,
    __args_3: allocator_3772,
    __args_4: i32,
    __args_5: *mut shared_ptr<WasmWrapperHandle>,
) -> *mut __hash_node<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e> {
    construct_at_2f37(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_bd5f(
    __location: *mut __hash_node<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value>,
    __args: usize,
    __args_3: allocator_fb1f,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value> {
    construct_at_0546(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_5035(
    __location: *mut __hash_node<__hash_value_type_i32_948b, pair_const_i32_71f1>,
    __args: usize,
    __args_3: *mut ZoneAllocator_f9a1,
    __args_4: *mut pair_const_i32_71f1,
) -> *mut __hash_node<__hash_value_type_i32_948b, pair_const_i32_71f1> {
    construct_at_24ea(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1cf9(
    __location: *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
    __args: usize,
    __args_3: allocator_85cf,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32> {
    construct_at_6bfe(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_f967(
    __location: *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32>,
    __args: usize,
    __args_3: allocator_85cf,
    __args_4: i32,
    __args_5: *mut base_SmallVector_fb147<i32, 32>,
) -> *mut __hash_node<__hash_value_type_i32_SmallVector_i32_32, pair_const_i32_SmallVector_i32_32> {
    construct_at_ef86(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_e841(
    __location: *mut __hash_node_0e35,
    __args: usize,
    __args_3: allocator<__hash_node_0e35>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: *mut tuple_8fad,
) -> *mut __hash_node_0e35 {
    construct_at_b354(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_508d(
    __location: *mut __hash_node<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo>,
    __args: usize,
    __args_3: allocator_8a49,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo> {
    construct_at_0fb7(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_cab3(
    __location: *mut __hash_node<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo>,
    __args: usize,
    __args_3: allocator_fe2d,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo> {
    construct_at_4a0c(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_58bc(
    __location: *mut __hash_node_d8d5,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_d8d5>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_d8d5 {
    construct_at_123f(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_292a(
    __location: *mut __hash_node_5591,
    __args: usize,
    __args_3: allocator<__hash_node_5591>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_5591 {
    construct_at_a140(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_de80(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __args: usize,
    __args_3: allocator_5c83,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    construct_at_616d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_a56b(
    __location: *mut __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr>,
    __args: usize,
    __args_3: allocator_e3d5,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_vector_Flag_ptr, pair_const_string_vector_Flag_ptr> {
    construct_at_327d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_b456(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __args: usize,
    __args_3: allocator_5c83,
    __args_4: *mut basic_string<i8>,
    __args_5: *mut Builtin,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    construct_at_b7d7(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6e70(
    __location: *mut __hash_node<__hash_value_type_string_InstanceType, pair_const_string_InstanceType>,
    __args: usize,
    __args_3: allocator_0066,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_InstanceType, pair_const_string_InstanceType> {
    construct_at_fd24(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1009(
    __location: *mut __hash_node_7615,
    __args: i32,
    __args_3: allocator<__hash_node_7615>,
    __args_4: i32,
    __args_5: *mut vector_BigO,
) -> *mut __hash_node_7615 {
    construct_at_2c3f(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7fad(
    __location: *mut __hash_node_4e92,
    __args: i32,
    __args_3: allocator<__hash_node_4e92>,
    __args_4: i32,
    __args_5: *mut usize,
) -> *mut __hash_node_4e92 {
    construct_at_b343(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ecf9(
    __location: *mut __hash_node_54bb,
    __args: usize,
    __args_3: allocator<__hash_node_54bb>,
    __args_4: u32,
    __args_5: *mut BranchHintMap,
) -> *mut __hash_node_54bb {
    construct_at_9aa9(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2344(
    __location: *mut __hash_node_d494,
    __args: usize,
    __args_3: allocator<__hash_node_d494>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const u32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_d494 {
    construct_at_8128(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_540f(
    __location: *mut __hash_node_d494,
    __args: usize,
    __args_3: allocator<__hash_node_d494>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut u32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_d494 {
    construct_at_0539(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_6fc5(
    __location: *mut __hash_node_d494,
    __args: usize,
    __args_3: allocator<__hash_node_d494>,
    __args_4: u32,
    __args_5: *mut FunctionTypeFeedback,
) -> *mut __hash_node_d494 {
    construct_at_9b08(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_bd66(
    __location: *mut __hash_node_08ec,
    __args: usize,
    __args_3: allocator<__hash_node_08ec>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const usize>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_08ec {
    construct_at_5af2(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4394(
    __location: *mut __hash_node_08ec,
    __args: usize,
    __args_3: allocator<__hash_node_08ec>,
    __args_4: *mut pair<usize, unique_ptr_i8_array>,
) -> *mut __hash_node_08ec {
    construct_at_e850(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b7c6(
    __location: *mut __hash_node<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context>,
    __args: usize,
    __args_3: allocator_2b16,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut usize>,
    __args_6: tuple_Isolate_ptr_ref_f986,
) -> *mut __hash_node<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context> {
    construct_at_f428(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4ed7(
    __location: *mut __hash_node_98e3,
    __args: usize,
    __args_3: allocator<__hash_node_98e3>,
    __args_4: usize,
    __args_5: *mut rt::c_void,
) -> *mut __hash_node_98e3 {
    construct_at_62a3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0bdd(
    __location: *mut __hash_node<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32>,
    __args: usize,
    __args_3: allocator_ce01,
    __args_4: piecewise_construct_t,
    __args_5: tuple_JSDispatchHandle_ref,
    __args_6: __Cr_tuple_39ed7<*mut u32>,
) -> *mut __hash_node<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32> {
    construct_at_518e(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_b203(
    __location: *mut __hash_node_301c,
    __args: usize,
    __args_3: allocator<__hash_node_301c>,
    __args_4: Builtin,
    __args_5: i32,
) -> *mut __hash_node_301c {
    construct_at_613c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_03df(
    __location: *mut __hash_node<__hash_value_type_Handle_String__Handle_Object, pair_1640>,
    __args: usize,
    __args_3: *mut ZoneAllocator_19d4,
    __args_4: pair_Handle_String__Handle_Cell,
) -> *mut __hash_node<__hash_value_type_Handle_String__Handle_Object, pair_1640> {
    construct_at_26a8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f3cc(
    __location: *mut __hash_node_55d5,
    __args: usize,
    __args_3: allocator<__hash_node_55d5>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const InstanceType>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_55d5 {
    construct_at_cbb0(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_32d7(
    __location: *mut __hash_node_55d5,
    __args: usize,
    __args_3: allocator<__hash_node_55d5>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut InstanceType>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_55d5 {
    construct_at_4ee5(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_6c49(
    __location: *mut __hash_node_ebb4,
    __args: usize,
    __args_3: allocator<__hash_node_ebb4>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *mut Isolate>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_ebb4 {
    construct_at_d17d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4464(
    __location: *mut __hash_node_ebb4,
    __args: usize,
    __args_3: allocator<__hash_node_ebb4>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_ebb4 {
    construct_at_c81b(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_554c(
    __location: *mut __hash_node_013d,
    __args: usize,
    __args_3: allocator<__hash_node_013d>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *mut MutablePage>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_013d {
    construct_at_b5fa(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_5cc4(
    __location: *mut __hash_node<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de>,
    __args: usize,
    __args_3: *mut ZoneAllocator_3017,
    __args_4: *const Signature<ValueType>,
    __args_5: ModuleTypeIndex,
) -> *mut __hash_node<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de> {
    construct_at_e742(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_1446(
    __location: *mut __hash_node<__hash_value_type_c768, pair_0cf4>,
    __args: usize,
    __args_3: allocator_fc35,
    __args_4: *mut pair_0cf4,
) -> *mut __hash_node<__hash_value_type_c768, pair_0cf4> {
    construct_at_7ef4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c701(
    __location: *mut __hash_node<__hash_value_type_c768, pair_0cf4>,
    __args: usize,
    __args_3: allocator_fc35,
    __args_4: internal_Tagged_c3d49<EphemeronHashTable>,
    __args_5: *mut flat_hash_set_i32_Hash_i32_e113,
) -> *mut __hash_node<__hash_value_type_c768, pair_0cf4> {
    construct_at_1b79(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_249d(
    __location: *mut __hash_node_be0e,
    __args: i32,
    __args_3: allocator<__hash_node_be0e>,
    __args_4: Tagged_JSPrototype,
    __args_5: V8HeapExplorer_NativeContextTagInfo,
) -> *mut __hash_node_be0e {
    construct_at_9e0b(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_27b6(
    __location: *mut __hash_node_e151,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_e151>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *mut Node>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_e151 {
    construct_at_059c(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_945f(
    __location: *mut __hash_node_f869,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_f869>,
    __args_4: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> *mut __hash_node_f869 {
    construct_at_3342(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_268d(
    __location: *mut __hash_node<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4>,
    __args: usize,
    __args_3: *mut ZoneAllocator_0bbb,
    __args_4: *mut pair_const_RpoNumber_2ac4,
) -> *mut __hash_node<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4> {
    construct_at_d998(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2ef0(
    __location: *mut __hash_node_63f1,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_63f1>,
    __args_4: *mut pair<OpIndex, BaseData>,
) -> *mut __hash_node_63f1 {
    construct_at_da78(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9187(
    __location: *mut __hash_node_4776,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node_4776>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut OpIndex>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_4776 {
    construct_at_d25d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_02c8(
    __location: *mut __hash_node_911d,
    __args: usize,
    __args_3: allocator<__hash_node_911d>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *mut NativeModule>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_911d {
    construct_at_1181(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_cd09(
    __location: *mut __hash_node_911d,
    __args: usize,
    __args_3: allocator<__hash_node_911d>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *mut NativeModule>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_911d {
    construct_at_1389(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7217(
    __location: *mut __hash_node<__hash_value_type_String16_716b, pair_const_String16_041c>,
    __args: usize,
    __args_3: allocator_6c1c,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_String16_716b, pair_const_String16_041c> {
    construct_at_0a24(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3231(
    __location: *mut __hash_node_67c9,
    __args: usize,
    __args_3: allocator<__hash_node_67c9>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_67c9 {
    construct_at_150b(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7930(
    __location: *mut __hash_node_4a94,
    __args: usize,
    __args_3: allocator<__hash_node_4a94>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_4a94 {
    construct_at_0a5e(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ef43(
    __location: *mut __hash_node_4a94,
    __args: usize,
    __args_3: allocator<__hash_node_4a94>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_4a94 {
    construct_at_3c7b(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1188(
    __location: *mut __hash_node_29fa,
    __args: usize,
    __args_3: allocator<__hash_node_29fa>,
    __args_4: *mut shared_ptr<WasmWrapperHandle>,
) -> *mut __hash_node_29fa {
    construct_at_af0a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_bc4f(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator<__hash_node_string_void_ptr>,
    __args_4: *const basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    construct_at_fb77(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2d62(
    __location: *mut __hash_node<u32, u32>,
    __args: i32,
    __args_3: allocator___hash_node_u32_void_ptr,
    __args_4: i32,
) -> *mut __hash_node<u32, u32> {
    construct_at_bbaf(__location, __args as usize, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d9f6(
    __location: *mut __hash_node<String16, String16>,
    __args: usize,
    __args_3: allocator___hash_node_String16_void_ptr,
    __args_4: *const String16,
) -> *mut __hash_node<String16, String16> {
    construct_at_bc04(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6790(
    __location: *mut __list_node<u32>,
    __args: *mut __list_node_base<u32>,
    __args_3: *mut __list_node_base<u32>,
) -> *mut __list_node<u32> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<u32>>(
        __location,
        __list_node::<u32>::new___list_node_base_u32_void_ptr_ptr(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_998e(
    __location: *mut __list_node<*mut Lookaround>,
    __args: *mut __list_node_base<*mut Lookaround>,
    __args_3: *mut __list_node_base<*mut Lookaround>,
) -> *mut __list_node<*mut Lookaround> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<*mut Lookaround>>(
        __location,
        __list_node::<*mut Lookaround>::new___list_node_base_Lookaround_ptr_void_ptr_ptr(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at___state_i8_9c14(__location: *mut __state_i8, __args: *mut __state_i8) -> *mut __state_i8 {
    __Cr_construct_at_T_T_35_d9053::<__state_i8>(__location, __state_i8::new___state_i8_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_df40(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut pair<*const i8, *const i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_5134(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4b19(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    __args: allocator_dbf3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit> {
    construct_at_e3cc(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_07ae(
    __location: *mut __tree_node_b1f7,
    __args: allocator<__tree_node_b1f7>,
    __args_3: *mut u8,
    __args_4: *mut PageMemoryRegion,
) -> *mut __tree_node_b1f7 {
    construct_at_c5c5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3263(
    __location: *mut __tree_node_a66a,
    __args: allocator<__tree_node_a66a>,
    __args_3: *mut *const rt::c_void,
    __args_4: *mut *mut rt::c_void,
) -> *mut __tree_node_a66a {
    construct_at_3df1(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4b92(
    __location: *mut __tree_node_53ab,
    __args: *mut ZoneAllocator<__tree_node_53ab>,
    __args_3: i32,
    __args_4: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
) -> *mut __tree_node_53ab {
    construct_at_b326(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_cd8c(
    __location: *mut __tree_node_cc8f,
    __args: allocator<__tree_node_cc8f>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_cc8f {
    construct_at_bd70(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_aaf1(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_c820(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2886(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args_3: u32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_cda0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_44be(
    __location: *mut __tree_node_84b9,
    __args: allocator<__tree_node_84b9>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_84b9 {
    construct_at_0e6e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2915(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
    __args: allocator_e916,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script> {
    construct_at_80ba(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6783(
    __location: *mut __tree_node_f713,
    __args: allocator<__tree_node_f713>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_f713 {
    construct_at_fee1(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6040(
    __location: *mut __tree_node_1ad7,
    __args: allocator<__tree_node_1ad7>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_1ad7 {
    construct_at_3a4f(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5fda(
    __location: *mut __tree_node_05fb,
    __args: allocator<__tree_node_05fb>,
    __args_3: isize,
    __args_4: *mut InjectedScript_ProtocolPromiseHandler,
) -> *mut __tree_node_05fb {
    construct_at_95d3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_66f3(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
    __args: allocator_c2e5,
    __args_3: piecewise_construct_t,
    __args_4: tuple_pair_i32_String16_ref,
    __args_5: __Cr_tuple_39ed7<*mut f64>,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64> {
    construct_at_e2ed(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0a73(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
    __args: allocator_55cf,
    __args_3: piecewise_construct_t,
    __args_4: tuple_pair_i32_String16_ref,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32> {
    construct_at_1e8e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5980(
    __location: *mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
    __args: allocator_9b4d,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_pair_usize_usize_ref_de7e6,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32> {
    construct_at_7b15(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_4866(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>,
    __args: allocator_ce6d,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize> {
    construct_at_7873(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ff56(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_c967(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5518(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_3ac8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c69a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    __args: allocator_28b7,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    construct_at_b580(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_caeb(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    __args: allocator_c6d6,
    __args_3: *mut pair_const_string_OrderedStats,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats> {
    construct_at_8f8a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_315c(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    __args: allocator_f909,
    __args_3: *mut pair_const_string_PhaseStats,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats> {
    construct_at_feda(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c4eb(
    __location: *mut __tree_node_73e4,
    __args: *mut ZoneAllocator<__tree_node_73e4>,
    __args_3: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
) -> *mut __tree_node_73e4 {
    construct_at_9c41(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8ed2(
    __location: *mut __tree_node___value_type_u8_u8_void_ptr,
    __args: allocator<__tree_node___value_type_u8_u8_void_ptr>,
    __args_3: u8,
    __args_4: i32,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    construct_at_a59e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8f39(
    __location: *mut __tree_node___value_type_u32_bool_void_ptr,
    __args: *mut ZoneAllocator<__tree_node___value_type_u32_bool_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    construct_at_9188(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5809(
    __location: *mut __tree_node_0f1e,
    __args: allocator<__tree_node_0f1e>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const u32>,
    __args_5: __Cr_tuple_39ed7<*mut usize>,
) -> *mut __tree_node_0f1e {
    construct_at_8a40(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7343(
    __location: *mut __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
    __args: *mut ZoneAllocator_7cd5,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d> {
    construct_at_db32(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_d2cd(
    __location: *mut __tree_node_97ae,
    __args: *mut ZoneAllocator<__tree_node_97ae>,
    __args_3: u32,
    __args_4: *mut Zone,
) -> *mut __tree_node_97ae {
    construct_at_f50a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a08f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    __args: allocator_4deb,
    __args_3: *mut pair_const_u32_NameMap,
) -> *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap> {
    construct_at_1893(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b30d(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    __args: allocator_f4fb,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a> {
    construct_at_df4e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_286f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    __args: allocator_f4fb,
    __args_3: *mut pair_Isolate_ptr_3e0a,
) -> *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a> {
    construct_at_8766(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_de99(
    __location: *mut __tree_node_adf4,
    __args: allocator<__tree_node_adf4>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_adf4 {
    construct_at_4f2c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fb86(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut Block,
    __args_4: *mut BlockSourceRanges,
) -> *mut __tree_node_3bdf {
    construct_at_7d24(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a913(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut JumpStatement,
    __args_4: *mut JumpStatementSourceRanges,
) -> *mut __tree_node_3bdf {
    construct_at_2ab9(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6807(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut Suspend,
    __args_4: *mut SuspendSourceRanges,
) -> *mut __tree_node_3bdf {
    construct_at_39a3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6efc(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut SwitchStatement,
    __args_4: *mut SwitchStatementSourceRanges,
) -> *mut __tree_node_3bdf {
    construct_at_67c2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9257(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut Throw,
    __args_4: *mut ThrowSourceRanges,
) -> *mut __tree_node_3bdf {
    construct_at_7aa5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9085(
    __location: *mut __tree_node_5e68,
    __args: *mut ZoneAllocator<__tree_node_5e68>,
    __args_3: MoveKey,
    __args_4: i32,
) -> *mut __tree_node_5e68 {
    construct_at_056e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3de2(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_Node_ptr_ZoneCompactSet_MapRef,
        pair_Node_ptr_ZoneCompactSet_MapRef,
    >,
    __args: *mut ZoneAllocator_92ec,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut Node>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef> {
    construct_at_40aa(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_891a(
    __location: *mut __tree_node_f711,
    __args: *mut ZoneAllocator<__tree_node_f711>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut Node>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_f711 {
    construct_at_21e0(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_e647(
    __location: *mut __tree_node_b09d,
    __args: *mut ZoneAllocator<__tree_node_b09d>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
) -> *mut __tree_node_b09d {
    construct_at_52e9(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_1f46(
    __location: *mut __tree_node_b09d,
    __args: *mut ZoneAllocator<__tree_node_b09d>,
    __args_3: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
) -> *mut __tree_node_b09d {
    construct_at_7ba3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_fdf0(
    __location: *mut __tree_node_817c,
    __args: *mut ZoneAllocator<__tree_node_817c>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const OpIndex>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_817c {
    construct_at_27cd(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0762(
    __location: *mut __tree_node_97bc,
    __args: allocator<__tree_node_97bc>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const OpIndex>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_97bc {
    construct_at_0e4b(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_39c2(
    __location: *mut __tree_node_bc6c,
    __args: allocator<__tree_node_bc6c>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const OpIndex>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_bc6c {
    construct_at_ac62(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0089(
    __location: *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf>,
    __args: *mut ZoneAllocator_0b7b,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
    __args_5: __Cr_tuple_39ed7<*mut *mut Zone>,
) -> *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf> {
    construct_at_3d8e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b853(
    __location: *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf>,
    __args: *mut ZoneAllocator_0b7b,
    __args_3: *mut InlinedAllocation,
    __args_4: *mut Zone,
) -> *mut __Cr___tree_node_c55ed<__value_type_bf72, pair_71cf> {
    construct_at_8a3d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_808f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
    __args: *mut ZoneAllocator_2b9a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut Capture>,
    __args_5: __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
) -> *mut __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94> {
    construct_at_ff5a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8bce(
    __location: *mut __tree_node_e851,
    __args: allocator<__tree_node_e851>,
    __args_3: *const NativeModuleCache_Key,
    __args_4: *mut optional_weak_ptr_NativeModule,
) -> *mut __tree_node_e851 {
    construct_at_76eb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d230(
    __location: *mut __tree_node_e851,
    __args: allocator<__tree_node_e851>,
    __args_3: *mut NativeModuleCache_Key,
    __args_4: *const nullopt_t,
) -> *mut __tree_node_e851 {
    construct_at_0023(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7f24(
    __location: *mut __tree_node_b6a4,
    __args: allocator<__tree_node_b6a4>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const String16>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_b6a4 {
    construct_at_96f2(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7a45(
    __location: *mut __tree_node_2b94,
    __args: allocator<__tree_node_2b94>,
    __args_3: *const String16,
    __args_4: *mut unique_ptr_Location,
) -> *mut __tree_node_2b94 {
    construct_at_48a9(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1665(
    __location: *mut __tree_node_3e1f,
    __args: allocator<__tree_node_3e1f>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const String16>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_3e1f {
    construct_at_6a41(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c7ec(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *const basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    construct_at_acb5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8fdd(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *mut basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    construct_at_7ef5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_65d8(
    __location: *mut __Cr___tree_node_c55ed<String16, String16>,
    __args: allocator___tree_node_String16_void_ptr,
    __args_3: *const String16,
) -> *mut __Cr___tree_node_c55ed<String16, String16> {
    construct_at_8550(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_function_fn_c299(
    __location: *mut __Cr_function_fn_667c0,
    __args: *const __Cr_function_fn_667c0,
) -> *mut __Cr_function_fn_667c0 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_fn_667c0>(
        __location,
        __Cr_function_fn_667c0::__Cr_new_function_fn_ref_493ef(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_eb23(
    __location: *mut __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __args: *const __Cr_function_703b7<*const __policy_storage, *mut Node>,
) -> *mut __Cr_function_703b7<*const __policy_storage, *mut Node> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*const __policy_storage, *mut Node>>(
        __location,
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_new_function_fn_ref_e7b62(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_optional_Value_6d31(
    __location: *mut __Cr_optional_15d95<u32>,
    __args: *const __Cr_optional_15d95<temporal_rs_Unit>,
) -> *mut __Cr_optional_15d95<u32> {
    construct_at_optional_Value_f29d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_740d(
    __location: *mut pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>,
    __args: i32,
    __args_3: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
) -> *mut pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>>(
        __location,
        pair::<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>::new_i32_ref_OsrScopeState_ref_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_13a8(
    __location: *mut pair<i32, Stack_Segment>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, Stack_Segment> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, Stack_Segment>>(
        __location,
        pair::<i32, Stack_Segment>::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_95a56(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_3172(__location: *mut pair<i32, i32>, __args: u32, __args_3: i32) -> *mut pair<i32, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, i32>>(__location, pair::<i32, i32>::new_u32_ref_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_a718(
    __location: *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr> {
    construct_at_0d6e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4daa(
    __location: *mut pair<i32, set_i32>,
    __args: i32,
    __args_3: *mut set_i32,
) -> *mut pair<i32, set_i32> {
    construct_at_10de(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a667(
    __location: *mut pair_const_i32_f71e,
    __args: i32,
    __args_3: *mut shared_ptr<WasmWrapperHandle>,
) -> *mut pair_const_i32_f71e {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_f71e>(
        __location,
        pair_const_i32_f71e::__Cr_new_T_T_155_6645f(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_ed84(
    __location: *mut pair<i32, unordered_set_i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, unordered_set_i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, unordered_set_i32>>(
        __location,
        pair::<i32, unordered_set_i32>::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_2eccd(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_91f5(
    __location: *mut pair_const_i32_Global_Value,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_Global_Value {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_Global_Value>(
        __location,
        pair_const_i32_Global_Value::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_96515(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_96ca(
    __location: *mut pair_const_i32_71f1,
    __args: *mut pair_const_i32_71f1,
) -> *mut pair_const_i32_71f1 {
    construct_at_6e91(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_583a(
    __location: *mut pair_const_i32_SmallVector_i32_32,
    __args: i32,
    __args_3: *mut base_SmallVector_fb147<i32, 32>,
) -> *mut pair_const_i32_SmallVector_i32_32 {
    construct_at_2a76(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ce54(
    __location: *mut pair<i32, AllocationTracker_ScriptData>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: *mut tuple_8fad,
) -> *mut pair<i32, AllocationTracker_ScriptData> {
    construct_at_263c(__location, __args, __args_3, *__args_4)
}

#[inline]
pub unsafe fn __construct_at_b4c6(
    __location: *mut pair_const_i32_Handle_ScopeInfo,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_Handle_ScopeInfo {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_Handle_ScopeInfo>(
        __location,
        pair_const_i32_Handle_ScopeInfo::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_7d910(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_bd91(
    __location: *mut pair<i32, JumpOptimizationInfo_JumpInfo>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, JumpOptimizationInfo_JumpInfo> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, JumpOptimizationInfo_JumpInfo>>(__location, pair::<i32, JumpOptimizationInfo_JumpInfo>::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_41284(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_fbba(
    __location: *mut pair_const_i32_Tagged_ScopeInfo,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_Tagged_ScopeInfo {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_Tagged_ScopeInfo>(
        __location,
        pair_const_i32_Tagged_ScopeInfo::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_65bfd(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_5071(
    __location: *mut pair<i32, String16>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, String16> {
    construct_at_fa4d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_af78(
    __location: *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, V8ConsoleMessageStorage_PerContextData> {
    construct_at_1e61(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c870(
    __location: *mut pair<isize, unique_ptr_ProtocolPromiseHandler>,
    __args: isize,
    __args_3: *mut InjectedScript_ProtocolPromiseHandler,
) -> *mut pair<isize, unique_ptr_ProtocolPromiseHandler> {
    __Cr_construct_at_T_T_35_d9053::<pair<isize, unique_ptr_ProtocolPromiseHandler>>(
        __location,
        pair::<isize, unique_ptr_ProtocolPromiseHandler>::new_isize_ref_6b23(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_2b84(
    __location: *mut pair_const_pair_i32_String16_f64,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_i32_String16_ref,
    __args_4: __Cr_tuple_39ed7<*mut f64>,
) -> *mut pair_const_pair_i32_String16_f64 {
    construct_at_b605(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6ed2(
    __location: *mut pair_const_pair_i32_String16_i32,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_i32_String16_ref,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_pair_i32_String16_i32 {
    construct_at_ea8e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_274a(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair<*const i8, *const i8>,
) -> *mut pair_const_string_const_string {
    construct_at_d0b9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9177(
    __location: *mut pair_const_string_MeasureUnit,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_MeasureUnit {
    construct_at_1c2a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1d6a(
    __location: *mut pair_const_string_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_i32 {
    construct_at_97da(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5ebb(
    __location: *mut pair_const_string_pair_usize_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_pair_usize_usize {
    construct_at_cfdc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_90f9(
    __location: *mut pair_const_string_const_string,
    __args: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_9dc1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f08f(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    construct_at_65ad(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6c56(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    construct_at_74a5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c99d(
    __location: *mut pair_const_string_vector_Flag_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_vector_Flag_ptr {
    construct_at_2df2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_78c1(
    __location: *mut pair_const_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_usize {
    construct_at_1718(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_78e4(
    __location: *mut pair_const_string_i32,
    __args: *mut basic_string<i8>,
    __args_3: *mut Builtin,
) -> *mut pair_const_string_i32 {
    construct_at_3929(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e308(
    __location: *mut pair_const_string_OrderedStats,
    __args: *mut pair_const_string_OrderedStats,
) -> *mut pair_const_string_OrderedStats {
    construct_at_4cff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_26a2(
    __location: *mut pair_const_string_PhaseStats,
    __args: *mut pair_const_string_PhaseStats,
) -> *mut pair_const_string_PhaseStats {
    construct_at_38d9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9e70(
    __location: *mut pair_const_string_InstanceType,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_InstanceType {
    construct_at_c6b0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0a67(
    __location: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
) -> *mut pair<tuple_SlotKind_i32_const_void_ptr, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<tuple_SlotKind_i32_const_void_ptr, i32>>(
        __location,
        pair::<tuple_SlotKind_i32_const_void_ptr, i32>::__Cr_new_T_177_2454b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_pair_const_u8_u8_8ca9(
    __location: *mut pair<u8, u8>,
    __args: u8,
    __args_3: i32,
) -> *mut pair<u8, u8> {
    __Cr_construct_at_T_T_35_d9053::<pair<u8, u8>>(__location, pair::<u8, u8>::new_u8_ref_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_192a(
    __location: *mut pair<u32, vector_BigO>,
    __args: i32,
    __args_3: *mut vector_BigO,
) -> *mut pair<u32, vector_BigO> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, vector_BigO>>(
        __location,
        pair::<u32, vector_BigO>::new_i32_ref_vector_u32_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_46cc(
    __location: *mut pair<u32, vector_UniqueArray_i8>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const u32>,
    __args_4: __Cr_tuple_39ed7<*mut usize>,
) -> *mut pair<u32, vector_UniqueArray_i8> {
    construct_at_cad0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_403f(
    __location: *mut pair<u32, *mut usize>,
    __args: i32,
    __args_3: *mut usize,
) -> *mut pair<u32, *mut usize> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, *mut usize>>(
        __location,
        pair::<u32, *mut usize>::__Cr_new_i32_ref_T_155_236b9(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_7aab(
    __location: *mut pair_const_u32_e47d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_u32_e47d {
    __Cr_construct_at_T_T_35_d9053::<pair_const_u32_e47d>(
        __location,
        pair_const_u32_e47d::__Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_528af(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_c2c0(
    __location: *mut pair<u32, MovableLabel>,
    __args: u32,
    __args_3: *mut Zone,
) -> *mut pair<u32, MovableLabel> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, MovableLabel>>(
        __location,
        pair::<u32, MovableLabel>::new_u32_ref_Zone_ptr_ref_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_ee69(
    __location: *mut pair_const_u32_NameMap,
    __args: *mut pair_const_u32_NameMap,
) -> *mut pair_const_u32_NameMap {
    construct_at_af74(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ff08(
    __location: *mut pair<u32, BranchHintMap>,
    __args: u32,
    __args_3: *mut BranchHintMap,
) -> *mut pair<u32, BranchHintMap> {
    construct_at_2722(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8773(
    __location: *mut pair<u32, FunctionTypeFeedback>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<u32, FunctionTypeFeedback> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, FunctionTypeFeedback>>(
        __location,
        pair::<u32, FunctionTypeFeedback>::__Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_0beea(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_2f61(
    __location: *mut pair<u32, FunctionTypeFeedback>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<u32, FunctionTypeFeedback> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, FunctionTypeFeedback>>(
        __location,
        pair::<u32, FunctionTypeFeedback>::__Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_4df75(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_a29b(
    __location: *mut pair<u32, FunctionTypeFeedback>,
    __args: u32,
    __args_3: *mut FunctionTypeFeedback,
) -> *mut pair<u32, FunctionTypeFeedback> {
    construct_at_9261(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f322(
    __location: *mut pair<usize, unique_ptr_i8_array>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const usize>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<usize, unique_ptr_i8_array> {
    __Cr_construct_at_T_T_35_d9053::<pair<usize, unique_ptr_i8_array>>(
        __location,
        pair::<usize, unique_ptr_i8_array>::new_usize_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_aa48(
    __location: *mut pair<usize, unique_ptr_i8_array>,
    __args: *mut pair<usize, unique_ptr_i8_array>,
) -> *mut pair<usize, unique_ptr_i8_array> {
    __Cr_construct_at_T_T_35_d9053::<pair<usize, unique_ptr_i8_array>>(
        __location,
        pair::<usize, unique_ptr_i8_array>::new_usize_unique_ptr_i8_array_0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_a8f0(
    __location: *mut pair_const_usize_Global_Context,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut usize>,
    __args_4: tuple_Isolate_ptr_ref_f986,
) -> *mut pair_const_usize_Global_Context {
    __Cr_construct_at_T_T_35_d9053::<pair_const_usize_Global_Context>(
        __location,
        pair_const_usize_Global_Context::new_usize_ref_0f09(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_b2a3(
    __location: *mut pair<i32, u32>,
    __args: Builtin,
    __args_3: i32,
) -> *mut pair<i32, u32> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, u32>>(
        __location,
        pair::<i32, u32>::__Cr_new_T_i32_ref_155_6ed85(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_fb90(
    __location: *mut pair_1640,
    __args: pair_Handle_String__Handle_Cell,
) -> *mut pair_1640 {
    __Cr_construct_at_T_T_35_d9053::<pair_1640>(__location, pair_1640::__Cr_new_T_185_8bf81::<Cell>(__args))
}

#[inline]
pub unsafe fn __construct_at_4d35(
    __location: *mut pair<InstanceType, unordered_map_string_i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const InstanceType>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<InstanceType, unordered_map_string_i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<InstanceType, unordered_map_string_i32>>(__location, pair::<InstanceType, unordered_map_string_i32>::__Cr_new_InstanceType_ref_piecewise_construct_t_tuple_InstanceType_ref_tu_0c375(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_9fa6(
    __location: *mut pair<InstanceType, unordered_map_string_i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut InstanceType>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<InstanceType, unordered_map_string_i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<InstanceType, unordered_map_string_i32>>(__location, pair::<InstanceType, unordered_map_string_i32>::__Cr_new_InstanceType_ref_piecewise_construct_t_tuple_InstanceType_ref_tu_9341e(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_94bd(__location: *mut pair_0cf4, __args: *mut pair_0cf4) -> *mut pair_0cf4 {
    __Cr_construct_at_T_T_35_d9053::<pair_0cf4>(__location, pair_0cf4::new_pair_0cf4_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_6cb5(
    __location: *mut pair_0cf4,
    __args: internal_Tagged_c3d49<EphemeronHashTable>,
    __args_3: *mut flat_hash_set_i32_Hash_i32_e113,
) -> *mut pair_0cf4 {
    __Cr_construct_at_T_T_35_d9053::<pair_0cf4>(__location, pair_0cf4::new_034b(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_d5fc(
    __location: *mut pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
    __args: Tagged_JSPrototype,
    __args_3: V8HeapExplorer_NativeContextTagInfo,
) -> *mut pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo> {
    __Cr_construct_at_T_T_35_d9053::<pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>>(
        __location,
        pair::<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>::new_0644(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_ee67(
    __location: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> *mut pair<PropertyAccessTarget, PropertyAccessInfo> {
    construct_at_8474(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6b79(
    __location: *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const OpIndex>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key> {
    __Cr_construct_at_T_T_35_d9053::<pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>>(__location, pair::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>::__Cr_new_OpIndex_ref_piecewise_construct_t_tuple_OpIndex_ref_tuple_2_0e0ff(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_76fb(
    __location: *mut pair<OpIndex, BaseData>,
    __args: *mut pair<OpIndex, BaseData>,
) -> *mut pair<OpIndex, BaseData> {
    construct_at_42f9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e9cb(
    __location: *mut pair<OpIndex, ValueType>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut OpIndex>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<OpIndex, ValueType> {
    __Cr_construct_at_T_T_35_d9053::<pair<OpIndex, ValueType>>(
        __location,
        pair::<OpIndex, ValueType>::__Cr_new_OpIndex_ref_piecewise_construct_t_tuple_OpIndex_ref_tuple_2_00ead(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_0d78(
    __location: *mut pair<*const NodeBase, OpIndex>,
    __args: *const NodeBase,
    __args_3: V<Any>,
) -> *mut pair<*const NodeBase, OpIndex> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const NodeBase, OpIndex>>(
        __location,
        pair::<*const NodeBase, OpIndex>::new_V_Any_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_4d33(
    __location: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __args: *const NativeModuleCache_Key,
    __args_3: *mut optional_weak_ptr_NativeModule,
) -> *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule> {
    construct_at_26e5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cda5(
    __location: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __args: *mut NativeModuleCache_Key,
    __args_3: *const nullopt_t,
) -> *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule> {
    construct_at_8ed4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_396e(
    __location: *mut pair<*const WasmCode, unique_ptr_DebugSideTable>,
    __args: *mut WasmCode,
    __args_3: *mut unique_ptr_DebugSideTable,
) -> *mut pair<*const WasmCode, unique_ptr_DebugSideTable> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const WasmCode, unique_ptr_DebugSideTable>>(
        __location,
        pair::<*const WasmCode, unique_ptr_DebugSideTable>::new_WasmCode_ptr_ref_9cba(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_12ce(
    __location: *mut pair_3afd,
    __args: *const WasmCode,
    __args_3: *mut UniqueArray<u8>,
) -> *mut pair_3afd {
    construct_at_7c4e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_62a5(
    __location: *mut pair_const_String16_041c,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_String16_041c {
    construct_at_0881(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7142(
    __location: *mut pair<String16, unique_ptr_Location>,
    __args: *const String16,
    __args_3: *mut unique_ptr_Location,
) -> *mut pair<String16, unique_ptr_Location> {
    construct_at_f0c6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3a5e(
    __location: *mut pair<String16, unordered_set_i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, unordered_set_i32> {
    construct_at_eae7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_89b2(
    __location: *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo> {
    construct_at_de40(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_27e4(
    __location: *mut pair<String16, *mut PropertyPreview>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, *mut PropertyPreview> {
    construct_at_05f5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_39cc(
    __location: *mut pair<String16, *mut PropertyPreview>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, *mut PropertyPreview> {
    construct_at_06d2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_848d(
    __location: *mut pair<i32, String16>,
    __args: *mut pair<i32, String16>,
) -> *mut pair<i32, String16> {
    construct_at_079a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2bc3(
    __location: *mut pair_9527,
    __args: shared_ptr<TaskRunner>,
    __args_3: *mut unique_ptr_LogCodesTask,
) -> *mut pair_9527 {
    __Cr_construct_at_T_T_35_d9053::<pair_9527>(__location, pair_9527::new_53f5(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_dcba(
    __location: *mut pair_shared_ptr_NativeModule_bool,
    __args: *mut shared_ptr<NativeModule>,
    __args_3: *mut bool,
) -> *mut pair_shared_ptr_NativeModule_bool {
    __Cr_construct_at_T_T_35_d9053::<pair_shared_ptr_NativeModule_bool>(
        __location,
        pair_shared_ptr_NativeModule_bool::new_b71e(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_40e8(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    construct_at_2315(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a735(
    __location: *mut pair_u32_CallTargetVector,
    __args: u32,
    __args_3: *mut base_SmallVector_fb147<CallTarget, 4>,
) -> *mut pair_u32_CallTargetVector {
    construct_at_ac5f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f7f1(__location: *mut pair<usize, *const i8>) -> *mut pair<usize, *const i8> {
    __Cr_construct_at_T_T_35_d9053::<pair<usize, *const i8>>(__location, pair::<usize, *const i8>::new_a8d1())
}

#[inline]
pub unsafe fn __construct_at_pair_usize_usize_75cd(
    __location: *mut pair<usize, usize>,
    __args: usize,
    __args_3: u32,
) -> *mut pair<usize, usize> {
    __Cr_construct_at_T_T_35_d9053::<pair<usize, usize>>(
        __location,
        pair::<usize, usize>::new_usize_ref_u32_ref_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_pair_usize_usize_aa1c(
    __location: *mut pair<usize, usize>,
    __args: i32,
    __args_3: usize,
) -> *mut pair<usize, usize> {
    __Cr_construct_at_T_T_35_d9053::<pair<usize, usize>>(
        __location,
        pair::<usize, usize>::__Cr_new_i32_ref_T_155_16bd7(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_f88e(
    __location: *mut pair_Global_Context_const_i8_ptr,
    __args: *mut pair_Global_Context_const_i8_ptr,
) -> *mut pair_Global_Context_const_i8_ptr {
    construct_at_a265(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2e78(
    __location: *mut pair_Global_Context_const_i8_ptr,
    __args: *mut Global<Context>,
    __args_3: *mut *const i8,
) -> *mut pair_Global_Context_const_i8_ptr {
    construct_at_68d2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a8e0(
    __location: *mut pair_Isolate_ptr_3e0a,
    __args: *mut pair_Isolate_ptr_3e0a,
) -> *mut pair_Isolate_ptr_3e0a {
    __Cr_construct_at_T_T_35_d9053::<pair_Isolate_ptr_3e0a>(
        __location,
        pair_Isolate_ptr_3e0a::new_Isolate_ptr_b9e2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_55be(
    __location: *mut pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls>>(__location, pair::<*mut crate::include::v8_isolate::Isolate, WasmCompileControls>::__Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_aa196(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_c0b9(
    __location: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut Isolate>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>>(__location, pair::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>::__Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_f65bb(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_27a3(
    __location: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>>(__location, pair::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>::__Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_7f2f2(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_9dfd(
    __location: *mut pair<*mut MutablePage, isize>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut MutablePage>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut MutablePage, isize> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut MutablePage, isize>>(
        __location,
        pair::<*mut MutablePage, isize>::new_MutablePage_ptr_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_3e6d(
    __location: *mut pair<*mut VariableProxy, i32>,
) -> *mut pair<*mut VariableProxy, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut VariableProxy, i32>>(
        __location,
        pair::<*mut VariableProxy, i32>::new_2a54(),
    )
}

#[inline]
pub unsafe fn __construct_at_6506(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Block,
    __args_3: *mut BlockSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::new_Block_ptr_ref_43a0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0251(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut JumpStatement,
    __args_3: *mut JumpStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::new_07b9(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_2027(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Suspend,
    __args_3: *mut SuspendSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::new_Suspend_ptr_ref_464c(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5378(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut SwitchStatement,
    __args_3: *mut SwitchStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::new_b9f6(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0808(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Throw,
    __args_3: *mut ThrowSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::new_Throw_ptr_ref_8517(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_8c0d(
    __location: *mut pair_Node_ptr_ZoneCompactSet_MapRef,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut Node>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_Node_ptr_ZoneCompactSet_MapRef {
    __Cr_construct_at_T_T_35_d9053::<pair_Node_ptr_ZoneCompactSet_MapRef>(__location, pair_Node_ptr_ZoneCompactSet_MapRef::__Cr_new_Node_ptr_ref_piecewise_construct_t_tuple_Node_ptr_ref_tuple__2d467(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_63c5(
    __location: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut Node>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut Node, LoadElimination_FieldInfo> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Node, LoadElimination_FieldInfo>>(__location, pair::<*mut Node, LoadElimination_FieldInfo>::__Cr_new_Node_ptr_ref_piecewise_construct_t_tuple_Node_ptr_ref_tuple__25c23(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_4937(
    __location: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
) -> *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote> {
    construct_at_55c7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_56f0(
    __location: *mut pair_71cf,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
    __args_4: __Cr_tuple_39ed7<*mut *mut Zone>,
) -> *mut pair_71cf {
    construct_at_6e05(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_91e0(
    __location: *mut pair_71cf,
    __args: *mut InlinedAllocation,
    __args_3: *mut Zone,
) -> *mut pair_71cf {
    construct_at_2bb8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_efe9(
    __location: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut NativeModule>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>>(__location, pair::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>::__Cr_new_NativeModule_ptr_ref_piecewise_construct_t_tuple_NativeModule_ptr_re_383dc(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_46db(
    __location: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut NativeModule>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>>(__location, pair::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>::__Cr_new_NativeModule_ptr_ref_piecewise_construct_t_tuple_NativeModule_ptr_re_efde5(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_e5d3(
    __location: *mut pair<String16, unique_ptr_DictionaryValue>,
    __args: *mut pair<String16, unique_ptr_DictionaryValue>,
) -> *mut pair<String16, unique_ptr_DictionaryValue> {
    construct_at_01ae(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ssub_match_ssub_match_ptr(
    __location: *mut sub_match<__wrap_iter<*const i8>>,
) -> *mut sub_match<__wrap_iter<*const i8>> {
    __Cr_construct_at_T_T_35_d9053::<sub_match<__wrap_iter<*const i8>>>(
        __location,
        sub_match::<__wrap_iter<*const i8>>::__Cr_new_b35bb(),
    )
}

#[inline]
pub unsafe fn __construct_at_string_i8_ptr_0ada(
    __location: *mut basic_string<i8>,
    __args: *mut i8,
    __args_3: usize,
) -> *mut basic_string<i8> {
    construct_at_string_string_ptr_string_ptr_i8_ptr_usize_allocator_i8_ref_35(
        __location,
        __args,
        __args_3,
        rt::zeroed!(allocator<i8>),
    )
}

#[inline]
pub unsafe fn __construct_at_string_7dd7(
    __location: *mut basic_string<i8>,
    __args: *const i8,
    __args_3: usize,
) -> *mut basic_string<i8> {
    construct_at_string_string_ptr_string_ptr_i8_ptr_usize_allocator_i8_ref_35(
        __location,
        __args,
        __args_3,
        rt::zeroed!(allocator<i8>),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_fdae7(
    __location: *mut basic_string<i8>,
    __args: *const basic_string<i8>,
) -> *mut basic_string<i8> {
    construct_at_string_string_ptr_string_ref(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_9f8dd(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    construct_at_string_string_ptr_string_ref(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_ptr(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    construct_at_string_string_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_string_view_b4ec(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *const i8,
    __args_3: usize,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __Cr_construct_at_T_T_35_d9053::<basic_string_view<i8, char_traits_i8>>(
        __location,
        basic_string_view::<i8, char_traits_i8>::new_T(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_string_view_62ca(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    construct_at_string_view_6d00(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9337(
    __location: *mut tuple_Flag_ptr_Flag_ptr,
    __args: *mut Flag,
    __args_3: *mut Flag,
) -> *mut tuple_Flag_ptr_Flag_ptr {
    __Cr_construct_at_T_T_35_d9053::<tuple_Flag_ptr_Flag_ptr>(
        __location,
        tuple_Flag_ptr_Flag_ptr::new_Flag_ptr_Flag_ptr_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_f637(
    __location: *mut tuple_Tagged_HeapObject_SlotType_usize,
    __args: Tagged_HeapObject,
    __args_3: SlotType,
    __args_4: usize,
) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
    __Cr_construct_at_T_T_35_d9053::<tuple_Tagged_HeapObject_SlotType_usize>(
        __location,
        tuple_Tagged_HeapObject_SlotType_usize::new_bbdb(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_6004(
    __location: *mut unique_ptr_UpdatingItem,
    __args: *mut unique_ptr_RememberedSetUpdatingItem,
) -> *mut unique_ptr_UpdatingItem {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_UpdatingItem>(
        __location,
        unique_ptr_UpdatingItem::__Cr_new_T_192_5224d::<RememberedSetUpdatingItem>(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_e677(
    __location: *mut unordered_map_9342,
    __args: *mut unordered_map_9342,
) -> *mut unordered_map_9342 {
    construct_at_34d9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cf63(
    __location: *mut __Cr_vector_pair_fn_void_ptr_13e9a,
    __args: *mut __Cr_vector_pair_fn_void_ptr_13e9a,
) -> *mut __Cr_vector_pair_fn_void_ptr_13e9a {
    construct_at_361d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_u8_1c87(
    __location: *mut vector_JsType,
    __args: *const vector_JsType,
) -> *mut vector_JsType {
    construct_at_vector_u8_vector_u8_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_u8_d4f8(
    __location: *mut vector_JsType,
    __args: __wrap_iter<*const u8>,
    __args_3: __wrap_iter<*const u8>,
) -> *mut vector_JsType {
    construct_at_vector_u8_vector_u8_ptr___wrap_iter_const_u8_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a91a(
    __location: *mut weak_ptr<NativeModule>,
    __args: weak_ptr<NativeModule>,
) -> *mut weak_ptr<NativeModule> {
    __Cr_construct_at_T_T_35_d9053::<weak_ptr<NativeModule>>(
        __location,
        weak_ptr::<NativeModule>::__Cr_new_T_fe45d(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_d5dd(
    __location: *mut weak_ptr<NativeModule>,
    __args: *mut weak_ptr<NativeModule>,
) -> *mut weak_ptr<NativeModule> {
    __Cr_construct_at_T_T_35_d9053::<weak_ptr<NativeModule>>(
        __location,
        weak_ptr::<NativeModule>::__Cr_new_T_c68df(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Value_Unit_ref_Value_ptr(
    __location: *mut Unit_Value,
    __args: temporal_rs_Unit,
) -> *mut Unit_Value {
    __Cr_construct_at_T_T_35_d9053::<Unit_Value>(__location, __args.to_Value())
}

#[inline]
pub unsafe fn __construct_at_u8_u16_ref_u8_ptr(__location: *mut u8, __args: u16) -> *mut u8 {
    __Cr_construct_at_T_T_35_d9053::<u8>(__location, __args as u8)
}

#[inline]
pub unsafe fn __construct_at_usize_i32_usize_ptr(__location: *mut usize, __args: i32) -> *mut usize {
    __Cr_construct_at_T_T_35_d9053::<usize>(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_u32_usize_ptr(__location: *mut usize, __args: u32) -> *mut usize {
    __Cr_construct_at_T_T_35_d9053::<usize>(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_usize_ptr(__location: *mut usize) -> *mut usize {
    __Cr_construct_at_T_T_35_d9053::<usize>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_Node_Node_Node_ptr(
    __location: *mut AllocationProfile_Node,
    __args: *mut AllocationProfile_Node,
) -> *mut AllocationProfile_Node {
    __Cr_construct_at_T_T_35_d9053::<AllocationProfile_Node>(__location, AllocationProfile_Node::new(__args))
}

#[inline]
pub unsafe fn __construct_at_8313(
    __location: *mut CompiledWasmModule,
    __args: *mut CompiledWasmModule,
) -> *mut CompiledWasmModule {
    construct_at_bfa8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5fc3(
    __location: *mut CpuProfileDeoptInfo,
    __args: *mut CpuProfileDeoptInfo,
) -> *mut CpuProfileDeoptInfo {
    __Cr_construct_at_T_T_35_d9053::<CpuProfileDeoptInfo>(
        __location,
        CpuProfileDeoptInfo::new_CpuProfileDeoptInfo_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_HeapStatsUpdate_5cd3(
    __location: *mut HeapStatsUpdate,
    __args: u32,
    __args_3: u32,
    __args_4: u32,
) -> *mut HeapStatsUpdate {
    __Cr_construct_at_T_T_35_d9053::<HeapStatsUpdate>(__location, HeapStatsUpdate::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_Resolver_Resolver_ptr(
    __location: *mut WasmModuleCompilation_Impl_Resolver,
) -> *mut WasmModuleCompilation_Impl_Resolver {
    __Cr_construct_at_T_T_35_d9053::<WasmModuleCompilation_Impl_Resolver>(
        __location,
        WasmModuleCompilation_Impl_Resolver::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_WasmStreaming_31ba(
    __location: *mut WasmStreaming,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> *mut WasmStreaming {
    construct_at_WasmStreaming_2192(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AddressRegion_c9af(
    __location: *mut AddressRegion,
    __args: usize,
    __args_3: usize,
) -> *mut AddressRegion {
    __Cr_construct_at_T_T_35_d9053::<AddressRegion>(__location, AddressRegion::new_usize(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_MutexGuard_eeaf(
    __location: *mut LockGuard<Mutex>,
    __args: *mut Mutex,
) -> *mut LockGuard<Mutex> {
    __Cr_construct_at_T_T_35_d9053::<LockGuard<Mutex>>(__location, LockGuard::<Mutex>::new_Mutex_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_d084(
    __location: *mut LockGuard<RecursiveMutex>,
    __args: *mut RecursiveMutex,
) -> *mut LockGuard<RecursiveMutex> {
    __Cr_construct_at_T_T_35_d9053::<LockGuard<RecursiveMutex>>(
        __location,
        LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_a8bb(__location: *mut RandomNumberGenerator, __args: isize) -> *mut RandomNumberGenerator {
    construct_at_42f0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8491(
    __location: *mut RandomNumberGenerator,
    __args: FlagValue<i32>,
) -> *mut RandomNumberGenerator {
    construct_at_42f0(__location, __args.to_i32() as isize)
}

#[inline]
pub unsafe fn __construct_at_e1e3(
    __location: *mut base_SmallVector_fb147<OpIndex, 2>,
) -> *mut base_SmallVector_fb147<OpIndex, 2> {
    construct_at_e4b0(__location)
}

#[inline]
pub unsafe fn __construct_at_UniqueArray_i8_47d0(__location: *mut UniqueArray<i8>) -> *mut UniqueArray<i8> {
    __Cr_construct_at_T_T_35_d9053::<UniqueArray<i8>>(__location, <UniqueArray<i8>>::base_new_491a7())
}

#[inline]
pub unsafe fn __construct_at_UniqueArray_i8_629b(
    __location: *mut UniqueArray<i8>,
    __args: *mut UniqueArray<i8>,
) -> *mut UniqueArray<i8> {
    construct_at_UniqueArray_i8_5fb2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_55c8(
    __location: *mut UniqueArray<u8, *const u8>,
    __args: *mut UniqueArray<u8, *const u8>,
) -> *mut UniqueArray<u8, *const u8> {
    construct_at_7a9f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BreakLocation_44d4(
    __location: *mut BreakLocation,
    __args: i32,
    __args_3: i32,
    __args_4: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_BreakLocation_BreakLocation_ptr(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_BreakLocation_7a7a(
    __location: *mut BreakLocation,
    __args: i32,
    __args_3: u32,
    __args_4: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_BreakLocation_BreakLocation_ptr(__location, __args, __args_3 as i32, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9de6(
    __location: *mut SideEffectCheckScope,
    __args: *mut crate::include::v8_isolate::Isolate,
) -> *mut SideEffectCheckScope {
    construct_at_f7c4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_da71(
    __location: *mut AsyncCompilationResolver,
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
) -> *mut AsyncCompilationResolver {
    construct_at_1787(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_537c(
    __location: *mut AsyncInstantiateCompileResultResolver,
    __args: *mut crate::include::v8_isolate::Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
    __args_5: Local<Value>,
) -> *mut AsyncInstantiateCompileResultResolver {
    construct_at_3e7f(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_19d1(__location: *mut CodeCacheForTesting) -> *mut CodeCacheForTesting {
    __Cr_construct_at_T_T_35_d9053::<CodeCacheForTesting>(__location, CodeCacheForTesting::new())
}

#[inline]
pub unsafe fn __construct_at_7869(
    __location: *mut CppgcPlatformAdapter,
    __args: *mut Platform,
) -> *mut CppgcPlatformAdapter {
    __Cr_construct_at_T_T_35_d9053::<CppgcPlatformAdapter>(__location, CppgcPlatformAdapter::new(__args))
}

#[inline]
pub unsafe fn __construct_at_840d(
    __location: *mut DefaultInSandboxAllocator,
    __args: *mut Sandbox,
) -> *mut DefaultInSandboxAllocator {
    construct_at_49f6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Part_Part_Part_ptr(__location: *mut Part, __args: *mut Part) -> *mut Part {
    construct_at_Part_Part_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PatternData_8313(
    __location: *mut PatternData,
    __args: *const PatternData,
) -> *mut PatternData {
    construct_at_PatternData_PatternData_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PatternData_a535(
    __location: *mut PatternData,
    __args: *mut PatternData,
) -> *mut PatternData {
    construct_at_PatternData_PatternData_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PatternItem_dc5e(
    __location: *mut PatternItem,
    __args: *const PatternItem,
) -> *mut PatternItem {
    construct_at_PatternItem_PatternItem_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PatternItem_d236(
    __location: *mut PatternItem,
    __args: *mut PatternItem,
) -> *mut PatternItem {
    construct_at_PatternItem_PatternItem_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PatternMap_6231(
    __location: *mut PatternMap,
    __args: *const PatternMap,
) -> *mut PatternMap {
    __Cr_construct_at_T_T_35_d9053::<PatternMap>(__location, PatternMap::new(__args))
}

#[inline]
pub unsafe fn __construct_at_1c6e(
    __location: *mut SharedFunctionInfoAndCount,
    __args: Handle<SharedFunctionInfo>,
    __args_3: u32,
) -> *mut SharedFunctionInfoAndCount {
    __Cr_construct_at_T_T_35_d9053::<SharedFunctionInfoAndCount>(
        __location,
        SharedFunctionInfoAndCount::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_1358(
    __location: *mut SweepingOnMutatorThreadForGlobalHandlesScope,
    __args: *mut Isolate,
) -> *mut SweepingOnMutatorThreadForGlobalHandlesScope {
    construct_at_0c07(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0fdf(
    __location: *mut WeakProcessingForGlobalHandlesScope,
    __args: *mut TracedHandles,
) -> *mut WeakProcessingForGlobalHandlesScope {
    construct_at_5d34(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fb5c(__location: *mut AllocationCounter) -> *mut AllocationCounter {
    __Cr_construct_at_T_T_35_d9053::<AllocationCounter>(__location, AllocationCounter::new())
}

#[inline]
pub unsafe fn __construct_at_dd38(__location: *mut AllowReindexScope, __args: *mut i32) -> *mut AllowReindexScope {
    __Cr_construct_at_T_T_35_d9053::<AllowReindexScope>(__location, AllowReindexScope::new(__args))
}

#[inline]
pub unsafe fn __construct_at_BitVector_i32_72a0(
    __location: *mut BitVector,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut BitVector {
    construct_at_BitVector_BitVector_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e18f(
    __location: *mut ClassScope_HeritageParsingScope,
    __args: *mut ClassScope,
) -> *mut ClassScope_HeritageParsingScope {
    __Cr_construct_at_T_T_35_d9053::<ClassScope_HeritageParsingScope>(
        __location,
        ClassScope_HeritageParsingScope::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_CodeCommentEntry_8cd0(
    __location: *mut CodeCommentEntry,
    __args: *mut CodeCommentEntry,
) -> *mut CodeCommentEntry {
    construct_at_CodeCommentEntry_f802(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CompactionSpace_0196(
    __location: *mut CompactionSpace,
    __args: *mut Heap,
    __args_3: AllocationSpace,
    __args_4: Executability,
    __args_5: CompactionSpaceKind,
    __args_6: CompactionSpace_DestinationHeap,
) -> *mut CompactionSpace {
    construct_at_CompactionSpace_3222(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_559e(
    __location: *mut ContextWorklistPair,
    __args: *mut ContextWorklistPair,
) -> *mut ContextWorklistPair {
    __Cr_construct_at_T_T_35_d9053::<ContextWorklistPair>(__location, ContextWorklistPair::new(__args))
}

#[inline]
pub unsafe fn __construct_at_Counters_5fe4(__location: *mut Counters, __args: *mut Isolate) -> *mut Counters {
    construct_at_Counters_Counters_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CoverageBlock_76d5(
    __location: *mut CoverageBlock,
    __args: i32,
    __args_3: i32,
    __args_4: i32,
) -> *mut CoverageBlock {
    __Cr_construct_at_T_T_35_d9053::<CoverageBlock>(
        __location,
        CoverageBlock::new_i32(__args, __args_3, __args_4 as u32),
    )
}

#[inline]
pub unsafe fn __construct_at_CoverageBlock_e429(
    __location: *mut CoverageBlock,
    __args: u32,
    __args_3: u32,
    __args_4: u32,
) -> *mut CoverageBlock {
    __Cr_construct_at_T_T_35_d9053::<CoverageBlock>(
        __location,
        CoverageBlock::new_i32(__args as i32, __args_3 as i32, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_CoverageBlock_CoverageBlock_ptr(__location: *mut CoverageBlock) -> *mut CoverageBlock {
    __Cr_construct_at_T_T_35_d9053::<CoverageBlock>(__location, CoverageBlock::new())
}

#[inline]
pub unsafe fn __construct_at_CoverageFunction_78ab(
    __location: *mut CoverageFunction,
    __args: *mut CoverageFunction,
) -> *mut CoverageFunction {
    construct_at_CoverageFunction_3fd6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CoverageFunction_613d(
    __location: *mut CoverageFunction,
    __args: *mut CoverageFunction,
) -> *mut CoverageFunction {
    __Cr_construct_at_T_T_35_d9053::<CoverageFunction>(__location, CoverageFunction::new(__args))
}

#[inline]
pub unsafe fn __construct_at_CoverageScript_97e3(
    __location: *mut CoverageScript,
    __args: *mut CoverageScript,
) -> *mut CoverageScript {
    __Cr_construct_at_T_T_35_d9053::<CoverageScript>(__location, CoverageScript::new_CoverageScript_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_CpuFeatureScope_4096(
    __location: *mut CpuFeatureScope,
    __args: *mut LiftoffAssembler,
    __args_3: CpuFeature,
) -> *mut CpuFeatureScope {
    __Cr_construct_at_T_T_35_d9053::<CpuFeatureScope>(
        __location,
        CpuFeatureScope::new(__args as *mut AssemblerBase, __args_3, CpuFeatureScope::kCheckSupported),
    )
}

#[inline]
pub unsafe fn __construct_at_2741(
    __location: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __args: *const DebugEvaluate_ContextBuilder_ContextChainElement,
) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
    construct_at_a29a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b386(
    __location: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __args: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
    __Cr_construct_at_T_T_35_d9053::<DebugEvaluate_ContextBuilder_ContextChainElement>(
        __location,
        DebugEvaluate_ContextBuilder_ContextChainElement::new_ContextChainElement_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6501(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut DeferredFinalizationJobData,
) -> *mut DeferredFinalizationJobData {
    __Cr_construct_at_T_T_35_d9053::<DeferredFinalizationJobData>(__location, DeferredFinalizationJobData::new(__args))
}

#[inline]
pub unsafe fn __construct_at_e09c(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut Isolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut unique_ptr_UnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    construct_at_edb2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7f43(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut LocalIsolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut unique_ptr_UnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    construct_at_e138(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d91b(__location: *mut DeoptimizationLiteral) -> *mut DeoptimizationLiteral {
    __Cr_construct_at_T_T_35_d9053::<DeoptimizationLiteral>(__location, DeoptimizationLiteral::new())
}

#[inline]
pub unsafe fn __construct_at_4acd(
    __location: *mut DisableTemporaryObjectTracking,
    __args: *mut Debug,
) -> *mut DisableTemporaryObjectTracking {
    __Cr_construct_at_T_T_35_d9053::<DisableTemporaryObjectTracking>(
        __location,
        DisableTemporaryObjectTracking::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_3d78(__location: *mut DisallowJavascriptExecution) -> *mut DisallowJavascriptExecution {
    construct_at_77af(__location)
}

#[inline]
pub unsafe fn __construct_at_c257(
    __location: *mut DisallowSandboxAccess,
    __args: *const [i8; 31],
) -> *mut DisallowSandboxAccess {
    __Cr_construct_at_T_T_35_d9053::<DisallowSandboxAccess>(__location, DisallowSandboxAccess::new(__args as *const i8))
}

#[inline]
pub unsafe fn __construct_at_b981(
    __location: *mut DisallowSideEffectsInInterruptHandler,
    __args: *mut Isolate,
) -> *mut DisallowSideEffectsInInterruptHandler {
    construct_at_c7c2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_99b4(
    __location: *mut EmbedderStackStateScope,
    __args: *mut Heap,
    __args_3: EmbedderStackStateOrigin,
    __args_4: EmbedderStackState,
) -> *mut EmbedderStackStateScope {
    construct_at_511a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9922(
    __location: *mut EntrySourceLocation,
    __args: i32,
    __args_3: i32,
    __args_4: i32,
    __args_5: i32,
    __args_6: i32,
) -> *mut EntrySourceLocation {
    __Cr_construct_at_T_T_35_d9053::<EntrySourceLocation>(
        __location,
        EntrySourceLocation::new(__args, __args_3, __args_4, __args_5, __args_6),
    )
}

#[inline]
pub unsafe fn __construct_at_6011(
    __location: *mut FastJsonStringifier<u16>,
    __args: *mut Isolate,
) -> *mut FastJsonStringifier<u16> {
    construct_at_d6ef(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FeedbackNexus_265e(
    __location: *mut FeedbackNexus,
    __args: *mut Isolate,
    __args_3: Handle<FeedbackVector>,
    __args_4: FeedbackSlot,
) -> *mut FeedbackNexus {
    construct_at_FeedbackNexus_FeedbackNexus_ptr(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_91cb(
    __location: *mut FinalizeUnoptimizedCompilationData,
    __args: *mut Isolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: MaybeHandle<CoverageInfo>,
    __args_5: TimeDelta,
    __args_6: TimeDelta,
) -> *mut FinalizeUnoptimizedCompilationData {
    __Cr_construct_at_T_T_35_d9053::<FinalizeUnoptimizedCompilationData>(
        __location,
        FinalizeUnoptimizedCompilationData::new(__args, __args_3, __args_4, __args_5, __args_6),
    )
}

#[inline]
pub unsafe fn __construct_at_4320(
    __location: *mut FinalizeUnoptimizedCompilationData,
    __args: *mut LocalIsolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: MaybeHandle<CoverageInfo>,
    __args_5: TimeDelta,
    __args_6: TimeDelta,
) -> *mut FinalizeUnoptimizedCompilationData {
    construct_at_d47f(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7cf5(__location: *mut FutexManagedObjectWaitList) -> *mut FutexManagedObjectWaitList {
    __Cr_construct_at_T_T_35_d9053::<FutexManagedObjectWaitList>(__location, FutexManagedObjectWaitList::new())
}

#[inline]
pub unsafe fn __construct_at_CallbackData_2ea8(
    __location: *mut GCCallbacks_CallbackData,
    __args: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    __args_3: *mut crate::include::v8_isolate::Isolate,
    __args_4: GCType,
    __args_5: *mut rt::c_void,
) -> *mut GCCallbacks_CallbackData {
    __Cr_construct_at_T_T_35_d9053::<GCCallbacks_CallbackData>(
        __location,
        GCCallbacks_CallbackData::new(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_CallbackData_fc7b(
    __location: *mut GCCallbacksInSafepoint_CallbackData,
    __args: Option<unsafe fn(*mut rt::c_void)>,
    __args_3: *mut rt::c_void,
    __args_4: GCCallbacksInSafepoint_GCType,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    __Cr_construct_at_T_T_35_d9053::<GCCallbacksInSafepoint_CallbackData>(
        __location,
        GCCallbacksInSafepoint_CallbackData::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_251e(
    __location: *mut GlobalSafepointScope,
    __args: *mut Isolate,
) -> *mut GlobalSafepointScope {
    construct_at_052d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_de6b(
    __location: *mut Handle<BytecodeArray>,
    __args: internal_Tagged_c3d49<BytecodeArray>,
    __args_3: *mut LocalHeap,
) -> *mut Handle<BytecodeArray> {
    __Cr_construct_at_T_T_35_d9053::<Handle<BytecodeArray>>(
        __location,
        Handle::<BytecodeArray>::new_T_LocalHeap_ptr(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_Handle_Object_Handle_Object_ptr(__location: *mut Handle<Object>) -> *mut Handle<Object> {
    __Cr_construct_at_T_T_35_d9053::<Handle<Object>>(__location, Handle::<Object>::new())
}

#[inline]
pub unsafe fn __construct_at_HandlerTable_2f6b(
    __location: *mut HandlerTable,
    __args: internal_Tagged_c3d49<BytecodeArray>,
) -> *mut HandlerTable {
    construct_at_HandlerTable_HandlerTable_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_HeapEntry_f8aa(
    __location: *mut HeapEntry,
    __args: *mut HeapSnapshot,
    __args_3: i32,
    __args_4: HeapEntry_Type,
    __args_5: *const i8,
    __args_6: u32,
    __args_7: usize,
    __args_8: u32,
) -> *mut HeapEntry {
    construct_at_HeapEntry_HeapEntry_ptr(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __construct_at_HeapGraphEdge_467c(
    __location: *mut HeapGraphEdge,
    __args: HeapGraphEdge_Type,
    __args_3: *const i8,
    __args_4: *mut HeapEntry,
    __args_5: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    construct_at_HeapGraphEdge_HeapGraphEdge_ptr_i8_ptr(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_HeapGraphEdge_3257(
    __location: *mut HeapGraphEdge,
    __args: HeapGraphEdge_Type,
    __args_3: i32,
    __args_4: *mut HeapEntry,
    __args_5: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    construct_at_HeapGraphEdge_HeapGraphEdge_ptr(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_EntryInfo_i32_12d0(
    __location: *mut HeapObjectsMap_EntryInfo,
    __args: i32,
    __args_3: usize,
    __args_4: i32,
    __args_5: bool,
) -> *mut HeapObjectsMap_EntryInfo {
    __Cr_construct_at_T_T_35_d9053::<HeapObjectsMap_EntryInfo>(
        __location,
        HeapObjectsMap_EntryInfo::new(__args as u32, __args_3, __args_4 as u32, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_TimeInterval_7fdd(
    __location: *mut HeapObjectsMap_TimeInterval,
    __args: u32,
) -> *mut HeapObjectsMap_TimeInterval {
    __Cr_construct_at_T_T_35_d9053::<HeapObjectsMap_TimeInterval>(__location, HeapObjectsMap_TimeInterval::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ICInfo_ICInfo_ptr(__location: *mut ICInfo) -> *mut ICInfo {
    construct_at_ICInfo_ICInfo_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_5d25(
    __location: *mut IcuBreakIteratorWithText,
    __args: *mut unique_ptr_BreakIterator,
) -> *mut IcuBreakIteratorWithText {
    construct_at_0607(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6146(
    __location: *mut IcuBreakIteratorWithText,
    __args: *mut Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle<String_>,
) -> *mut IcuBreakIteratorWithText {
    construct_at_3dce(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fa3e(
    __location: *mut IgnoreLocalGCRequests,
    __args: *mut Heap,
) -> *mut IgnoreLocalGCRequests {
    __Cr_construct_at_T_T_35_d9053::<IgnoreLocalGCRequests>(__location, IgnoreLocalGCRequests::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ExceptionScope_dc56(
    __location: *mut Isolate_ExceptionScope,
    __args: *mut Isolate,
) -> *mut Isolate_ExceptionScope {
    __Cr_construct_at_T_T_35_d9053::<Isolate_ExceptionScope>(__location, Isolate_ExceptionScope::new(__args))
}

#[inline]
pub unsafe fn __construct_at_2e35(
    __location: *mut IsolateSafepointScope,
    __args: *mut Heap,
) -> *mut IsolateSafepointScope {
    construct_at_63b7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f24f(
    __location: *mut JumpTableInfoEntry,
    __args: u32,
    __args_3: i32,
) -> *mut JumpTableInfoEntry {
    __Cr_construct_at_T_T_35_d9053::<JumpTableInfoEntry>(__location, JumpTableInfoEntry::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_c6ea(__location: *mut LinearAreaOriginalData) -> *mut LinearAreaOriginalData {
    construct_at_fd4f(__location)
}

#[inline]
pub unsafe fn __construct_at_MainAllocator_5f89(
    __location: *mut MainAllocator,
    __args: *mut LocalHeap,
    __args_3: *mut OldSpace,
    __args_4: StrongAlias<IsNewGenerationTag, bool>,
    __args_5: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    construct_at_MainAllocator_MainAllocator_ptr_LocalHeap_ptr(
        __location,
        __args,
        __args_3 as *mut SpaceWithLinearArea,
        __args_4,
        __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_MainAllocator_b87b(
    __location: *mut MainAllocator,
    __args: *mut LocalHeap,
    __args_3: *mut SpaceWithLinearArea,
    __args_4: StrongAlias<IsNewGenerationTag, bool>,
    __args_5: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    construct_at_MainAllocator_MainAllocator_ptr_LocalHeap_ptr(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_Local_a39b(
    __location: *mut MarkingWorklists_Local,
    __args: *mut MarkingWorklists,
) -> *mut MarkingWorklists_Local {
    construct_at_Local_865f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dc86(
    __location: *mut MemoryAllocator_MemoryChunkAllocationResult,
    __args: *mut MemoryAllocator_MemoryChunkAllocationResult,
) -> *mut MemoryAllocator_MemoryChunkAllocationResult {
    construct_at_e2d8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Request_Request_Request_ptr(
    __location: *mut MemoryMeasurement_Request,
    __args: *mut MemoryMeasurement_Request,
) -> *mut MemoryMeasurement_Request {
    __Cr_construct_at_T_T_35_d9053::<MemoryMeasurement_Request>(__location, MemoryMeasurement_Request::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ecae(
    __location: *mut MemoryPool_PooledVirtualMemory,
    __args: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    construct_at_5a5f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OFStream_d79c(__location: *mut OFStream, __args: *mut _IO_FILE) -> *mut OFStream {
    construct_at_OFStream_OFStream_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4d08(__location: *mut OperationsBarrier) -> *mut OperationsBarrier {
    construct_at_3d08(__location)
}

#[inline]
pub unsafe fn __construct_at_e5ed(
    __location: *mut OptionalTimedHistogramScope,
    __args: *mut TimedHistogram,
    __args_3: *mut Isolate,
    __args_4: OptionalTimedHistogramScopeMode,
) -> *mut OptionalTimedHistogramScope {
    __Cr_construct_at_T_T_35_d9053::<OptionalTimedHistogramScope>(
        __location,
        OptionalTimedHistogramScope::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_ParkedMutexGuard_0167(
    __location: *mut ParkedMutexGuard,
    __args: *mut LocalIsolate,
    __args_3: *mut Mutex,
) -> *mut ParkedMutexGuard {
    construct_at_ParkedMutexGuard_d281(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6837(
    __location: *mut PerClientSafepointData,
    __args: *mut Isolate,
) -> *mut PerClientSafepointData {
    construct_at_0611(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_45b4(
    __location: *mut PerClientSafepointData,
    __args: *mut PerClientSafepointData,
) -> *mut PerClientSafepointData {
    construct_at_a0b5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ea8e(
    __location: *mut internal_PerThreadAssertScopeEmpty_4cc17<false>,
) -> *mut internal_PerThreadAssertScopeEmpty_4cc17<false> {
    __Cr_construct_at_T_T_35_d9053::<internal_PerThreadAssertScopeEmpty_4cc17<false>>(
        __location,
        internal_PerThreadAssertScopeEmpty_4cc17::<false>::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_5603(
    __location: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> *mut internal_PerThreadAssertScopeEmpty_a2f5d<false> {
    __Cr_construct_at_T_T_35_d9053::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>(
        __location,
        internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_b2f0(
    __location: *mut internal_PerThreadAssertScopeEmpty_b2a27<true, 4>,
) -> *mut internal_PerThreadAssertScopeEmpty_b2a27<true, 4> {
    __Cr_construct_at_T_T_35_d9053::<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>(
        __location,
        internal_PerThreadAssertScopeEmpty_b2a27::<true, 4>::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_PooledPage_67ce(__location: *mut PooledPage, __args: *mut PooledPage) -> *mut PooledPage {
    construct_at_PooledPage_PooledPage_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5968(
    __location: *mut ProfilingMigrationObserver,
    __args: *mut Heap,
) -> *mut ProfilingMigrationObserver {
    __Cr_construct_at_T_T_35_d9053::<ProfilingMigrationObserver>(__location, ProfilingMigrationObserver::new(__args))
}

#[inline]
pub unsafe fn __construct_at_7c8c(__location: *mut PropertyDescriptor) -> *mut PropertyDescriptor {
    __Cr_construct_at_T_T_35_d9053::<PropertyDescriptor>(__location, PropertyDescriptor::new())
}

#[inline]
pub unsafe fn __construct_at_dd94(
    __location: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    __args: u32,
    __args_3: usize,
    __args_4: ExternalPointerTag,
) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
    __Cr_construct_at_T_T_35_d9053::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>(
        __location,
        ReadOnlyArtifacts_ExternalPointerRegistryEntry::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_c111(
    __location: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    __args: u32,
    __args_3: usize,
    __args_4: TrustedPointerTag,
) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
    __Cr_construct_at_T_T_35_d9053::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>(
        __location,
        ReadOnlyArtifacts_TrustedPointerRegistryEntry::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_SafepointScope_0c45(
    __location: *mut SafepointScope,
    __args: *mut Isolate,
    __args_3: GlobalSafepointForSharedSpaceIsolateTag,
) -> *mut SafepointScope {
    construct_at_SafepointScope_b58a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_CompressedEntry_317f(
    __location: *mut SafepointTableBuilder_CompressedEntry,
    __args: i32,
    __args_3: u32,
    __args_4: u32,
    __args_5: *mut BitVector,
) -> *mut SafepointTableBuilder_CompressedEntry {
    __Cr_construct_at_T_T_35_d9053::<SafepointTableBuilder_CompressedEntry>(
        __location,
        SafepointTableBuilder_CompressedEntry::new(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_Stream_e292(
    __location: *mut SegmentsIterator_Segment_CompactionResult_Stream,
    __args: reverse_iterator<__tree_const_iterator_Segment_007c>,
    __args_3: reverse_iterator<__tree_const_iterator_Segment_007c>,
    __args_4: CompactibleExternalEntityTable_d881_CompactionResult,
) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
    __Cr_construct_at_T_T_35_d9053::<SegmentsIterator_Segment_CompactionResult_Stream>(
        __location,
        SegmentsIterator_Segment_CompactionResult_Stream::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_924c(
    __location: *mut SetCurrentIsolateScope,
    __args: *mut Isolate,
) -> *mut SetCurrentIsolateScope {
    __Cr_construct_at_T_T_35_d9053::<SetCurrentIsolateScope>(__location, SetCurrentIsolateScope::new(__args))
}

#[inline]
pub unsafe fn __construct_at_2367(
    __location: *mut SharedObjectConditionalSafePublishGuard,
    __args: *mut HeapObject,
    __args_3: AllocationType,
) -> *mut SharedObjectConditionalSafePublishGuard {
    __Cr_construct_at_T_T_35_d9053::<SharedObjectConditionalSafePublishGuard>(
        __location,
        SharedObjectConditionalSafePublishGuard::new_AllocationType(
            Tagged_HeapObject::new_HeapObject_ptr(__args),
            __args_3,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_3cfd(
    __location: *mut SnapshotCreatorImpl_SerializableContext,
    __args: *mut usize,
    __args_3: *mut SerializeEmbedderFieldsCallback,
) -> *mut SnapshotCreatorImpl_SerializableContext {
    __Cr_construct_at_T_T_35_d9053::<SnapshotCreatorImpl_SerializableContext>(
        __location,
        SnapshotCreatorImpl_SerializableContext::new_usize_ptr(__args, *__args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_StdoutStream_StdoutStream_ptr(__location: *mut StdoutStream) -> *mut StdoutStream {
    construct_at_StdoutStream_StdoutStream_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_SuppressDebug_2444(
    __location: *mut SuppressDebug,
    __args: *mut Debug,
) -> *mut SuppressDebug {
    __Cr_construct_at_T_T_35_d9053::<SuppressDebug>(__location, SuppressDebug::new(__args))
}

#[inline]
pub unsafe fn __construct_at_4975(
    __location: *mut Sweeper_ConcurrentMajorSweeper,
    __args: *mut Sweeper,
) -> *mut Sweeper_ConcurrentMajorSweeper {
    __Cr_construct_at_T_T_35_d9053::<Sweeper_ConcurrentMajorSweeper>(
        __location,
        Sweeper_ConcurrentMajorSweeper::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_5681(
    __location: *mut Sweeper_ConcurrentMinorSweeper,
    __args: *mut Sweeper,
) -> *mut Sweeper_ConcurrentMinorSweeper {
    __Cr_construct_at_T_T_35_d9053::<Sweeper_ConcurrentMinorSweeper>(
        __location,
        Sweeper_ConcurrentMinorSweeper::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_455f(__location: *mut TaggedImpl<1, usize>) -> *mut TaggedImpl<1, usize> {
    __Cr_construct_at_T_T_35_d9053::<TaggedImpl<1, usize>>(__location, TaggedImpl::<1, usize>::internal_new_ad9d5())
}

#[inline]
pub unsafe fn __construct_at_JitPageReference_e7c9(
    __location: *mut ThreadIsolation_JitPageReference,
    __args: *mut ThreadIsolation_JitPageReference,
) -> *mut ThreadIsolation_JitPageReference {
    __Cr_construct_at_T_T_35_d9053::<ThreadIsolation_JitPageReference>(
        __location,
        ThreadIsolation_JitPageReference::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ba6e(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
    __args_3: *mut Isolate,
) -> *mut TimedHistogramScope {
    __Cr_construct_at_T_T_35_d9053::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, __args_3, std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_1764(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
) -> *mut TimedHistogramScope {
    __Cr_construct_at_T_T_35_d9053::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, std::ptr::null_mut::<Isolate>(), std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_UnparkedScope_c0e2(
    __location: *mut UnparkedScope,
    __args: *mut LocalIsolate,
) -> *mut UnparkedScope {
    __Cr_construct_at_T_T_35_d9053::<UnparkedScope>(__location, UnparkedScope::new_LocalIsolate_ptr(__args))
}

#[inline]
pub unsafe fn __construct_at_Chunk_u8_ptr_ref_ff4e(
    __location: *mut Utf8ExternalStreamingStream_Chunk,
    __args: *const u8,
    __args_3: usize,
    __args_4: *mut Utf8ExternalStreamingStream_StreamPosition,
) -> *mut Utf8ExternalStreamingStream_Chunk {
    __Cr_construct_at_T_T_35_d9053::<Utf8ExternalStreamingStream_Chunk>(
        __location,
        Utf8ExternalStreamingStream_Chunk::new_u8_ptr(__args, __args_3, *__args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_Chunk_Chunk_Chunk_ptr(
    __location: *mut Utf8ExternalStreamingStream_Chunk,
    __args: *mut Utf8ExternalStreamingStream_Chunk,
) -> *mut Utf8ExternalStreamingStream_Chunk {
    __Cr_construct_at_T_T_35_d9053::<Utf8ExternalStreamingStream_Chunk>(
        __location,
        Utf8ExternalStreamingStream_Chunk::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_VirtualMemory_ee11(
    __location: *mut VirtualMemory,
    __args: *mut VirtualMemory,
) -> *mut VirtualMemory {
    construct_at_VirtualMemory_VirtualMemory_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b295(__location: *mut WasmDispatchTableData) -> *mut WasmDispatchTableData {
    __Cr_construct_at_T_T_35_d9053::<WasmDispatchTableData>(__location, WasmDispatchTableData::new())
}

#[inline]
pub unsafe fn __construct_at_MarkingItem_300b(
    __location: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __args: *mut MutablePage,
    __args_3: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
    __args_4: *mut SlotSet,
    __args_5: *mut SlotSet,
) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    __Cr_construct_at_T_T_35_d9053::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>(
        __location,
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::new_SlotSet_ptr(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_MarkingItem_cd6b(
    __location: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __args: *mut MutablePage,
    __args_3: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
    __args_4: *mut TypedSlotSet,
) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    __Cr_construct_at_T_T_35_d9053::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>(
        __location,
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_Zone_b0d4(
    __location: *mut Zone,
    __args: *mut AccountingAllocator,
    __args_3: *const [i8; 22],
) -> *mut Zone {
    construct_at_Zone_Zone_ptr(__location, __args, __args_3 as *const i8)
}

#[inline]
pub unsafe fn __construct_at_ZoneList_bool_f9b6(
    __location: *mut ZoneList<bool>,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut ZoneList<bool> {
    __Cr_construct_at_T_T_35_d9053::<ZoneList<bool>>(
        __location,
        ZoneList::<bool>::internal_new_i32_Zone_ptr_a117b(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_ZoneMap_i32_i32_7aac(
    __location: *mut internal_ZoneMap_10317<i32, i32>,
    __args: *mut Zone,
) -> *mut internal_ZoneMap_10317<i32, i32> {
    construct_at_ZoneMap_i32_i32_3743(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ZoneMap_i32_i32_8102(
    __location: *mut internal_ZoneMap_10317<i32, i32>,
    __args: *mut internal_ZoneMap_10317<i32, i32>,
) -> *mut internal_ZoneMap_10317<i32, i32> {
    construct_at_ZoneMap_i32_i32_ba0b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b065(
    __location: *mut ZoneVector_pair_Variable_OpIndex,
    __args: *mut ZoneVector_pair_Variable_OpIndex,
) -> *mut ZoneVector_pair_Variable_OpIndex {
    construct_at_7eaa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_250f(
    __location: *mut ZoneVector_pair_Variable_OpIndex,
    __args: *mut ZoneVector_pair_Variable_OpIndex,
) -> *mut ZoneVector_pair_Variable_OpIndex {
    construct_at_b2fa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ZoneVector_u8_7904(
    __location: *mut ZoneVector<u8>,
    __args: *const u8,
    __args_3: *const u8,
    __args_4: *mut Zone,
) -> *mut ZoneVector<u8> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<u8>>(
        __location,
        ZoneVector::<u8>::new_const_u8_ptr_6ac1(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_7f07(
    __location: *mut ZoneVector<ZoneVector<bool>>,
    __args: *mut Zone,
) -> *mut ZoneVector<ZoneVector<bool>> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<ZoneVector<bool>>>(
        __location,
        ZoneVector::<ZoneVector<bool>>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_1fc2(
    __location: *mut BaselineCompilerTask,
    __args: *mut Isolate,
    __args_3: *mut PersistentHandles,
    __args_4: internal_Tagged_c3d49<SharedFunctionInfo>,
) -> *mut BaselineCompilerTask {
    __Cr_construct_at_T_T_35_d9053::<BaselineCompilerTask>(
        __location,
        BaselineCompilerTask::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_681d(
    __location: *mut BytecodeOffsetIterator,
    __args: Handle<TrustedByteArray>,
    __args_3: Handle<BytecodeArray>,
) -> *mut BytecodeOffsetIterator {
    construct_at_a981(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dfe7(
    __location: *mut BytecodeLivenessMap,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut BytecodeLivenessMap {
    __Cr_construct_at_T_T_35_d9053::<BytecodeLivenessMap>(__location, BytecodeLivenessMap::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_d1a3(
    __location: *mut CodeAssemblerCompilationJob_TFDataAndPipeline,
    __args: *mut CodeAssemblerTurboshaftCompilationJob,
) -> *mut CodeAssemblerCompilationJob_TFDataAndPipeline {
    construct_at_51b3(__location, __args as *mut CodeAssemblerCompilationJob)
}

#[inline]
pub unsafe fn __construct_at_NodeOriginTable_3b34(
    __location: *mut NodeOriginTable,
    __args: *mut TFGraph,
) -> *mut NodeOriginTable {
    construct_at_NodeOriginTable_722c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OsrHelper_a7c6(
    __location: *mut OsrHelper,
    __args: *mut OptimizedCompilationInfo,
) -> *mut OsrHelper {
    construct_at_OsrHelper_OsrHelper_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1c79(
    __location: *mut CatchScopeImpl<Assembler_ee4f>,
    __args: *mut Assembler_ee4f,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_ee4f> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_ee4f>>(
        __location,
        CatchScopeImpl::<Assembler_ee4f>::new_Assembler_ee4f_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_c152(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_18f2>,
    __args: *mut Assembler_GraphVisitor_18f2,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_18f2> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_18f2>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_18f2>::new_Assembler_GraphVisitor_18f2_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_809d(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_a18e>,
    __args: *mut Assembler_GraphVisitor_a18e,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_a18e> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_a18e>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_a18e>::new_Assembler_GraphVisitor_a18e_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_6987(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_81c9>,
    __args: *mut Assembler_GraphVisitor_81c9,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_81c9> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_81c9>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_81c9>::new_Assembler_GraphVisitor_81c9_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_00fa(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_83cf>,
    __args: *mut Assembler_GraphVisitor_83cf,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_83cf> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_83cf>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_83cf>::new_Assembler_GraphVisitor_83cf_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_35b2(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_0103>,
    __args: *mut Assembler_GraphVisitor_0103,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_0103> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_0103>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_0103>::new_Assembler_GraphVisitor_0103_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_10d9(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_ba3d>,
    __args: *mut Assembler_GraphVisitor_ba3d,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_ba3d> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_ba3d>::new_Assembler_GraphVisitor_ba3d_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5d10(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_23d7>,
    __args: *mut Assembler_GraphVisitor_23d7,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_23d7> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_23d7>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_23d7>::new_Assembler_GraphVisitor_23d7_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_a734(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_e513>,
    __args: *mut Assembler_GraphVisitor_e513,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_e513> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_e513>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_e513>::new_Assembler_GraphVisitor_e513_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_c09c(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_8128>,
    __args: *mut Assembler_GraphVisitor_8128,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_8128> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_8128>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_8128>::new_Assembler_GraphVisitor_8128_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_1507(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_9720>,
    __args: *mut Assembler_GraphVisitor_9720,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_9720> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_9720>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_9720>::new_Assembler_GraphVisitor_9720_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_057f(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_0a00>,
    __args: *mut Assembler_GraphVisitor_0a00,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_0a00> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_0a00>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_0a00>::new_Assembler_GraphVisitor_0a00_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_657c(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_5b86>,
    __args: *mut Assembler_GraphVisitor_5b86,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_5b86> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_5b86>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_5b86>::new_Assembler_GraphVisitor_5b86_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_1027(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_9ab6>,
    __args: *mut Assembler_GraphVisitor_9ab6,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_9ab6> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_9ab6>::new_Assembler_GraphVisitor_9ab6_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e22d(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_1865>,
    __args: *mut Assembler_GraphVisitor_1865,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_1865> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_1865>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_1865>::new_Assembler_GraphVisitor_1865_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5081(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_7bc5>,
    __args: *mut Assembler_GraphVisitor_7bc5,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_7bc5> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_7bc5>::new_Assembler_GraphVisitor_7bc5_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_145b(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_46d9>,
    __args: *mut Assembler_GraphVisitor_46d9,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_46d9> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_46d9>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_46d9>::new_Assembler_GraphVisitor_46d9_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0e6b(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_c1bf>,
    __args: *mut Assembler_GraphVisitor_c1bf,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_c1bf> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_c1bf>::new_Assembler_GraphVisitor_c1bf_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5bca(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_242c>,
    __args: *mut Assembler_GraphVisitor_242c,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_242c> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_242c>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_242c>::new_Assembler_GraphVisitor_242c_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_2fad(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_a13d>,
    __args: *mut Assembler_GraphVisitor_a13d,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_a13d> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_a13d>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_a13d>::new_Assembler_GraphVisitor_a13d_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_9737(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_c47c>,
    __args: *mut Assembler_GraphVisitor_c47c,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_c47c> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_c47c>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_c47c>::new_Assembler_GraphVisitor_c47c_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_9b91(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_bef9>,
    __args: *mut Assembler_GraphVisitor_bef9,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_bef9> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_bef9>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_bef9>::new_Assembler_GraphVisitor_bef9_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_f7a8(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __args: *mut Assembler_GraphVisitor_WasmRevecReducer,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_WasmRevecReducer>::new_Assembler_GraphVisitor_WasmRevecReducer_ref(
            __args, __args_3,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_fc5d(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __args: *mut Assembler_GraphVisitor_WasmShuffleReducer,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_WasmShuffleReducer>::new_Assembler_GraphVisitor_WasmShuffleReducer_ref(
            __args, __args_3,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_827a(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor>,
    __args: *mut Assembler_GraphVisitor,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor>::new_Assembler_GraphVisitor_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_aea9(
    __location: *mut CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __args: *mut Assembler_ReschedulingReducer_GraphVisitor,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>(__location, CatchScopeImpl::<Assembler_ReschedulingReducer_GraphVisitor>::new_Assembler_ReschedulingReducer_GraphVisitor_ref(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_2e4c(
    __location: *mut CatchScopeImpl<Assembler_9a5c>,
    __args: *mut Assembler_9a5c,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_9a5c> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_9a5c>>(
        __location,
        CatchScopeImpl::<Assembler_9a5c>::new_Assembler_9a5c_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_9121(
    __location: *mut FixedOpIndexSidetable<u8>,
    __args: *mut FixedOpIndexSidetable<u8>,
) -> *mut FixedOpIndexSidetable<u8> {
    construct_at_dca6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MemoryAnalyzer_c496(
    __location: *mut MemoryAnalyzer,
    __args: *mut PipelineData,
    __args_3: *mut Zone,
    __args_4: *const Graph,
    __args_5: MemoryAnalyzer_AllocationFolding,
    __args_6: bool,
) -> *mut MemoryAnalyzer {
    construct_at_MemoryAnalyzer_095c(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_OpIndex_V_Word32_OpIndex_ptr(
    __location: *mut OpIndex,
    __args: V<WordWithBits<32>>,
) -> *mut OpIndex {
    __Cr_construct_at_T_T_35_d9053::<OpIndex>(__location, __args.base)
}

#[inline]
pub unsafe fn __construct_at_PipelineData_e804(
    __location: *mut PipelineData,
    __args: *mut ZoneStats,
    __args_3: TurboshaftPipelineKind,
    __args_4: *mut Isolate,
    __args_5: *mut OptimizedCompilationInfo,
    __args_6: *mut AssemblerOptions,
    __args_7: i32,
) -> *mut PipelineData {
    construct_at_PipelineData_PipelineData_ptr(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_UseMap_Graph_ref_d1bf(
    __location: *mut UseMap,
    __args: *mut Graph,
    __args_3: *mut Zone,
) -> *mut UseMap {
    construct_at_UseMap_UseMap_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_BuiltinComponent_7654(
    __location: *mut BuiltinComponent,
    __args: *const CallDescriptor,
    __args_3: __Cr_optional_15d95<BytecodeHandlerData>,
) -> *mut BuiltinComponent {
    __Cr_construct_at_T_T_35_d9053::<BuiltinComponent>(__location, BuiltinComponent::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_CodegenComponent_8785(
    __location: *mut CodegenComponent,
    __args: *mut ZoneStats,
) -> *mut CodegenComponent {
    __Cr_construct_at_T_T_35_d9053::<CodegenComponent>(__location, CodegenComponent::new(__args))
}

#[inline]
pub unsafe fn __construct_at_GraphComponent_60e5(
    __location: *mut GraphComponent,
    __args: *mut ZoneStats,
) -> *mut GraphComponent {
    __Cr_construct_at_T_T_35_d9053::<GraphComponent>(__location, GraphComponent::new(__args))
}

#[inline]
pub unsafe fn __construct_at_GraphComponent_cf36(
    __location: *mut GraphComponent,
    __args: *mut ZoneWithName,
) -> *mut GraphComponent {
    construct_at_GraphComponent_7393(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9ce4(
    __location: *mut InstructionComponent,
    __args: *mut ZoneStats,
) -> *mut InstructionComponent {
    __Cr_construct_at_T_T_35_d9053::<InstructionComponent>(__location, InstructionComponent::new(__args))
}

#[inline]
pub unsafe fn __construct_at_4dd2(
    __location: *mut RegisterComponent,
    __args: *mut ZoneStats,
) -> *mut RegisterComponent {
    __Cr_construct_at_T_T_35_d9053::<RegisterComponent>(__location, RegisterComponent::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ContextScope_2649(
    __location: *mut BytecodeGenerator_ContextScope,
    __args: *mut BytecodeGenerator,
    __args_3: *mut Scope,
    __args_4: Register,
) -> *mut BytecodeGenerator_ContextScope {
    construct_at_ContextScope_ContextScope_ptr(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_CurrentScope_13df(
    __location: *mut BytecodeGenerator_CurrentScope,
    __args: *mut BytecodeGenerator,
    __args_3: *mut Scope,
) -> *mut BytecodeGenerator_CurrentScope {
    __Cr_construct_at_T_T_35_d9053::<BytecodeGenerator_CurrentScope>(
        __location,
        BytecodeGenerator_CurrentScope::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e812(
    __location: *mut BytecodeGenerator_HoleCheckElisionScope,
    __args: *mut BytecodeGenerator,
) -> *mut BytecodeGenerator_HoleCheckElisionScope {
    __Cr_construct_at_T_T_35_d9053::<BytecodeGenerator_HoleCheckElisionScope>(
        __location,
        BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_7b78(
    __location: *mut IgnoreListCursor<tuple_ValueNode_ptr_i32>,
    __args: *const ZoneSet<tuple_ValueNode_ptr_i32>,
) -> *mut IgnoreListCursor<tuple_ValueNode_ptr_i32> {
    __Cr_construct_at_T_T_35_d9053::<IgnoreListCursor<tuple_ValueNode_ptr_i32>>(
        __location,
        IgnoreListCursor::<tuple_ValueNode_ptr_i32>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_e4e6(
    __location: *mut LoopInvariantPropertyFilter,
    __args: *const LoopEffects,
    __args_3: *mut ZoneSet<*mut ValueNode>,
    __args_4: *mut KnownNodeAspects,
) -> *mut LoopInvariantPropertyFilter {
    __Cr_construct_at_T_T_35_d9053::<LoopInvariantPropertyFilter>(
        __location,
        LoopInvariantPropertyFilter::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_LoopUsedNodes_c291(
    __location: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __args: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
    construct_at_LoopUsedNodes_LoopUsedNodes_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_acf8(
    __location: *mut MaglevGraphLabellerScope,
    __args: *mut MaglevGraphLabeller,
) -> *mut MaglevGraphLabellerScope {
    construct_at_c6fd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PendingSplice_a433(
    __location: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __args: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
) -> *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer> {
    construct_at_PendingSplice_PendingSplice_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fb34(
    __location: *mut MapInference<MaglevGraphBuilder>,
    __args: *mut MaglevGraphBuilder,
    __args_3: *mut ValueNode,
) -> *mut MapInference<MaglevGraphBuilder> {
    __Cr_construct_at_T_T_35_d9053::<MapInference<MaglevGraphBuilder>>(
        __location,
        MapInference::<MaglevGraphBuilder>::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_Label_3b8b(
    __location: *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __args: *mut SubgraphBase_3fd1_LabelForTrackingInterpreterFrameState,
) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
    __Cr_construct_at_T_T_35_d9053::<SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>(
        __location,
        SubgraphBase_Label::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Variable_i32_Variable_ptr(
    __location: *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __args: i32,
) -> *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
    __Cr_construct_at_T_T_35_d9053::<SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>(
        __location,
        SubgraphBase_Variable::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Recorder_Recorder_ptr(__location: *mut Recorder) -> *mut Recorder {
    construct_at_Recorder_Recorder_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_BigUnit_597e(
    __location: *mut CompilationUnitQueues_BigUnit,
    __args: usize,
    __args_3: WasmCompilationUnit,
) -> *mut CompilationUnitQueues_BigUnit {
    __Cr_construct_at_T_T_35_d9053::<CompilationUnitQueues_BigUnit>(
        __location,
        CompilationUnitQueues_BigUnit::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_ccf3(
    __location: *mut CompilationUnitQueues_NonblockingPriorityUnit,
    __args: usize,
    __args_3: WasmCompilationUnit,
) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
    __Cr_construct_at_T_T_35_d9053::<CompilationUnitQueues_NonblockingPriorityUnit>(
        __location,
        CompilationUnitQueues_NonblockingPriorityUnit::new(__args as i32, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_bc0d(
    __location: *mut CompileLazyTimingScope,
    __args: *mut Counters,
) -> *mut CompileLazyTimingScope {
    __Cr_construct_at_T_T_35_d9053::<CompileLazyTimingScope>(__location, CompileLazyTimingScope::new(__args))
}

#[inline]
pub unsafe fn __construct_at_EntryBuilder_8b6d(
    __location: *mut DebugSideTableBuilder_EntryBuilder,
    __args: *mut DebugSideTableBuilder_EntryBuilder,
) -> *mut DebugSideTableBuilder_EntryBuilder {
    __Cr_construct_at_T_T_35_d9053::<DebugSideTableBuilder_EntryBuilder>(
        __location,
        DebugSideTableBuilder_EntryBuilder::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_354e(
    __location: *mut LiftoffCompiler_TraceFunctionExit,
    __args: *mut LiftoffCompiler,
    __args_3: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler,
) -> *mut LiftoffCompiler_TraceFunctionExit {
    construct_at_460d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f73d(
    __location: *mut NativeModuleWireBytesStorage,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> *mut NativeModuleWireBytesStorage {
    construct_at_c85e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WeakScriptHandle_dcc6(
    __location: *mut WeakScriptHandle,
    __args: DirectHandle<Script>,
    __args_3: *mut Isolate,
) -> *mut WeakScriptHandle {
    construct_at_WeakScriptHandle_ee2a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_WeakScriptHandle_55e4(
    __location: *mut WeakScriptHandle,
    __args: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __Cr_construct_at_T_T_35_d9053::<WeakScriptHandle>(__location, WeakScriptHandle::new(__args))
}

#[inline]
pub unsafe fn __construct_at_NameMap_NameMap_ptr(
    __location: *mut AdaptiveMap<WireBytesRef>,
) -> *mut AdaptiveMap<WireBytesRef> {
    __Cr_construct_at_T_T_35_d9053::<AdaptiveMap<WireBytesRef>>(__location, AdaptiveMap::<WireBytesRef>::new())
}

#[inline]
pub unsafe fn __construct_at_NameMap_NameMap_NameMap_ptr(
    __location: *mut AdaptiveMap<WireBytesRef>,
    __args: *mut AdaptiveMap<WireBytesRef>,
) -> *mut AdaptiveMap<WireBytesRef> {
    construct_at_NameMap_NameMap_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CompilationEnv_9f84(
    __location: *mut CompilationEnv,
    __args: *mut CompilationEnv,
) -> *mut CompilationEnv {
    __Cr_construct_at_T_T_35_d9053::<CompilationEnv>(__location, CompilationEnv::new(__args))
}

#[inline]
pub unsafe fn __construct_at_e525(
    __location: *mut DebugInfoImpl_CachedDebuggingCode,
    __args: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    construct_at_5f12(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_Entry_ptr(
    __location: *mut DebugSideTable_Entry,
    __args: *mut DebugSideTable_Entry,
) -> *mut DebugSideTable_Entry {
    __Cr_construct_at_T_T_35_d9053::<DebugSideTable_Entry>(__location, DebugSideTable_Entry::new_Entry_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_Value_Value_ptr(
    __location: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __Cr_construct_at_T_T_35_d9053::<DebugSideTable_Entry_Value>(__location, DebugSideTable_Entry_Value::new())
}

#[inline]
pub unsafe fn __construct_at_5727(
    __location: *mut DeserializationUnit,
    __args: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    __Cr_construct_at_T_T_35_d9053::<DeserializationUnit>(
        __location,
        DeserializationUnit::new_DeserializationUnit_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_FreezeCacheState_d325(
    __location: *mut FreezeCacheState,
    __args: *mut LiftoffAssembler,
) -> *mut FreezeCacheState {
    __Cr_construct_at_T_T_35_d9053::<FreezeCacheState>(__location, FreezeCacheState::new(__args))
}

#[inline]
pub unsafe fn __construct_at_Line_b3cc(
    __location: *mut MultiLineStringBuilder_Line,
    __args: *const i8,
    __args_3: usize,
    __args_4: u32,
) -> *mut MultiLineStringBuilder_Line {
    __Cr_construct_at_T_T_35_d9053::<MultiLineStringBuilder_Line>(
        __location,
        MultiLineStringBuilder_Line::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_SectionBuffer_786e(
    __location: *mut StreamingDecoder_SectionBuffer,
    __args: u32,
    __args_3: u8,
    __args_4: usize,
    __args_5: base_Vector_d161b<u8>,
) -> *mut StreamingDecoder_SectionBuffer {
    __Cr_construct_at_T_T_35_d9053::<StreamingDecoder_SectionBuffer>(
        __location,
        StreamingDecoder_SectionBuffer::new(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_TypeDefinition_a0b3(__location: *mut TypeDefinition) -> *mut TypeDefinition {
    __Cr_construct_at_T_T_35_d9053::<TypeDefinition>(__location, TypeDefinition::new())
}

#[inline]
pub unsafe fn __construct_at_9127(
    __location: *mut UnpublishedWasmCode,
    __args: *mut unique_ptr_WasmCode,
    __args_3: *mut unique_ptr_AssumptionsJournal,
) -> *mut UnpublishedWasmCode {
    construct_at_50be(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6881(
    __location: *mut UnpublishedWasmCode,
    __args: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    __Cr_construct_at_T_T_35_d9053::<UnpublishedWasmCode>(__location, UnpublishedWasmCode::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ValueType_ValueType_ptr(__location: *mut ValueType) -> *mut ValueType {
    __Cr_construct_at_T_T_35_d9053::<ValueType>(__location, ValueType::new())
}

#[inline]
pub unsafe fn __construct_at_b4c9(
    __location: *mut WasmCompilationResult,
    __args: *mut WasmCompilationResult,
) -> *mut WasmCompilationResult {
    construct_at_fc6e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d785(
    __location: *mut WasmCompilationUnit,
    __args: i32,
    __args_3: ExecutionTier,
    __args_4: ForDebugging,
    __args_5: StrongAlias<ValidationFlagTag, bool>,
) -> *mut WasmCompilationUnit {
    __Cr_construct_at_T_T_35_d9053::<WasmCompilationUnit>(
        __location,
        WasmCompilationUnit::new(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_WasmDataSegment_3ed9(
    __location: *mut WasmDataSegment,
    __args: bool,
    __args_3: StrongAlias<SharedFlagTag, bool>,
    __args_4: u32,
    __args_5: ConstantExpression,
    __args_6: WireBytesRef,
) -> *mut WasmDataSegment {
    __Cr_construct_at_T_T_35_d9053::<WasmDataSegment>(
        __location,
        WasmDataSegment::new(__args, __args_3, __args_4, __args_5, __args_6),
    )
}

#[inline]
pub unsafe fn __construct_at_WasmFunction_WasmFunction_ptr(__location: *mut WasmFunction) -> *mut WasmFunction {
    __Cr_construct_at_T_T_35_d9053::<WasmFunction>(__location, WasmFunction::new())
}

#[inline]
pub unsafe fn __construct_at_WasmMemory_WasmMemory_ptr(__location: *mut WasmMemory) -> *mut WasmMemory {
    __Cr_construct_at_T_T_35_d9053::<WasmMemory>(__location, WasmMemory::new())
}

#[inline]
pub unsafe fn __construct_at_WasmModule_WasmModule_ptr(__location: *mut WasmModule) -> *mut WasmModule {
    construct_at_WasmModule_WasmModule_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_7270(__location: *mut WasmModuleCoverageData, __args: u32) -> *mut WasmModuleCoverageData {
    construct_at_135e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c511(
    __location: *mut WasmStringRefLiteral,
    __args: WireBytesRef,
) -> *mut WasmStringRefLiteral {
    __Cr_construct_at_T_T_35_d9053::<WasmStringRefLiteral>(__location, WasmStringRefLiteral::new(__args))
}

#[inline]
pub unsafe fn __construct_at_WasmTable_WasmTable_ptr(__location: *mut WasmTable) -> *mut WasmTable {
    __Cr_construct_at_T_T_35_d9053::<WasmTable>(__location, WasmTable::new())
}

#[inline]
pub unsafe fn __construct_at_WireBytesRef_WireBytesRef_ptr(__location: *mut WireBytesRef) -> *mut WireBytesRef {
    __Cr_construct_at_T_T_35_d9053::<WireBytesRef>(__location, WireBytesRef::new())
}

#[inline]
pub unsafe fn __construct_at_9ed0(
    __location: *mut BodyGen_GeneratorRecursionScope,
    __args: *mut BodyGen,
) -> *mut BodyGen_GeneratorRecursionScope {
    __Cr_construct_at_T_T_35_d9053::<BodyGen_GeneratorRecursionScope>(
        __location,
        BodyGen_GeneratorRecursionScope::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ExportData_8aea(__location: *mut ExportData, __args: *mut ExportData) -> *mut ExportData {
    construct_at_ExportData_ExportData_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2fd9(
    __location: *mut GarbageCollectionFullMainThreadIncrementalMark,
) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
    __Cr_construct_at_T_T_35_d9053::<GarbageCollectionFullMainThreadIncrementalMark>(
        __location,
        GarbageCollectionFullMainThreadIncrementalMark::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_9aff(
    __location: *mut GarbageCollectionFullMainThreadIncrementalSweep,
) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
    __Cr_construct_at_T_T_35_d9053::<GarbageCollectionFullMainThreadIncrementalSweep>(
        __location,
        GarbageCollectionFullMainThreadIncrementalSweep::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_7843(
    __location: *mut DefaultForegroundTaskRunner,
    __args: IdleTaskSupport,
    __args_3: Option<unsafe fn() -> f64>,
) -> *mut DefaultForegroundTaskRunner {
    construct_at_06ba(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_DelayedEntry_d2d4(
    __location: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __args: *mut DefaultForegroundTaskRunner_DelayedEntry,
) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
    __Cr_construct_at_T_T_35_d9053::<DefaultForegroundTaskRunner_DelayedEntry>(
        __location,
        DefaultForegroundTaskRunner_DelayedEntry::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_efac(
    __location: *mut DefaultJobState,
    __args: *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_68fe(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_673d(
    __location: *mut DefaultWorkerThreadsTaskRunner,
    __args: i32,
    __args_3: Option<unsafe fn() -> f64>,
    __args_4: Thread_Priority,
) -> *mut DefaultWorkerThreadsTaskRunner {
    construct_at_122e(__location, __args as u32, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_Segment_Segment_ptr(__location: *mut ErrorSupport_Segment) -> *mut ErrorSupport_Segment {
    __Cr_construct_at_T_T_35_d9053::<ErrorSupport_Segment>(__location, ErrorSupport_Segment::new())
}

#[inline]
pub unsafe fn __construct_at_EnvelopeEncoder_1f63(__location: *mut EnvelopeEncoder) -> *mut EnvelopeEncoder {
    __Cr_construct_at_T_T_35_d9053::<EnvelopeEncoder>(__location, EnvelopeEncoder::new())
}

#[inline]
pub unsafe fn __construct_at_State_Container_State_ptr(__location: *mut State, __args: Container) -> *mut State {
    __Cr_construct_at_T_T_35_d9053::<State>(__location, State::new(__args))
}

#[inline]
pub unsafe fn __construct_at_EntryMirror_87a2(
    __location: *mut EntryMirror,
    __args: *mut EntryMirror,
) -> *mut EntryMirror {
    __Cr_construct_at_T_T_35_d9053::<EntryMirror>(__location, EntryMirror::new(__args))
}

#[inline]
pub unsafe fn __construct_at_DisassemblyChunk_d370(__location: *mut DisassemblyChunk) -> *mut DisassemblyChunk {
    __Cr_construct_at_T_T_35_d9053::<DisassemblyChunk>(__location, DisassemblyChunk::new())
}

#[inline]
pub unsafe fn __construct_at_DisassemblyChunk_fc5f(
    __location: *mut DisassemblyChunk,
    __args: *mut DisassemblyChunk,
) -> *mut DisassemblyChunk {
    __Cr_construct_at_T_T_35_d9053::<DisassemblyChunk>(__location, DisassemblyChunk::new_DisassemblyChunk_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_InjectedScript_ad64(
    __location: *mut InjectedScript,
    __args: *mut InspectedContext,
    __args_3: i32,
) -> *mut InjectedScript {
    construct_at_InjectedScript_7561(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c8d7(
    __location: *mut InternalPropertyMirror,
    __args: *mut InternalPropertyMirror,
) -> *mut InternalPropertyMirror {
    construct_at_6a19(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_49ef(
    __location: *mut PrivatePropertyMirror,
    __args: *mut PrivatePropertyMirror,
) -> *mut PrivatePropertyMirror {
    construct_at_e645(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PropertyMirror_e04c(
    __location: *mut PropertyMirror,
    __args: *mut PropertyMirror,
) -> *mut PropertyMirror {
    construct_at_PropertyMirror_9165(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StackFrame_f1d2(
    __location: *mut StackFrame,
    __args: *mut String16,
    __args_3: i32,
    __args_4: *mut String16,
    __args_5: i32,
    __args_6: i32,
    __args_7: bool,
    __args_8: bool,
) -> *mut StackFrame {
    construct_at_StackFrame_StackFrame_ptr(
        __location, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[inline]
pub unsafe fn __construct_at_String16_d9ed(
    __location: *mut String16,
    __args: *const i8,
    __args_3: usize,
) -> *mut String16 {
    construct_at_String16_String16_ptr_String16_ptr_i8_ptr_usize_35(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_String16_4795(__location: *mut String16, __args: *const String16) -> *mut String16 {
    __Cr_construct_at_String16_String16_ptr_String16_ptr_String16_ref_35_59d73(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_String16_3572(__location: *mut String16, __args: *mut String16) -> *mut String16 {
    __Cr_construct_at_String16_String16_ptr_String16_ptr_String16_ref_35_59d73(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_String16_String16_ptr(__location: *mut String16) -> *mut String16 {
    construct_at_String16_String16_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_String16_String16_String16_ptr(
    __location: *mut String16,
    __args: *mut String16,
) -> *mut String16 {
    __Cr_construct_at_String16_String16_ptr_String16_ptr_String16_ref_35_e330b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CachedScript_5508(
    __location: *mut V8DebuggerAgentImpl_CachedScript,
    __args: *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut V8DebuggerAgentImpl_CachedScript {
    construct_at_CachedScript_CachedScript_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_10a4(
    __location: *mut V8DebuggerBarrier,
    __args: *mut V8InspectorClient,
    __args_3: i32,
) -> *mut V8DebuggerBarrier {
    construct_at_5788(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_AsyncCallbacks_19cd(
    __location: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
) -> *mut V8HeapProfilerAgentImpl_AsyncCallbacks {
    construct_at_AsyncCallbacks_1a59(__location)
}

#[inline]
pub unsafe fn __construct_at_775c(
    __location: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __args: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    construct_at_a5d9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_V8StackTraceId_26bb(__location: *mut V8StackTraceId) -> *mut V8StackTraceId {
    construct_at_V8StackTraceId_9c04(__location)
}

#[inline]
pub unsafe fn __construct_at_ContainerState_e429(
    __location: *mut ValueParserHandler_ContainerState,
    __args: *mut DictionaryValue,
) -> *mut ValueParserHandler_ContainerState {
    __Cr_construct_at_T_T_35_d9053::<ValueParserHandler_ContainerState>(
        __location,
        ValueParserHandler_ContainerState::new_DictionaryValue_ptr(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ContainerState_6179(
    __location: *mut ValueParserHandler_ContainerState,
    __args: *mut ListValue,
) -> *mut ValueParserHandler_ContainerState {
    __Cr_construct_at_T_T_35_d9053::<ValueParserHandler_ContainerState>(
        __location,
        ValueParserHandler_ContainerState::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Binary_Binary_Binary_ptr(__location: *mut Binary, __args: *mut Binary) -> *mut Binary {
    __Cr_construct_at_T_T_35_d9053::<Binary>(__location, Binary::protocol_new_Binary_ref_06a1f(__args))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_ScriptData(__loc: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData) {
    WasmEngine_LogOutstandingCodesForIsolate_ScriptData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_StackTraceDebugDetails(__loc: *mut StackTraceDebugDetails) {
    StackTraceDebugDetails::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PageStatistics(__loc: *mut HeapStatistics_PageStatistics) {
    HeapStatistics_PageStatistics::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SpaceStatistics(__loc: *mut HeapStatistics_SpaceStatistics) {
    HeapStatistics_SpaceStatistics::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SweptPageState(__loc: *mut SweepingState_SweptPageState) {
    SweepingState_SweptPageState::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SweepingState(__loc: *mut SweepingState) { SweepingState::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Local(__loc: *mut Worklist_Local<Tagged_HeapObject, 64>) {
    Worklist_Local::<Tagged_HeapObject, 64>::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Locale(__loc: *mut Locale) { ((**(__loc as *const *const Locale_vtable)).destroy)(__loc); }

#[inline]
pub unsafe fn __destroy_at_MeasureUnit(__loc: *mut MeasureUnit) {
    ((**(__loc as *const *const MeasureUnit_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_RelativeDateTimeFormatter(__loc: *mut RelativeDateTimeFormatter) {
    ((**(__loc as *const *const RelativeDateTimeFormatter_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_UnicodeString(__loc: *mut UnicodeString) {
    ((**(__loc as *const *const UnicodeString_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_LocalizedNumberFormatter(__loc: *mut LocalizedNumberFormatter) { number_dtor_cb80a(__loc); }

#[inline]
pub unsafe fn __destroy_at___state_i8(__loc: *mut __state_i8) { __state_i8::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b0a9(__loc: *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>) {
    pair::<i32, map_i32_V8InspectorSessionImpl_ptr>::__Cr_dtor_93b08(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_i32_set_Builtin(__loc: *mut pair<i32, set_i32>) {
    pair::<i32, set_i32>::__Cr_dtor_368e5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_7d96(__loc: *mut pair<i32, unique_ptr_b4f2>) {
    pair::<i32, unique_ptr_b4f2>::__Cr_dtor_6d5fb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a801(__loc: *mut pair<i32, unique_ptr_V8ConsoleMessageStorage>) {
    pair::<i32, unique_ptr_V8ConsoleMessageStorage>::__Cr_dtor_ff25d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_i32_unordered_set_i32(__loc: *mut pair<i32, unordered_set_i32>) {
    pair::<i32, unordered_set_i32>::__Cr_dtor_77d55(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_i32_ScriptData(__loc: *mut pair<i32, AllocationTracker_ScriptData>) {
    pair::<i32, AllocationTracker_ScriptData>::__Cr_dtor_adfcb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_i32_PerContextData(
    __loc: *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
) {
    pair::<i32, V8ConsoleMessageStorage_PerContextData>::__Cr_dtor_86f6d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f980(__loc: *mut pair<isize, unique_ptr_ProtocolPromiseHandler>) {
    pair::<isize, unique_ptr_ProtocolPromiseHandler>::__Cr_dtor_b109c(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_MeasureUnit(__loc: *mut pair_const_string_MeasureUnit) {
    pair_const_string_MeasureUnit::__Cr_dtor_926df(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c377(__loc: *mut pair_const_string_unique_ptr_Calendar) {
    pair_const_string_unique_ptr_Calendar::__Cr_dtor_6cda5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_79bb(__loc: *mut pair_const_string_d470) { pair_const_string_d470::__Cr_dtor_18611(__loc); }

#[inline]
pub unsafe fn __destroy_at_050b(__loc: *mut pair_const_string_efc8) { pair_const_string_efc8::__Cr_dtor_8bfc3(__loc); }

#[inline]
pub unsafe fn __destroy_at_18e4(__loc: *mut pair_const_string_vector_Flag_ptr) {
    pair_const_string_vector_Flag_ptr::__Cr_dtor_a10c5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_OrderedStats(__loc: *mut pair_const_string_OrderedStats) {
    pair_const_string_OrderedStats::__Cr_dtor_5e907(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_PhaseStats(__loc: *mut pair_const_string_PhaseStats) {
    pair_const_string_PhaseStats::__Cr_dtor_94d25(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f297(__loc: *mut pair<u32, vector_pair_u32_CallTargetVector>) {
    pair::<u32, vector_pair_u32_CallTargetVector>::__Cr_dtor_49c18(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1b5b(__loc: *mut pair<u32, vector_UniqueArray_i8>) {
    pair::<u32, vector_UniqueArray_i8>::__Cr_dtor_04885(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_u32_NameMap(__loc: *mut pair_const_u32_NameMap) {
    pair_const_u32_NameMap::__Cr_dtor_90bcd(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_u32_BranchHintMap(__loc: *mut pair<u32, BranchHintMap>) {
    pair::<u32, BranchHintMap>::__Cr_dtor_4772e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f441(__loc: *mut pair<u32, FunctionTypeFeedback>) {
    pair::<u32, FunctionTypeFeedback>::__Cr_dtor_99b75(__loc);
}

#[inline]
pub unsafe fn __destroy_at_96d2(__loc: *mut pair<usize, unique_ptr_i8_array>) {
    pair::<usize, unique_ptr_i8_array>::__Cr_dtor_cea6d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_5a33(__loc: *mut pair<usize, unique_ptr_AllocationNode>) {
    pair::<usize, unique_ptr_AllocationNode>::__Cr_dtor_91e44(__loc);
}

#[inline]
pub unsafe fn __destroy_at_43cf(__loc: *mut pair<usize, unique_ptr_WasmCode>) {
    pair::<usize, unique_ptr_WasmCode>::__Cr_dtor_78bf5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f45b(__loc: *mut pair<Builtin, unordered_map_i32_set_Builtin>) {
    pair::<Builtin, unordered_map_i32_set_Builtin>::__Cr_dtor_baa04(__loc);
}

#[inline]
pub unsafe fn __destroy_at_47d7(__loc: *mut pair<Builtin, CallProbabilities>) {
    pair::<Builtin, CallProbabilities>::__Cr_dtor_bc29a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a379(__loc: *mut pair<InstanceType, unordered_map_string_i32>) {
    pair::<InstanceType, unordered_map_string_i32>::__Cr_dtor_bec62(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ca13(__loc: *mut pair_0cf4) { pair_0cf4::__Cr_dtor_16dee(__loc); }

#[inline]
pub unsafe fn __destroy_at_62f5(__loc: *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>) {
    pair::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>::__Cr_dtor_1107d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_bdc1(__loc: *mut pair<Bytecode, unique_ptr_BytecodeSequenceNode>) {
    pair::<Bytecode, unique_ptr_BytecodeSequenceNode>::__Cr_dtor_5df55(__loc);
}

#[inline]
pub unsafe fn __destroy_at_51af(__loc: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>) {
    pair::<NativeModuleCache_Key, optional_weak_ptr_NativeModule>::__Cr_dtor_b9a03(__loc);
}

#[inline]
pub unsafe fn __destroy_at_bd1f(__loc: *mut pair<*const WasmCode, unique_ptr_DebugSideTable>) {
    pair::<*const WasmCode, unique_ptr_DebugSideTable>::__Cr_dtor_300e5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_bde3(__loc: *mut pair_3afd) { pair_3afd::__Cr_dtor_607d5(__loc); }

#[inline]
pub unsafe fn __destroy_at_aae8(__loc: *mut pair_const_String16_041c) {
    pair_const_String16_041c::__Cr_dtor_3809a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_4f46(__loc: *mut pair<String16, unique_ptr_Global_Script>) {
    pair::<String16, unique_ptr_Global_Script>::__Cr_dtor_d49b6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d669(__loc: *mut pair<String16, unique_ptr_DisassemblyCollectorImpl>) {
    pair::<String16, unique_ptr_DisassemblyCollectorImpl>::__Cr_dtor_1726f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2ecc(__loc: *mut pair<String16, unique_ptr_Location>) {
    pair::<String16, unique_ptr_Location>::__Cr_dtor_c3c18(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6d2f(__loc: *mut pair<String16, unique_ptr_Value>) {
    pair::<String16, unique_ptr_Value>::__Cr_dtor_62613(__loc);
}

#[inline]
pub unsafe fn __destroy_at_848a(__loc: *mut pair<String16, unordered_set_i32>) {
    pair::<String16, unordered_set_i32>::__Cr_dtor_f57a4(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1820(__loc: *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>) {
    pair::<String16, V8DebuggerAgentImpl_BreakpointInfo>::__Cr_dtor_ab9fb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_4db4(__loc: *mut pair<String16, *mut PropertyPreview>) {
    pair::<String16, *mut PropertyPreview>::__Cr_dtor_eb9e7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_82cd(__loc: *mut pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>) {
    pair::<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>::__Cr_dtor_430a1(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c124(__loc: *mut pair_9527) { pair_9527::__Cr_dtor_d5517(__loc); }

#[inline]
pub unsafe fn __destroy_at_d435(__loc: *mut pair_shared_ptr_NativeModule_bool) {
    pair_shared_ptr_NativeModule_bool::__Cr_dtor_4a1c0(__loc);
}

#[inline]
pub unsafe fn __destroy_at_871a(__loc: *mut pair_span_const_u8_f2cd) {
    pair_span_const_u8_f2cd::__Cr_dtor_b453d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_Global_Context_const_i8_ptr(__loc: *mut pair_Global_Context_const_i8_ptr) {
    pair_Global_Context_const_i8_ptr::__Cr_dtor_75c6f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c49e(__loc: *mut pair<*mut BasePage, unique_ptr_4834>) {
    pair::<*mut BasePage, unique_ptr_4834>::__Cr_dtor_ae020(__loc);
}

#[inline]
pub unsafe fn __destroy_at_38de(__loc: *mut pair<*mut Isolate, unique_ptr_IsolateInfo>) {
    pair::<*mut Isolate, unique_ptr_IsolateInfo>::__Cr_dtor_3a9d7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_bad6(__loc: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>) {
    pair::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>::__Cr_dtor_81b75(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1dc4(__loc: *mut pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>) {
    pair::<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>::__Cr_dtor_3bd40(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d5e1(__loc: *mut pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>) {
    pair::<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>::__Cr_dtor_3e543(__loc);
}

#[inline]
pub unsafe fn __destroy_at_afa1(__loc: *mut pair<*mut NativeModule, unique_ptr_NativeModuleInfo>) {
    pair::<*mut NativeModule, unique_ptr_NativeModuleInfo>::__Cr_dtor_a9869(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d159(__loc: *mut pair<*mut NativeModule, vector_WeakScriptHandle>) {
    pair::<*mut NativeModule, vector_WeakScriptHandle>::__Cr_dtor_249dc(__loc);
}

#[inline]
pub unsafe fn __destroy_at_9ce1(__loc: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>) {
    pair::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>::__Cr_dtor_bba22(__loc);
}

#[inline]
pub unsafe fn __destroy_at_642b(__loc: *mut pair<String16, unique_ptr_DictionaryValue>) {
    pair::<String16, unique_ptr_DictionaryValue>::__Cr_dtor_b5848(__loc);
}

#[inline]
pub unsafe fn __destroy_at_thread(__loc: *mut thread) { __Cr_dtor_c8e9a(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CustomSpaceBase(__loc: *mut unique_ptr_CustomSpaceBase) {
    unique_ptr_CustomSpaceBase::__Cr_dtor_aa248(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_BaseSpace(__loc: *mut unique_ptr_BaseSpace) {
    unique_ptr_BaseSpace::__Cr_dtor_f4c7a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Node(__loc: *mut unique_ptr_Node) { unique_ptr_Node::__Cr_dtor_af978(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_IdleTask(__loc: *mut unique_ptr_IdleTask) {
    unique_ptr_IdleTask::__Cr_dtor_29736(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Task(__loc: *mut __Cr_unique_ptr_Task_abff1) {
    __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ParallelItem(__loc: *mut unique_ptr_ParallelItem) {
    unique_ptr_ParallelItem::__Cr_dtor_c67f6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_TaskState(__loc: *mut unique_ptr_TaskState) {
    unique_ptr_TaskState::__Cr_dtor_e158d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CpuProfile(__loc: *mut unique_ptr_CpuProfile) {
    unique_ptr_CpuProfile::__Cr_dtor_d4b3b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Evacuator(__loc: *mut unique_ptr_Evacuator) {
    unique_ptr_Evacuator::__Cr_dtor_c6134(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_HeapSnapshot(__loc: *mut unique_ptr_HeapSnapshot) {
    unique_ptr_HeapSnapshot::__Cr_dtor_a6faa(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Scavenger(__loc: *mut unique_ptr_Scavenger) {
    unique_ptr_Scavenger::__Cr_dtor_0a329(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_BlockVector(__loc: *mut unique_ptr_BlockVector) {
    unique_ptr_BlockVector::__Cr_dtor_1496a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_76c1(__loc: *mut unique_ptr_TurbofanCompilationJob) {
    unique_ptr_TurbofanCompilationJob::__Cr_dtor_7f5f4(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_UpdatingItem(__loc: *mut unique_ptr_UpdatingItem) {
    unique_ptr_UpdatingItem::__Cr_dtor_0f6c4(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_DelayedEventBase(__loc: *mut unique_ptr_DelayedEventBase) {
    unique_ptr_DelayedEventBase::__Cr_dtor_edc54(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_QueueImpl(__loc: *mut unique_ptr_QueueImpl) {
    unique_ptr_QueueImpl::__Cr_dtor_bee96(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_AsyncCompileJob(__loc: *mut unique_ptr_AsyncCompileJob) {
    unique_ptr_AsyncCompileJob::__Cr_dtor_da1c8(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c9fe(__loc: *mut unique_ptr_CompilationEventCallback) {
    unique_ptr_CompilationEventCallback::__Cr_dtor_b613d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_StackMemory(__loc: *mut unique_ptr_StackMemory) {
    unique_ptr_StackMemory::__Cr_dtor_4fa9a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_WasmCode(__loc: *mut unique_ptr_WasmCode) {
    unique_ptr_WasmCode::__Cr_dtor_3f796(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_WorkerThread(__loc: *mut unique_ptr_WorkerThread) {
    unique_ptr_WorkerThread::__Cr_dtor_88923(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_TraceBufferChunk(__loc: *mut unique_ptr_TraceBufferChunk) {
    unique_ptr_TraceBufferChunk::__Cr_dtor_8a8a6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_V8ConsoleMessage(__loc: *mut unique_ptr_V8ConsoleMessage) {
    unique_ptr_V8ConsoleMessage::__Cr_dtor_f7123(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_V8DebuggerScript(__loc: *mut unique_ptr_V8DebuggerScript) {
    unique_ptr_V8DebuggerScript::__Cr_dtor_d4bac(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Inspectable(__loc: *mut __Cr_unique_ptr_Inspectable_231ba) {
    __Cr_unique_ptr_Inspectable_231ba::__Cr_dtor_00b35(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_d86dd(
    __loc: *mut __Cr_unique_ptr_SearchMatch_25ae3,
) {
    __Cr_unique_ptr_SearchMatch_25ae3::__Cr_dtor_8214c(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_BreakLocation(__loc: *mut unique_ptr_BreakLocation) {
    unique_ptr_BreakLocation::__Cr_dtor_aba4b(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_0b86a(
    __loc: *mut __Cr_unique_ptr_CallFrame_bd9ae,
) {
    __Cr_unique_ptr_CallFrame_bd9ae::__Cr_dtor_e0c26(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_DebugSymbols(__loc: *mut unique_ptr_DebugSymbols) {
    unique_ptr_DebugSymbols::__Cr_dtor_0847f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Location(__loc: *mut unique_ptr_Location) {
    unique_ptr_Location::__Cr_dtor_f66eb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_LocationRange(__loc: *mut unique_ptr_LocationRange) {
    unique_ptr_LocationRange::__Cr_dtor_75205(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ResolvedBreakpoint(__loc: *mut unique_ptr_ResolvedBreakpoint) {
    unique_ptr_ResolvedBreakpoint::__Cr_dtor_9c7f9(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Scope(__loc: *mut unique_ptr_Scope) { unique_ptr_Scope::__Cr_dtor_7bd57(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ScriptPosition(__loc: *mut unique_ptr_ScriptPosition) {
    unique_ptr_ScriptPosition::__Cr_dtor_6f0c1(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_47e41(
    __loc: *mut __Cr_unique_ptr_SearchMatch_f5056,
) {
    __Cr_unique_ptr_SearchMatch_f5056::__Cr_dtor_55797(__loc);
}

#[inline]
pub unsafe fn __destroy_at_7fda(__loc: *mut unique_ptr_CollectGarbageCallback) {
    unique_ptr_CollectGarbageCallback::__Cr_dtor_206e7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_0c64(__loc: *mut unique_ptr_SamplingHeapProfileNode) {
    unique_ptr_SamplingHeapProfileNode::__Cr_dtor_d2565(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2b09(__loc: *mut unique_ptr_SamplingHeapProfileSample) {
    unique_ptr_SamplingHeapProfileSample::__Cr_dtor_00462(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CoverageRange(__loc: *mut unique_ptr_CoverageRange) {
    unique_ptr_CoverageRange::__Cr_dtor_bd60a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_FunctionCoverage(__loc: *mut unique_ptr_FunctionCoverage) {
    unique_ptr_FunctionCoverage::__Cr_dtor_ebb7b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_PositionTickInfo(__loc: *mut unique_ptr_PositionTickInfo) {
    unique_ptr_PositionTickInfo::__Cr_dtor_a7a8e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ProfileNode(__loc: *mut unique_ptr_ProfileNode) {
    unique_ptr_ProfileNode::__Cr_dtor_a7a1a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ScriptCoverage(__loc: *mut unique_ptr_ScriptCoverage) {
    unique_ptr_ScriptCoverage::__Cr_dtor_4c9bf(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CallArgument(__loc: *mut unique_ptr_CallArgument) {
    unique_ptr_CallArgument::__Cr_dtor_b012c(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_1d30d(
    __loc: *mut __Cr_unique_ptr_CallFrame_2b440,
) {
    __Cr_unique_ptr_CallFrame_2b440::__Cr_dtor_de40d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_EntryPreview(__loc: *mut unique_ptr_EntryPreview) {
    unique_ptr_EntryPreview::__Cr_dtor_a399a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a8b3(__loc: *mut unique_ptr_InternalPropertyDescriptor) {
    unique_ptr_InternalPropertyDescriptor::__Cr_dtor_7ee61(__loc);
}

#[inline]
pub unsafe fn __destroy_at_7448(__loc: *mut unique_ptr_PrivatePropertyDescriptor) {
    unique_ptr_PrivatePropertyDescriptor::__Cr_dtor_7cc39(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_PropertyDescriptor(__loc: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65) {
    __Cr_unique_ptr_PropertyDescriptor_dfb65::__Cr_dtor_c4f12(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_PropertyPreview(__loc: *mut unique_ptr_PropertyPreview) {
    unique_ptr_PropertyPreview::__Cr_dtor_1e2b3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_RemoteObject(__loc: *mut __Cr_unique_ptr_RemoteObject_46b3c) {
    __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_5a8be(
    __loc: *mut __Cr_unique_ptr_Domain_c2cac,
) {
    __Cr_unique_ptr_Domain_c2cac::__Cr_dtor_ad01e(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_c70e1(
    __loc: *mut __Cr_unique_ptr_Domain_886c1,
) {
    __Cr_unique_ptr_Domain_886c1::__Cr_dtor_71474(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Value(__loc: *mut unique_ptr_Value) { unique_ptr_Value::__Cr_dtor_4d067(__loc); }

#[inline]
pub unsafe fn __destroy_at_8f69(__loc: *mut unordered_map_9342) { unordered_map_9342::__Cr_dtor_0fbf7(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Part(__loc: *mut vector_Part) { vector_Part::__Cr_dtor_dfaf5(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Chunk(__loc: *mut __Cr_vector_Chunk_c13ac) {
    __Cr_vector_Chunk_c13ac::__Cr_dtor_37d6d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_DeserializationUnit(__loc: *mut vector_DeserializationUnit) {
    vector_DeserializationUnit::__Cr_dtor_82f18(__loc);
}

#[inline]
pub unsafe fn __destroy_at_weak_ptr_NativeModule(__loc: *mut weak_ptr<NativeModule>) {
    weak_ptr::<NativeModule>::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Node(__loc: *mut AllocationProfile_Node) { AllocationProfile_Node::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CompiledWasmModule(__loc: *mut CompiledWasmModule) { CompiledWasmModule::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CpuProfileDeoptInfo(__loc: *mut CpuProfileDeoptInfo) { CpuProfileDeoptInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Resolver(__loc: *mut WasmModuleCompilation_Impl_Resolver) {
    WasmModuleCompilation_Impl_Resolver::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_WasmStreaming(__loc: *mut WasmStreaming) { WasmStreaming::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SmallVector_OpIndex_2(__loc: *mut base_SmallVector_fb147<OpIndex, 2>) {
    <base_SmallVector_fb147<OpIndex, 2>>::base_dtor_3888b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_UniqueArray_i8(__loc: *mut UniqueArray<i8>) { <UniqueArray<i8>>::base_dtor_4cf7b(__loc); }

#[inline]
pub unsafe fn __destroy_at_UniqueArray_const_u8(__loc: *mut UniqueArray<u8, *const u8>) {
    UniqueArray::<u8, *const u8>::base_dtor_e54b7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_AsyncCompilationResolver(__loc: *mut AsyncCompilationResolver) {
    ((**(__loc as *const *const AsyncCompilationResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c5ca(__loc: *mut AsyncInstantiateCompileResultResolver) {
    ((**(__loc as *const *const AsyncInstantiateCompileResultResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CodeCacheForTesting(__loc: *mut CodeCacheForTesting) { CodeCacheForTesting::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DefaultInSandboxAllocator(__loc: *mut DefaultInSandboxAllocator) {
    DefaultInSandboxAllocator::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Part(__loc: *mut Part) { Part::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_PatternData(__loc: *mut PatternData) {
    ((**(__loc as *const *const PatternData_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PatternItem(__loc: *mut PatternItem) {
    ((**(__loc as *const *const PatternItem_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PatternMap(__loc: *mut PatternMap) {
    ((**(__loc as *const *const PatternMap_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CodeCommentEntry(__loc: *mut CodeCommentEntry) { CodeCommentEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ContextWorklistPair(__loc: *mut ContextWorklistPair) { ContextWorklistPair::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Counters(__loc: *mut Counters) { Counters::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CoverageFunction(__loc: *mut CoverageFunction) { CoverageFunction::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CoverageScript(__loc: *mut CoverageScript) { CoverageScript::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ContextChainElement(__loc: *mut DebugEvaluate_ContextBuilder_ContextChainElement) {
    DebugEvaluate_ContextBuilder_ContextChainElement::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DeferredFinalizationJobData(__loc: *mut DeferredFinalizationJobData) {
    DeferredFinalizationJobData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FrameSummary(__loc: *mut FrameSummary) { FrameSummary::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_IcuBreakIteratorWithText(__loc: *mut IcuBreakIteratorWithText) {
    IcuBreakIteratorWithText::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Request(__loc: *mut MemoryMeasurement_Request) { MemoryMeasurement_Request::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_PooledVirtualMemory(__loc: *mut MemoryPool_PooledVirtualMemory) {
    MemoryPool_PooledVirtualMemory::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_OperationsBarrier(__loc: *mut OperationsBarrier) { OperationsBarrier::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_PerClientSafepointData(__loc: *mut PerClientSafepointData) {
    PerClientSafepointData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PooledPage(__loc: *mut PooledPage) { PooledPage::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TranslatedFrame(__loc: *mut TranslatedFrame) { TranslatedFrame::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Chunk(__loc: *mut Utf8ExternalStreamingStream_Chunk) {
    Utf8ExternalStreamingStream_Chunk::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_VirtualMemory(__loc: *mut VirtualMemory) { VirtualMemory::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_WasmDispatchTableData(__loc: *mut WasmDispatchTableData) {
    WasmDispatchTableData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_LoopUsedNodes(__loc: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes) {
    LiveRangeAndNextUseProcessor_LoopUsedNodes::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Recorder(__loc: *mut Recorder) { Recorder::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_EntryBuilder(__loc: *mut DebugSideTableBuilder_EntryBuilder) {
    DebugSideTableBuilder_EntryBuilder::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_NativeModuleWireBytesStorage(__loc: *mut NativeModuleWireBytesStorage) {
    NativeModuleWireBytesStorage::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_WeakScriptHandle(__loc: *mut WeakScriptHandle) { WeakScriptHandle::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_NameMap(__loc: *mut AdaptiveMap<WireBytesRef>) {
    AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CachedDebuggingCode(__loc: *mut DebugInfoImpl_CachedDebuggingCode) {
    DebugInfoImpl_CachedDebuggingCode::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Entry(__loc: *mut DebugSideTable_Entry) { DebugSideTable_Entry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DeserializationUnit(__loc: *mut DeserializationUnit) { DeserializationUnit::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SectionBuffer(__loc: *mut StreamingDecoder_SectionBuffer) {
    ((**(__loc as *const *const StreamingDecoder_SectionBuffer_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_UnpublishedWasmCode(__loc: *mut UnpublishedWasmCode) { UnpublishedWasmCode::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_WasmCompilationResult(__loc: *mut WasmCompilationResult) {
    WasmCompilationResult::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_WasmModule(__loc: *mut WasmModule) { WasmModule::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_WasmModuleCoverageData(__loc: *mut WasmModuleCoverageData) {
    WasmModuleCoverageData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_WasmWrapperHandle(__loc: *mut WasmWrapperHandle) { WasmWrapperHandle::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ExportData(__loc: *mut ExportData) { ExportData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DelayedEntry(__loc: *mut DefaultForegroundTaskRunner_DelayedEntry) {
    DefaultForegroundTaskRunner_DelayedEntry::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DefaultForegroundTaskRunner(__loc: *mut DefaultForegroundTaskRunner) {
    ((**(__loc as *const *const DefaultForegroundTaskRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DefaultJobState(__loc: *mut DefaultJobState) {
    ((**(__loc as *const *const DefaultJobState_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DefaultWorkerThreadsTaskRunner(__loc: *mut DefaultWorkerThreadsTaskRunner) {
    ((**(__loc as *const *const DefaultWorkerThreadsTaskRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_EntryMirror(__loc: *mut EntryMirror) { EntryMirror::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DisassemblyChunk(__loc: *mut DisassemblyChunk) { DisassemblyChunk::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_InjectedScript(__loc: *mut InjectedScript) { InjectedScript::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_InternalPropertyMirror(__loc: *mut InternalPropertyMirror) {
    InternalPropertyMirror::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PrivatePropertyMirror(__loc: *mut PrivatePropertyMirror) {
    PrivatePropertyMirror::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PropertyMirror(__loc: *mut PropertyMirror) { PropertyMirror::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_StackFrame(__loc: *mut StackFrame) { StackFrame::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_String16(__loc: *mut String16) { String16::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CachedScript(__loc: *mut V8DebuggerAgentImpl_CachedScript) {
    V8DebuggerAgentImpl_CachedScript::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_V8DebuggerBarrier(__loc: *mut V8DebuggerBarrier) { V8DebuggerBarrier::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_AsyncCallbacks(__loc: *mut V8HeapProfilerAgentImpl_AsyncCallbacks) {
    V8HeapProfilerAgentImpl_AsyncCallbacks::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ProfileDescriptor(__loc: *mut V8ProfilerAgentImpl_ProfileDescriptor) {
    V8ProfilerAgentImpl_ProfileDescriptor::dtor(__loc);
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::{
    LocalUnchecked_Array, LocalUnchecked_Context, LocalUnchecked_Message, LocalUnchecked_Module, LocalUnchecked_Name,
    LocalUnchecked_Object, LocalUnchecked_Value, Local_Value, MaybeLocal_Value,
};
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object, Global_String_, v8_Global_Script_12db9};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_pair_string_string_ptr, __wrap_iter_const_string_ptr,
    __wrap_iter_i8_ptr, __wrap_iter_pair_string_string_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr,
};
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __Cr_shared_ptr_BackingStore_e6e27, shared_ptr_AsyncStackTrace,
    shared_ptr_Global_Value, shared_ptr_NativeModule, shared_ptr_SectionBuffer, shared_ptr_StackFrame,
    shared_ptr_V8DebuggerScript, weak_ptr_NativeModule,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::regex::__state_i8;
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
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::vector::Vector_const_i8;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55,
    __Cr___to_address_CallbackData_CallbackData_ptr_141_06675,
    __Cr___to_address_CallbackData_CallbackData_ptr_141_72738, __Cr___to_address_Entry_Entry_ptr_141_3e5c4,
    __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc, __Cr___to_address_Value_Value_ptr_141_8056b,
    __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7,
    __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c,
    __Cr___to_address_const_Kind_Kind_ptr_141_2ac3f, __Cr___to_address_const_Kind_Kind_ptr_141_f246f,
    __Cr___to_address_const_Value_Value_ptr_141_596dc,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_13fc1,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_413bc,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_77e8c,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_81c4b,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_c2fa6,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_de40b,
    __Cr___to_address_const_u16_u16_ptr_141_a1ae0, __Cr___to_address_i8_i8_ptr_141_45058,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382,
    __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd, __to_address_0238,
    __to_address_0892, __to_address_16f2, __to_address_1ae0, __to_address_276a, __to_address_3615, __to_address_58d2,
    __to_address_7d77, __to_address_9a5c, __to_address_AddressRegion, __to_address_AllocationObserverCounter,
    __to_address_AllocationObserver_ptr, __to_address_BasePage_ptr, __to_address_BuiltinDensitySlot,
    __to_address_CachedDebuggingCode, __to_address_CaseInfo, __to_address_Cluster_ptr, __to_address_CodeCommentEntry,
    __to_address_CoverageBlock, __to_address_HeapBase_ptr, __to_address_HeapObjectAllocationTracker_ptr,
    __to_address_HeapSnapshotTask_ptr, __to_address_Isolate_ptr, __to_address_Job_ptr, __to_address_JumpTableInfoEntry,
    __to_address_LargePage_ptr, __to_address_LiftoffVarState, __to_address_LogEventListener_ptr,
    __to_address_MeasureUnit, __to_address_MemoryRange, __to_address_MoveListener_ptr, __to_address_MutablePage_ptr,
    __to_address_NewCompiledDataForCachedSfi, __to_address_NumberFormatSpan, __to_address_ObjectData,
    __to_address_PooledPage, __to_address_PooledVirtualMemory, __to_address_Sampler_ptr,
    __to_address_SharedFunctionInfoAndCount, __to_address_SpillSlotInfo, __to_address_String16,
    __to_address_SweepingState, __to_address_Tagged_HeapObject, __to_address_WasmCode_ptr,
    __to_address_WasmCompilationUnit, __to_address_WasmExport, __to_address_WeakScriptHandle, __to_address_Zone_ptr,
    __to_address_b1ba, __to_address_cbe7, __to_address_const_BasePage_ptr, __to_address_const_BytecodeArgumentCheck,
    __to_address_const_CompilationDependency_ptr, __to_address_const_ContextWorklistPair, __to_address_const_Entry,
    __to_address_const_Entry_ptr, __to_address_const_ExternalPointerTag, __to_address_const_ValueNode_ptr,
    __to_address_const_WasmMemory, __to_address_const_i32, __to_address_const_shared_ptr_StackFrame,
    __to_address_const_string, __to_address_const_string_view, __to_address_const_u32, __to_address_const_u8,
    __to_address_const_usize, __to_address_f272, __to_address_f32, __to_address_f35d, __to_address_f64,
    __to_address_fn, __to_address_i32, __to_address_pair_i32_usize, __to_address_pair_span_const_u8_span_const_u8,
    __to_address_pair_usize_NormalPage_ptr, __to_address_pair_usize_u32, __to_address_pair_usize_usize,
    __to_address_string, __to_address_u32, __to_address_u8, __to_address_unique_ptr_CpuProfile,
    __to_address_unique_ptr_HeapSnapshot, __to_address_unique_ptr_WasmCode,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback, unique_ptr_CompilationEventCallback,
    unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_DebugSymbols, unique_ptr_EntryPreview,
    unique_ptr_Evacuator, unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot, unique_ptr_Inspectable,
    unique_ptr_InternalPropertyDescriptor, unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_Node,
    unique_ptr_ParallelItem, unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem, unique_ptr_V8DebuggerScript, unique_ptr_Value,
    unique_ptr_WasmCode, unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_41d9, pair_9527,
    pair_ArchInstResource_i8, pair_Builtin_JSEntryStub_ptr, pair_DirectHandle_String__f64_ptr,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa, pair_MutablePage_ptr_usize,
    pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr, pair_String16_5977,
    pair_VariableProxy_ptr_i32, pair_Variable_ptr_Variable_ptr, pair_a11d, pair_b633, pair_const_i8_ptr_i32,
    pair_const_void_ptr_const_void_ptr, pair_i32_Label_ptr, pair_i32_String16, pair_i32_ValueNode_ptr, pair_i32_usize,
    pair_i8_i8, pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
    pair_string_f64, pair_u32_CallTargetVector, pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8,
    pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_Part, vector_ValueType, vector_u8};
use crate::src::copies::lib::map::{__map_const_iterator_2e1c, __map_const_iterator_c9b9};
use crate::src::copies::lib::span::span_const_i8;
use crate::src::copies::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b,
    tuple_u32_u32_u32,
};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::WasmScript_DebugSymbols;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::TranslatedState_ObjectPosition;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard_InterruptLevel;
use crate::src::flags::flags::FlagMetadata;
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
    DirectHandleUnchecked_WasmModuleObject, DirectHandle_Map, DirectHandle_Name, Handle_3ca6, Handle_BytecodeArray,
    Handle_Code, Handle_HeapObject, Handle_JSFunction, Handle_JSObject, Handle_JSTypedArray, Handle_NativeContext,
    Handle_PrototypeInfo, Handle_ScopeInfo, Handle_Script, Handle_SharedFunctionInfo,
};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
use crate::src::heap::concurrent_marking::MemoryChunkLiveBytesMap_Entry;
use crate::src::heap::cppgc_internal::free_list::{FreeList_Block, FreeList_Entry};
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
use crate::src::heap::heap::HeapObjectAllocationTracker;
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
use crate::src::ic::stub_cache::StubCache;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range_Iterator__StackEntry;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::js_locale::{OptionData, ValueAndType};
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
    EmbedderGraphImpl_Edge, EntrySourceLocation, HeapGraphEdge, HeapObjectsMap_EntryInfo, HeapObjectsMap_TimeInterval,
    SourceScopeInfo, SourceScopeUse,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, Position, ProfileNode, SourcePositionTable_SourcePositionTuple,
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
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    NameMap, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport, WasmMemory,
    WasmStringRefLiteral, WasmTable, WasmTag,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Entry_ptr_f5c0d {
    pub __i_: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Entry_ptr_8e023 {
    pub __i_: *mut FastIterateArray_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Entry_ptr_40c1e {
    pub __i_: *mut SwissNameDictionary_Rehash_Isolate_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LoopHeader_ptr {
    pub __i_: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StackTraceDebugDetails_ptr {
    pub __i_: *mut StackTraceDebugDetails,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_i8_ptr_ptr_4b6f7 {
    pub __i_: *mut *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_u16_ptr_ef728 {
    pub __i_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_i8_ptr_ptr_b91bf {
    pub __i_: *mut *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i8_ptr_ptr {
    pub __i_: *const *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_u16_ptr_b5047 {
    pub __i_: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0ecf {
    pub __i_: *const BasicPersistent_MicrotaskQueue_1c92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapObjectHeader_ptr_ptr {
    pub __i_: *mut *const HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    pub __i_: *const *const HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PreFinalizer_ptr {
    pub __i_: *const PreFinalizer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_f64_ptr {
    pub __i_: *const f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_f32_ptr {
    pub __i_: *const f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Locale_ptr {
    pub __i_: *const Locale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i32_ptr {
    pub __i_: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7d33 {
    pub __i_: *const pair_b633,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_56e2 {
    pub __i_: *const pair_const_void_ptr_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_i32_i32_ptr {
    pub __i_: *const pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_i32_usize_ptr {
    pub __i_: *const pair_i32_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6549 {
    pub __i_: *const pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bf30 {
    pub __i_: *const pair_span_const_u8_f2cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5547 {
    pub __i_: *const __Cr_pair_span_const_u8_member_5423f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1158 {
    pub __i_: *const __Cr_pair_span_const_u8_member_1a949,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7cd1 {
    pub __i_: *const __Cr_pair_span_const_u8_member_f376f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_90f4 {
    pub __i_: *const __Cr_pair_span_const_u8_member_220ec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_93dc {
    pub __i_: *const __Cr_pair_span_const_u8_member_1bc98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9fa1 {
    pub __i_: *const __Cr_pair_span_const_u8_member_022b3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_u32_u8_ptr {
    pub __i_: *const pair_u32_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_u32_u32_ptr {
    pub __i_: *const pair_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_171c {
    pub __i_: *const pair_u32_WellKnownImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402 {
    pub __i_: *const __Cr_pair_fn_void_ptr_0232b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2f3a {
    pub __i_: *const pair_JSDispatchHandle_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b8d3 {
    pub __i_: *const pair_Literal_ptr_f5fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3c88 {
    pub __i_: *const pair_Literal_ptr_7e99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55 {
    pub __i_: *const __Cr_pair_fn_void_ptr_b2c61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f {
    pub __i_: *const __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_shared_ptr_StackFrame_ptr {
    pub __i_: *const shared_ptr_StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1b8f {
    pub __i_: *const shared_ptr_V8DebuggerScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_string_view_ptr {
    pub __i_: *const string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_22d8 {
    pub __i_: *const tuple_const_i8_ptr_601b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2a72 {
    pub __i_: *const tuple_const_i8_ptr_0dbc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9b81 {
    pub __i_: *const unique_ptr_array_PersistentNode_256,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Node_ptr {
    pub __i_: *const unique_ptr_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Task_ptr {
    pub __i_: *const __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_CpuProfile_ptr {
    pub __i_: *const unique_ptr_CpuProfile,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9143 {
    pub __i_: *const unique_ptr_HeapSnapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_QueueImpl_ptr {
    pub __i_: *const unique_ptr_QueueImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_43c2 {
    pub __i_: *const unique_ptr_CompilationEventCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Inspectable_ptr {
    pub __i_: *const unique_ptr_Inspectable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ab39 {
    pub __i_: *const unique_ptr_BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_unique_ptr_CallFrame_ptr_c3911 {
    pub __i_: *const __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_968f {
    pub __i_: *const unique_ptr_DebugSymbols,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Location_ptr {
    pub __i_: *const unique_ptr_Location,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ca64 {
    pub __i_: *const unique_ptr_ResolvedBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Scope_ptr {
    pub __i_: *const unique_ptr_Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_SearchMatch_ptr {
    pub __i_: *const __Cr_unique_ptr_SearchMatch_f5056,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3e44 {
    pub __i_: *const unique_ptr_SamplingHeapProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bab4 {
    pub __i_: *const unique_ptr_SamplingHeapProfileSample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_29e1 {
    pub __i_: *const unique_ptr_CoverageRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e59b {
    pub __i_: *const unique_ptr_FunctionCoverage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5b51 {
    pub __i_: *const unique_ptr_PositionTickInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_ProfileNode_ptr {
    pub __i_: *const unique_ptr_ProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9944 {
    pub __i_: *const unique_ptr_ScriptCoverage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_unique_ptr_CallFrame_ptr_71b30 {
    pub __i_: *const __Cr_unique_ptr_CallFrame_2b440,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6d9a {
    pub __i_: *const unique_ptr_EntryPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_48a4 {
    pub __i_: *const unique_ptr_InternalPropertyDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2cbb {
    pub __i_: *const unique_ptr_PrivatePropertyDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f40e {
    pub __i_: *const __Cr_unique_ptr_PropertyDescriptor_dfb65,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2b95 {
    pub __i_: *const unique_ptr_PropertyPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8073 {
    pub __i_: *const __Cr_unique_ptr_RemoteObject_46b3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Domain_ptr {
    pub __i_: *const __Cr_unique_ptr_Domain_886c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Value_ptr {
    pub __i_: *const unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6836 {
    pub __i_: *const unordered_map_9342,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1597 {
    pub __i_: *const variant_HistogramUpdate_4b84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_u8_ptr {
    pub __i_: *const vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_u8_ptr {
    pub __i_: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_u32_ptr {
    pub __i_: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_usize_ptr {
    pub __i_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    pub __i_: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Allocation_ptr {
    pub __i_: *const AllocationProfile_Allocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Sample_ptr {
    pub __i_: *const AllocationProfile_Sample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CpuProfileDeoptInfo_ptr {
    pub __i_: *const CpuProfileDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CpuProfileNode_ptr_ptr {
    pub __i_: *mut *const CpuProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Local_Value_ptr {
    pub __i_: *const Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AddressRegion_ptr {
    pub __i_: *const AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_769d {
    pub __i_: *const DiscriminatedUnion_f0d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e13a {
    pub __i_: *mut *const TemplateHashMapEntry_d008,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FlagMetadata_ptr {
    pub __i_: *const FlagMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_OptionData_ptr {
    pub __i_: *const OptionData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Part_ptr {
    pub __i_: *const Part,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PatternData_ptr {
    pub __i_: *const PatternData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PatternItem_ptr {
    pub __i_: *const PatternItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PatternMap_ptr {
    pub __i_: *const PatternMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ValueAndType_ptr {
    pub __i_: *const ValueAndType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_021d {
    pub __i_: *const AllocationCounter_AllocationObserverCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BreakLocation_ptr {
    pub __i_: *const BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CodeEntryAndPosition_ptr {
    pub __i_: *const CodeEntryAndPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ContextWorklistPair_ptr {
    pub __i_: *const ContextWorklistPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CoverageBlock_ptr {
    pub __i_: *const CoverageBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DirectHandle_Name_ptr {
    pub __i_: *const DirectHandle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Edge_ptr {
    pub __i_: *const EmbedderGraphImpl_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ExternalPointerTag_ptr {
    pub __i_: *const ExternalPointerTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bc1b {
    pub __i_: *const FinalizeUnoptimizedCompilationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_CallbackData_ptr_1bb05 {
    pub __i_: *const GCCallbacks_CallbackData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_CallbackData_ptr_0e9ab {
    pub __i_: *const GCCallbacksInSafepoint_CallbackData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EntryInfo_ptr {
    pub __i_: *const HeapObjectsMap_EntryInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TimeInterval_ptr {
    pub __i_: *const HeapObjectsMap_TimeInterval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_JsonContinuation_ptr_25afb {
    pub __i_: *const JsonParser_u8_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_JsonContinuation_ptr_66f08 {
    pub __i_: *const JsonParser_u16_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PooledVirtualMemory_ptr {
    pub __i_: *const MemoryPool_PooledVirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PinnedObjectEntry_ptr {
    pub __i_: *const PinnedObjectEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PooledPage_ptr {
    pub __i_: *const PooledPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_ProfileNode_ptr_ptr_4eaf1 {
    pub __i_: *mut *const ProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_283d {
    pub __i_: *const ReadOnlyArtifacts_ExternalPointerRegistryEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9b36 {
    pub __i_: *const ReadOnlyArtifacts_TrustedPointerRegistryEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SourcePositionInfo_ptr {
    pub __i_: *const SourcePositionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SourcePositionTuple_ptr {
    pub __i_: *const SourcePositionTable_SourcePositionTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Tagged_HeapObject_ptr {
    pub __i_: *const Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_VirtualMemory_ptr {
    pub __i_: *const VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_XMMRegister_ptr {
    pub __i_: *const XMMRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CompilationDependency_ptr_ptr {
    pub __i_: *mut *const CompilationDependency,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_OpIndex_ptr {
    pub __i_: *const OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Kind_ptr_15281 {
    pub __i_: *const Simd128BinopOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Kind_ptr_d300a {
    pub __i_: *const Simd128UnaryOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_NodeBase_ptr_ptr_f4c36 {
    pub __i_: *mut *const NodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SpillSlotInfo_ptr {
    pub __i_: *const StraightForwardRegisterAllocator_SpillSlotInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_VirtualObject_ptr_ptr_3da8b {
    pub __i_: *mut *const VirtualObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BytecodeArgumentCheck_ptr {
    pub __i_: *const BytecodeArgumentCheck,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Value_ptr_f3f47 {
    pub __i_: *const Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WeakScriptHandle_ptr {
    pub __i_: *const WeakScriptHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NameMap_ptr {
    pub __i_: *const NameMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CanonicalTypeIndex_ptr {
    pub __i_: *const CanonicalTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Value_ptr_961c9 {
    pub __i_: *const ConstantExpressionInterface_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CachedDebuggingCode_ptr {
    pub __i_: *const DebugInfoImpl_CachedDebuggingCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Entry_ptr {
    pub __i_: *const DebugSideTable_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Value_ptr_6149b {
    pub __i_: *const DebugSideTable_Entry_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DeserializationUnit_ptr {
    pub __i_: *const DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ModuleTypeIndex_ptr {
    pub __i_: *const ModuleTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CodeSpaceData_ptr {
    pub __i_: *const NativeModule_CodeSpaceData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_UnpublishedWasmCode_ptr {
    pub __i_: *const UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ValueType_ptr {
    pub __i_: *const ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmCompilationUnit_ptr {
    pub __i_: *const WasmCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmDataSegment_ptr {
    pub __i_: *const WasmDataSegment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmExport_ptr {
    pub __i_: *const WasmExport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmFunction_ptr {
    pub __i_: *const WasmFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmGlobal_ptr {
    pub __i_: *const WasmGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmImport_ptr {
    pub __i_: *const WasmImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmMemory_ptr {
    pub __i_: *const WasmMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_String16_ptr {
    pub __i_: *const String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ProfileDescriptor_ptr {
    pub __i_: *const V8ProfilerAgentImpl_ProfileDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CustomSpaceIndex_ptr {
    pub __i_: *mut CustomSpaceIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PageStatistics_ptr {
    pub __i_: *mut HeapStatistics_PageStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SpaceStatistics_ptr {
    pub __i_: *mut HeapStatistics_SpaceStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SweepingState_ptr {
    pub __i_: *mut SweepingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SweptPageState_ptr {
    pub __i_: *mut SweepingState_SweptPageState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BasePage_ptr_ptr {
    pub __i_: *mut *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BasePage_ptr_ptr {
    pub __i_: *const *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_eba5 {
    pub __i_: *mut BasicPersistent_MicrotaskQueue_1c92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Block_ptr {
    pub __i_: *mut FreeList_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Entry_ptr_ptr {
    pub __i_: *mut *mut FreeList_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Entry_ptr_ptr {
    pub __i_: *const *mut FreeList_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapBase_ptr_ptr {
    pub __i_: *mut *mut HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_HeapBase_ptr_ptr {
    pub __i_: *const *mut HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MoveListener_ptr_ptr {
    pub __i_: *mut *mut MoveListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MoveListener_ptr_ptr {
    pub __i_: *const *mut MoveListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_NormalPage_ptr_ptr_07381 {
    pub __i_: *mut *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NormalPageSpace_ptr_ptr {
    pub __i_: *mut *mut NormalPageSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NormalPageSpace_ptr_ptr {
    pub __i_: *const *mut NormalPageSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PageMemoryRegion_ptr_ptr {
    pub __i_: *mut *mut PageMemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PageMemoryRegion_ptr_ptr {
    pub __i_: *const *mut PageMemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PersistentNode_ptr {
    pub __i_: *mut PersistentNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PreFinalizer_ptr {
    pub __i_: *mut PreFinalizer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AllocationObserver_ptr_ptr {
    pub __i_: *mut *mut StatsCollector_AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AllocationObserver_ptr_ptr {
    pub __i_: *const *mut StatsCollector_AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9cd7 {
    pub __i_: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2ef9 {
    pub __i_: *const *mut Sweeper_SweepingOnMutatorThreadObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f64_ptr {
    pub __i_: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f32_ptr {
    pub __i_: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Local_ptr {
    pub __i_: *mut Worklist_Tagged_HeapObject_64_Local,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Locale_ptr {
    pub __i_: *mut Locale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MeasureUnit_ptr {
    pub __i_: *mut MeasureUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_UnicodeString_ptr {
    pub __i_: *mut UnicodeString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i32_ptr {
    pub __i_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_isize_ptr {
    pub __i_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4a73 {
    pub __i_: *mut __map_const_iterator_c9b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_68d0 {
    pub __i_: *mut __map_const_iterator_2e1c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter___state_i8_ptr {
    pub __i_: *mut __state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i8_i8_ptr {
    pub __i_: *mut pair_i8_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_const_i8_ptr_i32_ptr {
    pub __i_: *mut pair_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_14cf {
    pub __i_: *mut pair_const_void_ptr_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i32_i32_ptr {
    pub __i_: *mut pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i32_usize_ptr {
    pub __i_: *mut pair_i32_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i32_Label_ptr_ptr {
    pub __i_: *mut pair_i32_Label_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i32_ValueNode_ptr_ptr {
    pub __i_: *mut pair_i32_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_i32_String16_ptr {
    pub __i_: *mut pair_i32_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6c9e {
    pub __i_: *mut pair_9527,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d26a {
    pub __i_: *mut pair_shared_ptr_NativeModule_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0d59 {
    pub __i_: *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ed40 {
    pub __i_: *mut pair_span_const_u8_f2cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_f64_ptr {
    pub __i_: *mut pair_string_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_u8_ptr {
    pub __i_: *mut pair_u32_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_u32_ptr {
    pub __i_: *mut pair_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_CallTargetVector_ptr {
    pub __i_: *mut pair_u32_CallTargetVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c710 {
    pub __i_: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9327 {
    pub __i_: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_WellKnownImport_ptr {
    pub __i_: *mut pair_u32_WellKnownImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa {
    pub __i_: *mut __Cr_pair_fn_void_ptr_0232b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_usize_u32_ptr {
    pub __i_: *mut pair_usize_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_usize_usize_ptr {
    pub __i_: *mut pair_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_usize_NormalPage_ptr_ptr {
    pub __i_: *mut pair_usize_NormalPage_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b7e4 {
    pub __i_: *mut pair_Global_Context_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_JSDispatchHandle_u16_ptr {
    pub __i_: *mut pair_JSDispatchHandle_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr {
    pub __i_: *mut pair_Builtin_JSEntryStub_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_cfea {
    pub __i_: *mut pair_DirectHandle_String__f64_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ee99 {
    pub __i_: *mut pair_Node_ptr_PendingPhantomCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f261 {
    pub __i_: *mut pair_41d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_db74 {
    pub __i_: *mut pair_Handle_Object_Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f307 {
    pub __i_: *mut pair_a11d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_29dd {
    pub __i_: *mut pair_Handle_String__Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c4da {
    pub __i_: *mut pair_Literal_ptr_f5fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_48fb {
    pub __i_: *mut pair_Literal_ptr_7e99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_MutablePage_ptr_usize_ptr {
    pub __i_: *mut pair_MutablePage_ptr_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0438 {
    pub __i_: *mut pair_ParallelWorkItem_MutablePage_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ffc0 {
    pub __i_: *mut pair_Variable_ptr_Variable_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_VariableProxy_ptr_i32_ptr {
    pub __i_: *mut pair_VariableProxy_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_ArchInstResource_i8_ptr {
    pub __i_: *mut pair_ArchInstResource_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2cb0 {
    pub __i_: *mut pair_String16_5977,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    pub __i_: *mut __Cr_pair_fn_void_ptr_b2c61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    pub __i_: *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_BackingStore_ptr_a12b1 {
    pub __i_: *mut __Cr_shared_ptr_BackingStore_e6e27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_Global_Value_ptr {
    pub __i_: *mut shared_ptr_Global_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    pub __i_: *mut __Cr_shared_ptr_BackingStore_908c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_NativeModule_ptr {
    pub __i_: *mut shared_ptr_NativeModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_SectionBuffer_ptr {
    pub __i_: *mut shared_ptr_SectionBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_AsyncStackTrace_ptr {
    pub __i_: *mut shared_ptr_AsyncStackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_StackFrame_ptr {
    pub __i_: *mut shared_ptr_StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_V8DebuggerScript_ptr {
    pub __i_: *mut shared_ptr_V8DebuggerScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_span_const_i8_ptr {
    pub __i_: *mut span_const_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_string_view_ptr {
    pub __i_: *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_thread_ptr {
    pub __i_: *mut thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_u32_u32_u32_ptr {
    pub __i_: *mut tuple_u32_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr {
    pub __i_: *mut tuple_Flag_ptr_Flag_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7055 {
    pub __i_: *mut tuple_Tagged_HeapObject_SlotType_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_i8_array_ptr {
    pub __i_: *mut unique_ptr_i8_array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_BaseSpace_ptr {
    pub __i_: *mut unique_ptr_BaseSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2ed5 {
    pub __i_: *mut unique_ptr_array_PersistentNode_256,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Node_ptr {
    pub __i_: *mut unique_ptr_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Task_ptr {
    pub __i_: *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ParallelItem_ptr {
    pub __i_: *mut unique_ptr_ParallelItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_TaskState_ptr {
    pub __i_: *mut unique_ptr_TaskState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_CpuProfile_ptr {
    pub __i_: *mut unique_ptr_CpuProfile,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Evacuator_ptr {
    pub __i_: *mut unique_ptr_Evacuator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    pub __i_: *mut unique_ptr_HeapSnapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Scavenger_ptr {
    pub __i_: *mut unique_ptr_Scavenger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_BlockVector_ptr {
    pub __i_: *mut unique_ptr_BlockVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_56fd {
    pub __i_: *mut unique_ptr_TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_UpdatingItem_ptr {
    pub __i_: *mut unique_ptr_UpdatingItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_QueueImpl_ptr {
    pub __i_: *mut unique_ptr_QueueImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_AsyncCompileJob_ptr {
    pub __i_: *mut unique_ptr_AsyncCompileJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_a013 {
    pub __i_: *mut unique_ptr_CompilationEventCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_StackMemory_ptr {
    pub __i_: *mut unique_ptr_StackMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_WasmCode_ptr {
    pub __i_: *mut unique_ptr_WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_WorkerThread_ptr {
    pub __i_: *mut unique_ptr_WorkerThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_V8DebuggerScript_ptr {
    pub __i_: *mut unique_ptr_V8DebuggerScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Inspectable_ptr {
    pub __i_: *mut unique_ptr_Inspectable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_7f165 {
    pub __i_: *mut __Cr_unique_ptr_SearchMatch_25ae3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_BreakLocation_ptr {
    pub __i_: *mut unique_ptr_BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_CallFrame_ptr_89c17 {
    pub __i_: *mut __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_DebugSymbols_ptr {
    pub __i_: *mut unique_ptr_DebugSymbols,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Location_ptr {
    pub __i_: *mut unique_ptr_Location,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_LocationRange_ptr {
    pub __i_: *mut unique_ptr_LocationRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3afa {
    pub __i_: *mut unique_ptr_ResolvedBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Scope_ptr {
    pub __i_: *mut unique_ptr_Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ScriptPosition_ptr {
    pub __i_: *mut unique_ptr_ScriptPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_c6b32 {
    pub __i_: *mut __Cr_unique_ptr_SearchMatch_f5056,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5ddc {
    pub __i_: *mut unique_ptr_CollectGarbageCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d7e2 {
    pub __i_: *mut unique_ptr_SamplingHeapProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ab78 {
    pub __i_: *mut unique_ptr_SamplingHeapProfileSample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_CoverageRange_ptr {
    pub __i_: *mut unique_ptr_CoverageRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_FunctionCoverage_ptr {
    pub __i_: *mut unique_ptr_FunctionCoverage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_PositionTickInfo_ptr {
    pub __i_: *mut unique_ptr_PositionTickInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ProfileNode_ptr {
    pub __i_: *mut unique_ptr_ProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ScriptCoverage_ptr {
    pub __i_: *mut unique_ptr_ScriptCoverage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_CallArgument_ptr {
    pub __i_: *mut unique_ptr_CallArgument,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_CallFrame_ptr_dc601 {
    pub __i_: *mut __Cr_unique_ptr_CallFrame_2b440,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_EntryPreview_ptr {
    pub __i_: *mut unique_ptr_EntryPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b67f {
    pub __i_: *mut unique_ptr_InternalPropertyDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d7e5 {
    pub __i_: *mut unique_ptr_PrivatePropertyDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8fa0 {
    pub __i_: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_PropertyPreview_ptr {
    pub __i_: *mut unique_ptr_PropertyPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_RemoteObject_ptr {
    pub __i_: *mut __Cr_unique_ptr_RemoteObject_46b3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_Domain_ptr_1db59 {
    pub __i_: *mut __Cr_unique_ptr_Domain_c2cac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_unique_ptr_Domain_ptr_c7afd {
    pub __i_: *mut __Cr_unique_ptr_Domain_886c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Value_ptr {
    pub __i_: *mut unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7c1e {
    pub __i_: *mut unordered_map_9342,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_545b {
    pub __i_: *mut variant_HistogramUpdate_4b84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_u8_ptr {
    pub __i_: *mut vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Part_ptr {
    pub __i_: *mut vector_Part,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_ValueType_ptr {
    pub __i_: *mut vector_ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_weak_ptr_NativeModule_ptr {
    pub __i_: *mut weak_ptr_NativeModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_u8_ptr {
    pub __i_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_u32_ptr {
    pub __i_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_usize_ptr_ptr {
    pub __i_: *mut *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_u16_ptr_d44c5 {
    pub __i_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Allocation_ptr {
    pub __i_: *mut AllocationProfile_Allocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    pub __i_: *mut *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Node_ptr_ptr_e16e5 {
    pub __i_: *const *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Sample_ptr {
    pub __i_: *mut AllocationProfile_Sample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CompiledWasmModule_ptr {
    pub __i_: *mut CompiledWasmModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CpuProfileDeoptFrame_ptr {
    pub __i_: *mut CpuProfileDeoptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CpuProfileDeoptInfo_ptr {
    pub __i_: *mut CpuProfileDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_ArrayBuffer_ptr {
    pub __i_: *mut Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_Object_ptr {
    pub __i_: *mut Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_String__ptr {
    pub __i_: *mut Global_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_Script_ptr {
    pub __i_: *mut v8_Global_Script_12db9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapStatsUpdate_ptr {
    pub __i_: *mut HeapStatsUpdate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_line_info_t_ptr {
    pub __i_: *mut JitCodeEvent_line_info_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Local_Value_ptr {
    pub __i_: *mut Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MaybeLocal_Value_ptr {
    pub __i_: *mut MaybeLocal_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MemoryRange_ptr {
    pub __i_: *mut MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_407ac {
    pub __i_: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StartupData_ptr {
    pub __i_: *mut StartupData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AddressRegion_ptr {
    pub __i_: *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9b04 {
    pub __i_: *mut DiscriminatedUnion_f0d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JSDispatchHandle_ptr {
    pub __i_: *mut JSDispatchHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Vector_const_i8_ptr {
    pub __i_: *mut Vector_const_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_BreakLocation_ptr_d4901 {
    pub __i_: *mut crate::src::debug::interface_types::BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DebugSymbols_ptr {
    pub __i_: *mut WasmScript_DebugSymbols,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ParallelItem_ptr_ptr {
    pub __i_: *mut *mut ParallelItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Part_ptr {
    pub __i_: *mut Part,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PatternData_ptr {
    pub __i_: *mut PatternData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PatternItem_ptr {
    pub __i_: *mut PatternItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PatternMap_ptr {
    pub __i_: *mut PatternMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SharedFunctionInfoAndCount_ptr {
    pub __i_: *mut SharedFunctionInfoAndCount,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AllocationObserverCounter_ptr {
    pub __i_: *mut AllocationCounter_AllocationObserverCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AllocationTraceNode_ptr_ptr {
    pub __i_: *mut *mut AllocationTraceNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bdb1 {
    pub __i_: *const *mut AllocationTraceNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FunctionInfo_ptr_ptr {
    pub __i_: *mut *mut AllocationTracker_FunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FunctionInfo_ptr_ptr {
    pub __i_: *const *mut AllocationTracker_FunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NewCompiledDataForCachedSfi_ptr {
    pub __i_: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_BreakLocation_ptr_0e1bb {
    pub __i_: *mut BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Builtin_ptr {
    pub __i_: *mut Builtin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinDensitySlot_ptr {
    pub __i_: *mut BuiltinsSorter_BuiltinDensitySlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_0c112 {
    pub __i_: *mut ChunkedStream_u8_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_68dd6 {
    pub __i_: *mut ChunkedStream_u16_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Cluster_ptr_ptr {
    pub __i_: *mut *mut Cluster,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Cluster_ptr_ptr {
    pub __i_: *const *mut Cluster,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CodeCommentEntry_ptr {
    pub __i_: *mut CodeCommentEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CodeEntry_ptr_ptr {
    pub __i_: *mut *mut CodeEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CodeEntry_ptr_ptr {
    pub __i_: *const *mut CodeEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CodeEntryAndPosition_ptr {
    pub __i_: *mut CodeEntryAndPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ContextWorklistPair_ptr {
    pub __i_: *mut ContextWorklistPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CoverageBlock_ptr {
    pub __i_: *mut CoverageBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CoverageFunction_ptr {
    pub __i_: *mut CoverageFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CoverageScript_ptr {
    pub __i_: *mut CoverageScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ContextChainElement_ptr {
    pub __i_: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DeferredFinalizationJobData_ptr {
    pub __i_: *mut DeferredFinalizationJobData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ValueToMaterialize_ptr {
    pub __i_: *mut Deoptimizer_ValueToMaterialize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_UnresolvedForwardRef_ptr_d9952 {
    pub __i_: *mut Deserializer_Isolate_UnresolvedForwardRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_UnresolvedForwardRef_ptr_96488 {
    pub __i_: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DirectHandle_Map_ptr {
    pub __i_: *mut DirectHandle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6fe9 {
    pub __i_: *mut DirectHandleUnchecked_AccessorInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_54a0 {
    pub __i_: *mut DirectHandleUnchecked_AccessorPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DirectHandleUnchecked_BigInt_ptr {
    pub __i_: *mut DirectHandleUnchecked_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ba1a {
    pub __i_: *mut DirectHandleUnchecked_ExposedTrustedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bf92 {
    pub __i_: *mut DirectHandleUnchecked_FeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d9c0 {
    pub __i_: *mut DirectHandleUnchecked_FeedbackVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4815 {
    pub __i_: *mut DirectHandleUnchecked_FunctionTemplateInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2a69 {
    pub __i_: *mut DirectHandleUnchecked_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4e6a {
    pub __i_: *mut DirectHandleUnchecked_InstructionStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5fd4 {
    pub __i_: *mut DirectHandleUnchecked_InterceptorInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9f80 {
    pub __i_: *mut DirectHandleUnchecked_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ea8d {
    pub __i_: *mut DirectHandleUnchecked_JSMessageObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_08a7 {
    pub __i_: *mut DirectHandleUnchecked_JSPromise,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_347a {
    pub __i_: *mut DirectHandleUnchecked_JSReceiver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DirectHandleUnchecked_Map_ptr {
    pub __i_: *mut DirectHandleUnchecked_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DirectHandleUnchecked_Object_ptr {
    pub __i_: *mut DirectHandleUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DirectHandleUnchecked_Script_ptr {
    pub __i_: *mut DirectHandleUnchecked_Script,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_85e0 {
    pub __i_: *mut DirectHandleUnchecked_SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b176 {
    pub __i_: *mut DirectHandleUnchecked_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_796c {
    pub __i_: *mut DirectHandleUnchecked_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ElementsKind_ptr {
    pub __i_: *mut ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Edge_ptr_6690c {
    pub __i_: *mut EmbedderGraphImpl_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EntrySourceLocation_ptr {
    pub __i_: *mut EntrySourceLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExternalPointerSlot_ptr {
    pub __i_: *mut ExternalPointerSlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f452 {
    pub __i_: *mut FinalizeUnoptimizedCompilationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Flag_ptr_ptr {
    pub __i_: *mut *mut Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FunctionLiteral_ptr_ptr {
    pub __i_: *mut *mut FunctionLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_CallbackData_ptr_855c7 {
    pub __i_: *mut GCCallbacks_CallbackData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    pub __i_: *mut GCCallbacksInSafepoint_CallbackData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Node_ptr_ptr_09203 {
    pub __i_: *mut *mut GlobalHandles_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PendingPhantomCallback_ptr {
    pub __i_: *mut GlobalHandles_PendingPhantomCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_BytecodeArray_ptr {
    pub __i_: *mut Handle_BytecodeArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_Code_ptr {
    pub __i_: *mut Handle_Code,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_HeapObject_ptr {
    pub __i_: *mut Handle_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_JSFunction_ptr {
    pub __i_: *mut Handle_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_JSObject_ptr {
    pub __i_: *mut Handle_JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_JSTypedArray_ptr {
    pub __i_: *mut Handle_JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_NativeContext_ptr {
    pub __i_: *mut Handle_NativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_PrototypeInfo_ptr {
    pub __i_: *mut Handle_PrototypeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_ScopeInfo_ptr {
    pub __i_: *mut Handle_ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_Script_ptr {
    pub __i_: *mut Handle_Script,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_SharedFunctionInfo_ptr {
    pub __i_: *mut Handle_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_68ac {
    pub __i_: *mut Handle_3ca6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapGraphEdge_ptr_ptr {
    pub __i_: *mut *mut HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_dceb {
    pub __i_: *mut *mut HeapObjectAllocationTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2228 {
    pub __i_: *const *mut HeapObjectAllocationTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EntryInfo_ptr {
    pub __i_: *mut HeapObjectsMap_EntryInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TimeInterval_ptr {
    pub __i_: *mut HeapObjectsMap_TimeInterval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ICInfo_ptr {
    pub __i_: *mut ICInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_IsCompiledScope_ptr {
    pub __i_: *mut IsCompiledScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Isolate_ptr_ptr {
    pub __i_: *mut *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_JsonContinuation_ptr_6af12 {
    pub __i_: *mut JsonParser_u8_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_JsonContinuation_ptr_6ebf2 {
    pub __i_: *mut JsonParser_u16_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JumpInfo_ptr {
    pub __i_: *mut JumpOptimizationInfo_JumpInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JumpTableInfoEntry_ptr {
    pub __i_: *mut JumpTableInfoEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LargePage_ptr_ptr {
    pub __i_: *mut *mut LargePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LargePage_ptr_ptr {
    pub __i_: *const *mut LargePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Job_ptr_ptr {
    pub __i_: *mut *mut LazyCompileDispatcher_Job,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Job_ptr_ptr {
    pub __i_: *const *mut LazyCompileDispatcher_Job,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Array_ptr {
    pub __i_: *mut LocalUnchecked_Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Context_ptr {
    pub __i_: *mut LocalUnchecked_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Message_ptr {
    pub __i_: *mut LocalUnchecked_Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Module_ptr {
    pub __i_: *mut LocalUnchecked_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Name_ptr {
    pub __i_: *mut LocalUnchecked_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Object_ptr {
    pub __i_: *mut LocalUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LocalUnchecked_Value_ptr {
    pub __i_: *mut LocalUnchecked_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LogEventListener_ptr_ptr {
    pub __i_: *mut *mut LogEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LogEventListener_ptr_ptr {
    pub __i_: *const *mut LogEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MachineType_ptr {
    pub __i_: *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Entry_ptr_d80c0 {
    pub __i_: *mut MemoryChunkLiveBytesMap_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PooledVirtualMemory_ptr {
    pub __i_: *mut MemoryPool_PooledVirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MigrationObserver_ptr_ptr {
    pub __i_: *mut *mut MigrationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MutablePage_ptr_ptr {
    pub __i_: *mut *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MutablePage_ptr_ptr {
    pub __i_: *const *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    pub __i_: *mut *mut crate::src::heap::normal_page::NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NormalPage_ptr_ptr {
    pub __i_: *const *mut crate::src::heap::normal_page::NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NumberFormatSpan_ptr {
    pub __i_: *mut NumberFormatSpan,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ObjectData_ptr {
    pub __i_: *mut ObjectStats_ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InlinedFunctionHolder_ptr {
    pub __i_: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Declaration_ptr_055f4 {
    pub __i_: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Declaration_ptr_69d87 {
    pub __i_: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PerClientSafepointData_ptr {
    pub __i_: *mut PerClientSafepointData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PinnedObjectEntry_ptr {
    pub __i_: *mut PinnedObjectEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PooledPage_ptr {
    pub __i_: *mut PooledPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Position_ptr {
    pub __i_: *mut Position,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PrivateMember_ptr {
    pub __i_: *mut PrivateMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_ProfileNode_ptr_ptr_c9da1 {
    pub __i_: *mut *mut ProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExternalPointerRegistryEntry_ptr {
    pub __i_: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TrustedPointerRegistryEntry_ptr {
    pub __i_: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ReadOnlyPage_ptr_ptr {
    pub __i_: *mut *mut ReadOnlyPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ReadOnlyPage_ptr_ptr {
    pub __i_: *const *mut ReadOnlyPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Scope_ptr_ptr {
    pub __i_: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Segment_ptr_a80e7 {
    pub __i_: *mut SegmentedTable_f810_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Segment_ptr_e5ff9 {
    pub __i_: *mut SegmentedTable_63dc_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Segment_ptr_34fd3 {
    pub __i_: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Segment_ptr_da278 {
    pub __i_: *mut SegmentedTable_6649_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Stream_ptr {
    pub __i_: *mut SegmentsIterator_Segment_CompactionResult_Stream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_41f4 {
    pub __i_: *mut SerializeEmbedderFieldsCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BackrefLocation_ptr {
    pub __i_: *mut Serializer_BackrefLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SerializableContext_ptr {
    pub __i_: *mut SnapshotCreatorImpl_SerializableContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SnapshotData_ptr_ptr {
    pub __i_: *mut *mut SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SnapshotData_ptr_ptr {
    pub __i_: *const *mut SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourcePositionInfo_ptr {
    pub __i_: *mut SourcePositionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourcePositionTuple_ptr {
    pub __i_: *mut SourcePositionTable_SourcePositionTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourceScopeInfo_ptr {
    pub __i_: *mut SourceScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourceScopeUse_ptr {
    pub __i_: *mut SourceScopeUse,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InterruptLevel_ptr {
    pub __i_: *mut StackGuard_InterruptLevel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StubCache_ptr_ptr {
    pub __i_: *mut *mut StubCache,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ConcurrentMajorSweeper_ptr {
    pub __i_: *mut Sweeper_ConcurrentMajorSweeper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ConcurrentMinorSweeper_ptr {
    pub __i_: *mut Sweeper_ConcurrentMinorSweeper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_Context_ptr {
    pub __i_: *mut Tagged_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_HeapObject_ptr {
    pub __i_: *mut Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_Object_ptr {
    pub __i_: *mut Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_SharedFunctionInfo_ptr {
    pub __i_: *mut Tagged_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_WeakArrayList_ptr {
    pub __i_: *mut Tagged_WeakArrayList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TaggedImpl_1_usize_ptr {
    pub __i_: *mut TaggedImpl_1_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TracedNodeBlock_ptr_ptr {
    pub __i_: *mut *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ObjectPosition_ptr {
    pub __i_: *mut TranslatedState_ObjectPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TrustedPointerTableEntry_ptr_ptr {
    pub __i_: *mut *mut TrustedPointerTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypedSlot_ptr {
    pub __i_: *mut TypedSlots_TypedSlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_52225 {
    pub __i_: *mut Utf8ExternalStreamingStream_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Variable_ptr_ptr {
    pub __i_: *mut *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_VirtualMemory_ptr {
    pub __i_: *mut VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MarkingItem_ptr {
    pub __i_: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Zone_ptr_ptr {
    pub __i_: *mut *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Zone_ptr_ptr {
    pub __i_: *const *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BaselineCompilerTask_ptr {
    pub __i_: *mut BaselineCompilerTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_BasicBlock_ptr_ptr_ff33b {
    pub __i_: *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BasicBlock_ptr_ptr {
    pub __i_: *const *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CaseInfo_ptr {
    pub __i_: *mut CaseInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c557 {
    pub __i_: *mut *mut CodeAssemblerExceptionHandlerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Edge_ptr_3d71d {
    pub __i_: *mut Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MoveOperands_ptr_ptr {
    pub __i_: *mut *mut MoveOperands,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MoveOperands_ptr_ptr {
    pub __i_: *const *mut MoveOperands,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Node_ptr_ptr_d37c7 {
    pub __i_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_Node_ptr_ptr_0b575 {
    pub __i_: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StatsScope_ptr_ptr {
    pub __i_: *mut *mut ZoneStats_StatsScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GeneratorSplitEdge_ptr {
    pub __i_: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167 {
    pub __i_: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DeferredCodeInfo_ptr_ptr {
    pub __i_: *mut *mut DeferredCodeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EagerDeoptInfo_ptr_ptr {
    pub __i_: *mut *mut EagerDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EagerDeoptInfo_ptr_ptr {
    pub __i_: *const *mut EagerDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StackEntry_ptr {
    pub __i_: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LazyDeoptInfo_ptr_ptr {
    pub __i_: *mut *mut LazyDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LazyDeoptInfo_ptr_ptr {
    pub __i_: *const *mut LazyDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LoopUsedNodes_ptr {
    pub __i_: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Node_ptr_ptr_94f77 {
    pub __i_: *mut *mut crate::src::maglev::maglev_ir::Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_NodeBase_ptr_ptr_f12fb {
    pub __i_: *mut *mut NodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NodeBase_ptr_ptr {
    pub __i_: *const *mut NodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SpillSlotInfo_ptr {
    pub __i_: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Variable_ptr_ptr {
    pub __i_: *const *mut SubgraphBase_3fd1_Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ValueNode_ptr_ptr {
    pub __i_: *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ValueNode_ptr_ptr {
    pub __i_: *const *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_VirtualObject_ptr_ptr_4d963 {
    pub __i_: *mut *mut VirtualObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BytecodeArgument_ptr {
    pub __i_: *mut BytecodeArgument,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BytecodeArgumentCheck_ptr {
    pub __i_: *mut BytecodeArgumentCheck,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BytecodeArgumentMapping_ptr {
    pub __i_: *mut BytecodeArgumentMapping,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BigUnit_ptr {
    pub __i_: *mut CompilationUnitQueues_BigUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NonblockingPriorityUnit_ptr {
    pub __i_: *mut CompilationUnitQueues_NonblockingPriorityUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EntryBuilder_ptr {
    pub __i_: *mut DebugSideTableBuilder_EntryBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WeakScriptHandle_ptr {
    pub __i_: *mut WeakScriptHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CanonicalTypeIndex_ptr {
    pub __i_: *mut CanonicalTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CustomSectionOffset_ptr {
    pub __i_: *mut CustomSectionOffset,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CachedDebuggingCode_ptr {
    pub __i_: *mut DebugInfoImpl_CachedDebuggingCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Entry_ptr_4991a {
    pub __i_: *mut DebugSideTable_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Value_ptr {
    pub __i_: *mut DebugSideTable_Entry_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DeserializationUnit_ptr {
    pub __i_: *mut DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GlobalTraceEntry_ptr {
    pub __i_: *mut GlobalTraceEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InliningTree_ptr_ptr {
    pub __i_: *mut *mut InliningTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LabelInfo_ptr {
    pub __i_: *mut LabelInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LiftoffVarState_ptr {
    pub __i_: *mut LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MemoryTraceEntry_ptr {
    pub __i_: *mut MemoryTraceEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ModuleTypeIndex_ptr {
    pub __i_: *mut ModuleTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Line_ptr {
    pub __i_: *mut MultiLineStringBuilder_Line,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CodeSpaceData_ptr {
    pub __i_: *mut NativeModule_CodeSpaceData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RecGroup_ptr {
    pub __i_: *mut OffsetsProvider_RecGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_UnpublishedWasmCode_ptr {
    pub __i_: *mut UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ValueType_ptr {
    pub __i_: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmCode_ptr_ptr {
    pub __i_: *mut *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmCode_ptr_ptr {
    pub __i_: *const *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmCompilationResult_ptr {
    pub __i_: *mut WasmCompilationResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmCompilationUnit_ptr {
    pub __i_: *mut WasmCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmDataSegment_ptr {
    pub __i_: *mut WasmDataSegment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmElemSegment_ptr {
    pub __i_: *mut WasmElemSegment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmExport_ptr {
    pub __i_: *mut WasmExport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmFunction_ptr {
    pub __i_: *mut WasmFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmFunctionBuilder_ptr_ptr {
    pub __i_: *mut *mut WasmFunctionBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmGlobal_ptr {
    pub __i_: *mut WasmGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmImport_ptr {
    pub __i_: *mut WasmImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmInitExpr_ptr {
    pub __i_: *mut WasmInitExpr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmMemory_ptr {
    pub __i_: *mut WasmMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmStringRefLiteral_ptr {
    pub __i_: *mut WasmStringRefLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmTable_ptr {
    pub __i_: *mut WasmTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmTag_ptr {
    pub __i_: *mut WasmTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WellKnownImport_ptr {
    pub __i_: *mut WellKnownImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExportData_ptr {
    pub __i_: *mut ExportData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0029 {
    pub __i_: *mut GarbageCollectionFullMainThreadIncrementalMark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1f38 {
    pub __i_: *mut GarbageCollectionFullMainThreadIncrementalSweep,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DelayedEntry_ptr {
    pub __i_: *mut DefaultForegroundTaskRunner_DelayedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WorkerThread_ptr_ptr {
    pub __i_: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Sampler_ptr_ptr {
    pub __i_: *mut *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Sampler_ptr_ptr {
    pub __i_: *const *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Segment_ptr_45276 {
    pub __i_: *mut ErrorSupport_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EnvelopeEncoder_ptr {
    pub __i_: *mut EnvelopeEncoder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EntryMirror_ptr {
    pub __i_: *mut EntryMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InternalPropertyMirror_ptr {
    pub __i_: *mut InternalPropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PrivatePropertyMirror_ptr {
    pub __i_: *mut PrivatePropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PropertyMirror_ptr {
    pub __i_: *mut PropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_String16_ptr {
    pub __i_: *mut String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapSnapshotTask_ptr_ptr {
    pub __i_: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_HeapSnapshotTask_ptr_ptr {
    pub __i_: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ProfileDescriptor_ptr {
    pub __i_: *mut V8ProfilerAgentImpl_ProfileDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_V8StackFrame_ptr {
    pub __i_: *mut V8StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_V8StackTraceId_ptr {
    pub __i_: *mut V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_V8URLBreakpoint_ptr {
    pub __i_: *mut V8URLBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ContainerState_ptr {
    pub __i_: *mut ValueParserHandler_ContainerState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DictionaryValue_ptr_ptr {
    pub __i_: *mut *mut DictionaryValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_fn_ptr {
    pub __i_: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_fn_ptr {
    pub __i_: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_void_ptr_ptr {
    pub __i_: *mut *mut rt::c_void,
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null::<i8>() } }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<pair_span_const_u8_span_const_u8>() } }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<pair_span_const_u8_f2cd>() } }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<CaseInfo>() } }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<WasmExport>() } }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn new_i8_ptr_0(__u: __wrap_iter_i8_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_const_u16_ptr_b5047 {
    #[inline]
    pub unsafe fn new_u16_ptr_0(__u: __Cr___wrap_iter_u16_ptr_ef728) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_0ecf {
    #[inline]
    pub unsafe fn new_23b6(__u: __wrap_iter_eba5) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn new_PreFinalizer_ptr_0(__u: __wrap_iter_PreFinalizer_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_f64_ptr {
    #[inline]
    pub unsafe fn new_f64_ptr_0(__u: __wrap_iter_f64_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_f32_ptr {
    #[inline]
    pub unsafe fn new_f32_ptr_0(__u: __wrap_iter_f32_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn new_i32_ptr_0(__u: __wrap_iter_i32_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn new_pair_i32_usize_ptr_0(__u: __wrap_iter_pair_i32_usize_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn new_263c(__u: __wrap_iter_0d59) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn new_0be1(__u: __wrap_iter_ed40) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402 {
    #[inline]
    pub unsafe fn new_pair_fn_void_ptr_ptr_0(__u: __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55 {
    #[inline]
    pub unsafe fn new_pair_fn_void_ptr_ptr_0(__u: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f {
    #[inline]
    pub unsafe fn new_pair_fn_void_ptr_ptr_0(__u: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn new_shared_ptr_StackFrame_ptr_0(__u: __wrap_iter_shared_ptr_StackFrame_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(__u: __wrap_iter_string_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_9b81 {
    #[inline]
    pub unsafe fn new_fb50(__u: __wrap_iter_2ed5) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn new_unique_ptr_Task_ptr_0(__u: __wrap_iter_unique_ptr_Task_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn new_unique_ptr_CpuProfile_ptr_0(__u: __wrap_iter_unique_ptr_CpuProfile_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_9143 {
    #[inline]
    pub unsafe fn new_unique_ptr_HeapSnapshot_ptr_0(__u: __wrap_iter_unique_ptr_HeapSnapshot_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_43c2 {
    #[inline]
    pub unsafe fn new_1c6b(__u: __wrap_iter_a013) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn new_unique_ptr_Inspectable_ptr_0(__u: __wrap_iter_unique_ptr_Inspectable_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_1597 {
    #[inline]
    pub unsafe fn new_f50a(__u: __wrap_iter_545b) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn new_u8_ptr_0(__u: __wrap_iter_u8_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn new_u32_ptr_0(__u: __wrap_iter_u32_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn new_usize_ptr_0(__u: __wrap_iter_usize_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_AddressRegion_ptr {
    #[inline]
    pub unsafe fn new_AddressRegion_ptr_0(__u: __wrap_iter_AddressRegion_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_021d {
    #[inline]
    pub unsafe fn new_AllocationObserverCounter_ptr_0(__u: __wrap_iter_AllocationObserverCounter_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_EntryInfo_ptr {
    #[inline]
    pub unsafe fn new_EntryInfo_ptr_0(__u: __wrap_iter_EntryInfo_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn new_PooledVirtualMemory_ptr_0(__u: __wrap_iter_PooledVirtualMemory_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_PooledPage_ptr {
    #[inline]
    pub unsafe fn new_PooledPage_ptr_0(__u: __wrap_iter_PooledPage_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn new_Tagged_HeapObject_ptr_0(__u: __wrap_iter_Tagged_HeapObject_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn new_SpillSlotInfo_ptr_0(__u: __wrap_iter_SpillSlotInfo_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn new_WeakScriptHandle_ptr_0(__u: __wrap_iter_WeakScriptHandle_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn new_CachedDebuggingCode_ptr_0(__u: __wrap_iter_CachedDebuggingCode_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn new_Value_ptr_0(__u: __wrap_iter_Value_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn new_DeserializationUnit_ptr_0(__u: __wrap_iter_DeserializationUnit_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn new_UnpublishedWasmCode_ptr_0(__u: __wrap_iter_UnpublishedWasmCode_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn new_WasmCompilationUnit_ptr_0(__u: __wrap_iter_WasmCompilationUnit_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_String16_ptr {
    #[inline]
    pub unsafe fn new_String16_ptr_0(__u: __wrap_iter_String16_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn new_ProfileDescriptor_ptr_0(__u: __wrap_iter_ProfileDescriptor_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn new_BasePage_ptr_ptr_0(__u: __wrap_iter_BasePage_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn new_HeapBase_ptr_ptr_0(__u: __wrap_iter_HeapBase_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn new_MoveListener_ptr_ptr_0(__u: __wrap_iter_MoveListener_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn new_AllocationObserver_ptr_ptr_0(__u: __wrap_iter_AllocationObserver_ptr_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_2ef9 {
    #[inline]
    pub unsafe fn new_3a8c(__u: __wrap_iter_9cd7) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn new_Cluster_ptr_ptr_0(__u: __wrap_iter_Cluster_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_2228 {
    #[inline]
    pub unsafe fn new_bef6(__u: __wrap_iter_dceb) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn new_LargePage_ptr_ptr_0(__u: __wrap_iter_LargePage_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Job_ptr_ptr {
    #[inline]
    pub unsafe fn new_Job_ptr_ptr_0(__u: __wrap_iter_Job_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new_LogEventListener_ptr_ptr_0(__u: __wrap_iter_LogEventListener_ptr_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn new_MutablePage_ptr_ptr_0(__u: __wrap_iter_MutablePage_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn new_NormalPage_ptr_ptr_0(__u: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn new_Zone_ptr_ptr_0(__u: __wrap_iter_Zone_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn new_WasmCode_ptr_ptr_0(__u: __wrap_iter_WasmCode_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn new_Sampler_ptr_ptr_0(__u: __wrap_iter_Sampler_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn new_HeapSnapshotTask_ptr_ptr_0(__u: __wrap_iter_HeapSnapshotTask_ptr_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_fn_ptr {
    #[inline]
    pub unsafe fn new_fn_ptr_0(__u: __wrap_iter_fn_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_31ed8(self) -> *mut i8 { self.__i_ }
}

impl __wrap_iter_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *const i8 { self.__i_ }
}

impl __Cr___wrap_iter_const_u16_ptr_b5047 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const u16 { self.__i_ }
}

impl __wrap_iter_const_Locale_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Locale { self.__i_ }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i32 { self.__i_ }
}

impl __wrap_iter_7d33 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_b633 { self.__i_ }
}

impl __wrap_iter_56e2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_void_ptr_const_void_ptr { self.__i_ }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_i32_i32 { self.__i_ }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_span_const_u8_span_const_u8 { self.__i_ }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_span_const_u8_f2cd { self.__i_ }
}

impl __wrap_iter_5547 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_5423f { self.__i_ }
}

impl __wrap_iter_1158 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_1a949 { self.__i_ }
}

impl __wrap_iter_7cd1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_f376f { self.__i_ }
}

impl __wrap_iter_90f4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_220ec { self.__i_ }
}

impl __wrap_iter_93dc {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_1bc98 { self.__i_ }
}

impl __wrap_iter_9fa1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const __Cr_pair_span_const_u8_member_022b3 { self.__i_ }
}

impl __wrap_iter_const_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_string_string { self.__i_ }
}

impl __wrap_iter_const_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_u32_u8 { self.__i_ }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_u32_u32 { self.__i_ }
}

impl __wrap_iter_171c {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_u32_WellKnownImport { self.__i_ }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_9c544(self) -> *const string { self.__i_ }
}

impl __wrap_iter_22d8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_const_i8_ptr_601b { self.__i_ }
}

impl __wrap_iter_2a72 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_const_i8_ptr_0dbc { self.__i_ }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const u8 { self.__i_ }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const u32 { self.__i_ }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const usize { self.__i_ }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const u16 { self.__i_ }
}

impl __wrap_iter_const_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CodeEntryAndPosition { self.__i_ }
}

impl __wrap_iter_const_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ContextWorklistPair { self.__i_ }
}

impl __wrap_iter_const_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const PinnedObjectEntry { self.__i_ }
}

impl __wrap_iter_const_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SourcePositionTable_SourcePositionTuple { self.__i_ }
}

impl __wrap_iter_const_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const VirtualMemory { self.__i_ }
}

impl __wrap_iter_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const OpIndex { self.__i_ }
}

impl __Cr___wrap_iter_const_Value_ptr_f3f47 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Value { self.__i_ }
}

impl __wrap_iter_const_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CanonicalTypeIndex { self.__i_ }
}

impl __Cr___wrap_iter_const_Value_ptr_961c9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ConstantExpressionInterface_Value { self.__i_ }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DebugSideTable_Entry { self.__i_ }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DebugSideTable_Entry_Value { self.__i_ }
}

impl __wrap_iter_const_ValueType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ValueType { self.__i_ }
}

impl __wrap_iter_const_WasmMemory_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const WasmMemory { self.__i_ }
}

impl __wrap_iter_SweepingState_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SweepingState { self.__i_ }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut BasePage { self.__i_ }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut BasePage { self.__i_ }
}

impl __wrap_iter_eba5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BasicPersistent_MicrotaskQueue_1c92 { self.__i_ }
}

impl __wrap_iter_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut FreeList_Entry { self.__i_ }
}

impl __wrap_iter_const_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut FreeList_Entry { self.__i_ }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut MoveListener { self.__i_ }
}

impl __wrap_iter_const_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut NormalPageSpace { self.__i_ }
}

impl __wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PreFinalizer { self.__i_ }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut StatsCollector_AllocationObserver { self.__i_ }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut f64 { self.__i_ }
}

impl __wrap_iter_f32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut f32 { self.__i_ }
}

impl __wrap_iter_Local_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Worklist_Tagged_HeapObject_64_Local { self.__i_ }
}

impl __wrap_iter_MeasureUnit_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MeasureUnit { self.__i_ }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i32 { self.__i_ }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut isize { self.__i_ }
}

impl __wrap_iter_pair_i32_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_i32_ValueNode_ptr { self.__i_ }
}

impl __wrap_iter_6c9e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_9527 { self.__i_ }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_span_const_u8 { self.__i_ }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_f2cd { self.__i_ }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_string_string { self.__i_ }
}

impl __wrap_iter_c710 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_u32_UnresolvedForwardRef_55b09 { self.__i_ }
}

impl __wrap_iter_9327 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_u32_UnresolvedForwardRef_a616e { self.__i_ }
}

impl __wrap_iter_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_usize_usize { self.__i_ }
}

impl __wrap_iter_29dd {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Handle_String__Handle_Object { self.__i_ }
}

impl __wrap_iter_pair_ArchInstResource_i8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_ArchInstResource_i8 { self.__i_ }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_52dff(self) -> *mut string { self.__i_ }
}

impl __wrap_iter_tuple_u32_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_u32_u32_u32 { self.__i_ }
}

impl __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_Flag_ptr_Flag_ptr { self.__i_ }
}

impl __wrap_iter_2ed5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_array_PersistentNode_256 { self.__i_ }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_unique_ptr_Task_abff1 { self.__i_ }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_CpuProfile { self.__i_ }
}

impl __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_HeapSnapshot { self.__i_ }
}

impl __wrap_iter_a013 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_CompilationEventCallback { self.__i_ }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut variant_HistogramUpdate_4b84 { self.__i_ }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u8 { self.__i_ }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u32 { self.__i_ }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_e16e5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut AllocationProfile_Node { self.__i_ }
}

impl __wrap_iter_MaybeLocal_Value_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MaybeLocal_Value { self.__i_ }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MemoryRange { self.__i_ }
}

impl __Cr___wrap_iter_Chunk_ptr_407ac {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk { self.__i_ }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AddressRegion { self.__i_ }
}

impl __wrap_iter_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AllocationCounter_AllocationObserverCounter { self.__i_ }
}

impl __Cr___wrap_iter_Chunk_ptr_0c112 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ChunkedStream_u8_Chunk { self.__i_ }
}

impl __Cr___wrap_iter_Chunk_ptr_68dd6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ChunkedStream_u16_Chunk { self.__i_ }
}

impl __wrap_iter_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Cluster { self.__i_ }
}

impl __wrap_iter_const_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut CodeEntry { self.__i_ }
}

impl __wrap_iter_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ContextWorklistPair { self.__i_ }
}

impl __wrap_iter_ContextChainElement_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement { self.__i_ }
}

impl __wrap_iter_54a0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_AccessorPair { self.__i_ }
}

impl __wrap_iter_d9c0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_FeedbackVector { self.__i_ }
}

impl __wrap_iter_2a69 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_HeapObject { self.__i_ }
}

impl __wrap_iter_ea8d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_JSMessageObject { self.__i_ }
}

impl __wrap_iter_347a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_JSReceiver { self.__i_ }
}

impl __wrap_iter_DirectHandleUnchecked_Map_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_Map { self.__i_ }
}

impl __wrap_iter_85e0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_SourceTextModule { self.__i_ }
}

impl __wrap_iter_796c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_WasmModuleObject { self.__i_ }
}

impl __Cr___wrap_iter_CallbackData_ptr_855c7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut GCCallbacks_CallbackData { self.__i_ }
}

impl __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut GCCallbacksInSafepoint_CallbackData { self.__i_ }
}

impl __wrap_iter_Handle_BytecodeArray_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_BytecodeArray { self.__i_ }
}

impl __wrap_iter_Handle_JSFunction_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_JSFunction { self.__i_ }
}

impl __wrap_iter_Handle_ScopeInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_ScopeInfo { self.__i_ }
}

impl __wrap_iter_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_SharedFunctionInfo { self.__i_ }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut HeapGraphEdge { self.__i_ }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut HeapObjectAllocationTracker { self.__i_ }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Isolate { self.__i_ }
}

impl __wrap_iter_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut LargePage { self.__i_ }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut LazyCompileDispatcher_Job { self.__i_ }
}

impl __wrap_iter_LocalUnchecked_Array_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LocalUnchecked_Array { self.__i_ }
}

impl __wrap_iter_LocalUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LocalUnchecked_Object { self.__i_ }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MemoryPool_PooledVirtualMemory { self.__i_ }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut NumberFormatSpan { self.__i_ }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PooledPage { self.__i_ }
}

impl __wrap_iter_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut ReadOnlyPage { self.__i_ }
}

impl __wrap_iter_const_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut ReadOnlyPage { self.__i_ }
}

impl __wrap_iter_Stream_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SegmentsIterator_Segment_CompactionResult_Stream { self.__i_ }
}

impl __wrap_iter_SnapshotData_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotData { self.__i_ }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Tagged_HeapObject { self.__i_ }
}

impl __wrap_iter_Tagged_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Tagged_SharedFunctionInfo { self.__i_ }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CaseInfo { self.__i_ }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_0b575 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Node { self.__i_ }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock { self.__i_ }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo { self.__i_ }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CompilationUnitQueues_BigUnit { self.__i_ }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CompilationUnitQueues_NonblockingPriorityUnit { self.__i_ }
}

impl __wrap_iter_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WeakScriptHandle { self.__i_ }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DebugInfoImpl_CachedDebuggingCode { self.__i_ }
}

impl __wrap_iter_Value_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DebugSideTable_Entry_Value { self.__i_ }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DeserializationUnit { self.__i_ }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut InliningTree { self.__i_ }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut UnpublishedWasmCode { self.__i_ }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WasmCompilationUnit { self.__i_ }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WasmExport { self.__i_ }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DefaultForegroundTaskRunner_DelayedEntry { self.__i_ }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Sampler { self.__i_ }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut String16 { self.__i_ }
}

impl __Cr___wrap_iter_Entry_ptr_8e023 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FastIterateArray_Entry {
        __Cr___to_address_Entry_Entry_ptr_141_3e5c4(self.__i_)
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_d15b7(self) -> *mut i8 { __Cr___to_address_i8_i8_ptr_141_45058(self.__i_) }
}

impl __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *const HeapObjectHeader {
        __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c(self.__i_)
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const i32 { __to_address_const_i32(self.__i_) }
}

impl __wrap_iter_56e2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_void_ptr_const_void_ptr { __to_address_cbe7(self.__i_) }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_span_const_u8_span_const_u8 { __to_address_1ae0(self.__i_) }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_span_const_u8_f2cd { __to_address_b1ba(self.__i_) }
}

impl __wrap_iter_5547 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_5423f {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_de40b(self.__i_)
    }
}

impl __wrap_iter_1158 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_1a949 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_c2fa6(self.__i_)
    }
}

impl __wrap_iter_7cd1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_f376f {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_13fc1(self.__i_)
    }
}

impl __wrap_iter_90f4 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_220ec {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_77e8c(self.__i_)
    }
}

impl __wrap_iter_93dc {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_1bc98 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_81c4b(self.__i_)
    }
}

impl __wrap_iter_9fa1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const __Cr_pair_span_const_u8_member_022b3 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_413bc(self.__i_)
    }
}

impl __wrap_iter_const_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const shared_ptr_StackFrame { __to_address_const_shared_ptr_StackFrame(self.__i_) }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_19336(self) -> *const string { __to_address_const_string(self.__i_) }
}

impl __wrap_iter_const_string_view_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const string_view { __to_address_const_string_view(self.__i_) }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const u8 { __to_address_const_u8(self.__i_) }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const u32 { __to_address_const_u32(self.__i_) }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const usize { __to_address_const_usize(self.__i_) }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const u16 { __Cr___to_address_const_u16_u16_ptr_141_a1ae0(self.__i_) }
}

impl __wrap_iter_769d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DiscriminatedUnion_f0d8 { __to_address_16f2(self.__i_) }
}

impl __wrap_iter_e13a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *const TemplateHashMapEntry_d008 { __to_address_58d2(self.__i_) }
}

impl __wrap_iter_const_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ContextWorklistPair { __to_address_const_ContextWorklistPair(self.__i_) }
}

impl __wrap_iter_const_ExternalPointerTag_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ExternalPointerTag { __to_address_const_ExternalPointerTag(self.__i_) }
}

impl __wrap_iter_CompilationDependency_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *const CompilationDependency {
        __to_address_const_CompilationDependency_ptr(self.__i_)
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_15281 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Simd128BinopOp_Kind {
        __Cr___to_address_const_Kind_Kind_ptr_141_2ac3f(self.__i_)
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_d300a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Simd128UnaryOp_Kind {
        __Cr___to_address_const_Kind_Kind_ptr_141_f246f(self.__i_)
    }
}

impl __wrap_iter_const_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const BytecodeArgumentCheck { __to_address_const_BytecodeArgumentCheck(self.__i_) }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DebugSideTable_Entry { __to_address_const_Entry(self.__i_) }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DebugSideTable_Entry_Value {
        __Cr___to_address_const_Value_Value_ptr_141_596dc(self.__i_)
    }
}

impl __wrap_iter_const_WasmMemory_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const WasmMemory { __to_address_const_WasmMemory(self.__i_) }
}

impl __wrap_iter_SweepingState_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SweepingState { __to_address_SweepingState(self.__i_) }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut BasePage { __to_address_BasePage_ptr(self.__i_) }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut BasePage { __to_address_const_BasePage_ptr(self.__i_) }
}

impl __wrap_iter_eba5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BasicPersistent_MicrotaskQueue_1c92 { __to_address_9a5c(self.__i_) }
}

impl __wrap_iter_const_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut FreeList_Entry { __to_address_const_Entry_ptr(self.__i_) }
}

impl __wrap_iter_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut HeapBase { __to_address_HeapBase_ptr(self.__i_) }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut MoveListener { __to_address_MoveListener_ptr(self.__i_) }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut StatsCollector_AllocationObserver {
        __to_address_AllocationObserver_ptr(self.__i_)
    }
}

impl __wrap_iter_9cd7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver { __to_address_0892(self.__i_) }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut f64 { __to_address_f64(self.__i_) }
}

impl __wrap_iter_f32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut f32 { __to_address_f32(self.__i_) }
}

impl __wrap_iter_MeasureUnit_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MeasureUnit { __to_address_MeasureUnit(self.__i_) }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut i32 { __to_address_i32(self.__i_) }
}

impl __wrap_iter_14cf {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_void_ptr_const_void_ptr { __to_address_f35d(self.__i_) }
}

impl __wrap_iter_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_i32_usize { __to_address_pair_i32_usize(self.__i_) }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_span_const_u8_span_const_u8 {
        __to_address_pair_span_const_u8_span_const_u8(self.__i_)
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_span_const_u8_f2cd { __to_address_7d77(self.__i_) }
}

impl __wrap_iter_pair_usize_u32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_usize_u32 { __to_address_pair_usize_u32(self.__i_) }
}

impl __wrap_iter_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_usize_usize { __to_address_pair_usize_usize(self.__i_) }
}

impl __wrap_iter_pair_usize_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_usize_NormalPage_ptr { __to_address_pair_usize_NormalPage_ptr(self.__i_) }
}

impl __wrap_iter_2cb0 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_String16_5977 { __to_address_3615(self.__i_) }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(self.__i_)
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(self.__i_)
    }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(self.__i_)
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_88e19(self) -> *mut string { __to_address_string(self.__i_) }
}

impl __wrap_iter_2ed5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_array_PersistentNode_256 { __to_address_0238(self.__i_) }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_CpuProfile { __to_address_unique_ptr_CpuProfile(self.__i_) }
}

impl __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_HeapSnapshot { __to_address_unique_ptr_HeapSnapshot(self.__i_) }
}

impl __wrap_iter_a013 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_CompilationEventCallback { __to_address_276a(self.__i_) }
}

impl __wrap_iter_unique_ptr_WasmCode_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_WasmCode { __to_address_unique_ptr_WasmCode(self.__i_) }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut variant_HistogramUpdate_4b84 { __to_address_f272(self.__i_) }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut u8 { __to_address_u8(self.__i_) }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut u32 { __to_address_u32(self.__i_) }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut usize { __to_address_usize(self.__i_) }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MemoryRange { __to_address_MemoryRange(self.__i_) }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AddressRegion { __to_address_AddressRegion(self.__i_) }
}

impl __wrap_iter_SharedFunctionInfoAndCount_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SharedFunctionInfoAndCount {
        __to_address_SharedFunctionInfoAndCount(self.__i_)
    }
}

impl __wrap_iter_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AllocationCounter_AllocationObserverCounter {
        __to_address_AllocationObserverCounter(self.__i_)
    }
}

impl __wrap_iter_NewCompiledDataForCachedSfi_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
        __to_address_NewCompiledDataForCachedSfi(self.__i_)
    }
}

impl __Cr___wrap_iter_BreakLocation_ptr_0e1bb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BreakLocation {
        __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55(self.__i_)
    }
}

impl __wrap_iter_BuiltinDensitySlot_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        __to_address_BuiltinDensitySlot(self.__i_)
    }
}

impl __wrap_iter_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Cluster { __to_address_Cluster_ptr(self.__i_) }
}

impl __wrap_iter_CodeCommentEntry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CodeCommentEntry { __to_address_CodeCommentEntry(self.__i_) }
}

impl __wrap_iter_CoverageBlock_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CoverageBlock { __to_address_CoverageBlock(self.__i_) }
}

impl __Cr___wrap_iter_CallbackData_ptr_855c7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut GCCallbacks_CallbackData {
        __Cr___to_address_CallbackData_CallbackData_ptr_141_06675(self.__i_)
    }
}

impl __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut GCCallbacksInSafepoint_CallbackData {
        __Cr___to_address_CallbackData_CallbackData_ptr_141_72738(self.__i_)
    }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut HeapObjectAllocationTracker {
        __to_address_HeapObjectAllocationTracker_ptr(self.__i_)
    }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Isolate { __to_address_Isolate_ptr(self.__i_) }
}

impl __wrap_iter_JumpTableInfoEntry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut JumpTableInfoEntry { __to_address_JumpTableInfoEntry(self.__i_) }
}

impl __wrap_iter_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut LargePage { __to_address_LargePage_ptr(self.__i_) }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut LazyCompileDispatcher_Job { __to_address_Job_ptr(self.__i_) }
}

impl __wrap_iter_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut LogEventListener { __to_address_LogEventListener_ptr(self.__i_) }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MemoryPool_PooledVirtualMemory { __to_address_PooledVirtualMemory(self.__i_) }
}

impl __wrap_iter_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut MutablePage { __to_address_MutablePage_ptr(self.__i_) }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut crate::src::heap::normal_page::NormalPage {
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(self.__i_)
    }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut NumberFormatSpan { __to_address_NumberFormatSpan(self.__i_) }
}

impl __wrap_iter_ObjectData_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ObjectStats_ObjectData { __to_address_ObjectData(self.__i_) }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut PooledPage { __to_address_PooledPage(self.__i_) }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Tagged_HeapObject { __to_address_Tagged_HeapObject(self.__i_) }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Variable {
        __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7(self.__i_)
    }
}

impl __wrap_iter_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Zone { __to_address_Zone_ptr(self.__i_) }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CaseInfo { __to_address_CaseInfo(self.__i_) }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        __to_address_SpillSlotInfo(self.__i_)
    }
}

impl __wrap_iter_const_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut ValueNode { __to_address_const_ValueNode_ptr(self.__i_) }
}

impl __wrap_iter_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WeakScriptHandle { __to_address_WeakScriptHandle(self.__i_) }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __to_address_CachedDebuggingCode(self.__i_)
    }
}

impl __wrap_iter_Value_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DebugSideTable_Entry_Value {
        __Cr___to_address_Value_Value_ptr_141_8056b(self.__i_)
    }
}

impl __wrap_iter_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut LiftoffVarState { __to_address_LiftoffVarState(self.__i_) }
}

impl __wrap_iter_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut WasmCode { __to_address_WasmCode_ptr(self.__i_) }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmCompilationUnit { __to_address_WasmCompilationUnit(self.__i_) }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmExport { __to_address_WasmExport(self.__i_) }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Sampler { __to_address_Sampler_ptr(self.__i_) }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut String16 { __to_address_String16(self.__i_) }
}

impl __wrap_iter_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        __to_address_HeapSnapshotTask_ptr(self.__i_)
    }
}

impl __wrap_iter_fn_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __to_address_fn(self.__i_)
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_da4c3(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_u16_ptr_b5047 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Locale_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_7d33 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_56e2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_5547 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_1158 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_7cd1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_90f4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_93dc {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_9fa1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_171c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_22d8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_2a72 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_Value_ptr_f3f47 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_Value_ptr_961c9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ValueType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_WasmMemory_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_SweepingState_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_eba5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_f32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Local_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_MeasureUnit_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_i32_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_6c9e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_c710 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_9327 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_29dd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_ArchInstResource_i8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_949d8(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_tuple_u32_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_2ed5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_a013 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_e16e5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_MaybeLocal_Value_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_CodeCommentEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_54a0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_d9c0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_2a69 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ea8d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_347a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_DirectHandleUnchecked_Map_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_85e0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_796c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_CallbackData_ptr_855c7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_BytecodeArray_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_JSFunction_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_ScopeInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_JumpTableInfoEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_LocalUnchecked_Array_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_LocalUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Stream_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_SnapshotData_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_0b575 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Value_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Locale_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_0b575 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_dec_9a447(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __Cr___wrap_iter_Chunk_ptr_407ac {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_NewCompiledDataForCachedSfi_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __Cr___wrap_iter_Chunk_ptr_0c112 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __Cr___wrap_iter_Chunk_ptr_68dd6 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_ContextChainElement_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Tagged_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_25494(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_03c50(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_d7750(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_5e9bc(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_769d {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_ExternalPointerTag_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_15281 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_d300a {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_9cd7 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_2cb0 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_20106(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_1f751(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_EntryInfo_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_fn_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_03c50(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_56e2 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_5547 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_1158 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_7cd1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_90f4 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_93dc {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_9fa1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_5e9bc(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_769d {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_ExternalPointerTag_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_15281 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_const_Kind_ptr_d300a {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_9cd7 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_2cb0 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_1f751(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_EntryInfo_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_fn_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_sub_isize_const_001ef(self, __n: isize) -> Self {
        self.__Cr_op_add_isize_const_20106(__n.wrapping_neg())
    }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __Cr___wrap_iter_Entry_ptr_8e023 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FastIterateArray_Entry { self.__i_.offset(__n) }
}

impl __wrap_iter_LoopHeader_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RawMachineAssembler_MakeReschedulable_LoopHeader {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_StackTraceDebugDetails_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut StackTraceDebugDetails { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_i8_ptr_ptr_4b6f7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut i8 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_u16_ptr_ef728 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut u16 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_i8_ptr_ptr_b91bf {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const HeapObjectHeader { self.__i_.offset(__n) }
}

impl __wrap_iter_CpuProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const CpuProfileNode { self.__i_.offset(__n) }
}

impl __wrap_iter_e13a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const TemplateHashMapEntry_d008 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_const_JsonContinuation_ptr_25afb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const JsonParser_u8_JsonContinuation { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_const_JsonContinuation_ptr_66f08 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const JsonParser_u16_JsonContinuation { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_ProfileNode_ptr_ptr_4eaf1 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const ProfileNode { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_NodeBase_ptr_ptr_f4c36 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const NodeBase { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_VirtualObject_ptr_ptr_3da8b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const VirtualObject { self.__i_.offset(__n) }
}

impl __wrap_iter_const_WasmFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const WasmFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_PageStatistics_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HeapStatistics_PageStatistics { self.__i_.offset(__n) }
}

impl __wrap_iter_SpaceStatistics_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HeapStatistics_SpaceStatistics { self.__i_.offset(__n) }
}

impl __wrap_iter_SweptPageState_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SweepingState_SweptPageState { self.__i_.offset(__n) }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut BasePage { self.__i_.offset(__n) }
}

impl __wrap_iter_eba5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicPersistent_MicrotaskQueue_1c92 { self.__i_.offset(__n) }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FreeList_Block { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut HeapBase { self.__i_.offset(__n) }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut MoveListener { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_07381 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut NormalPage { self.__i_.offset(__n) }
}

impl __wrap_iter_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut NormalPageSpace { self.__i_.offset(__n) }
}

impl __wrap_iter_PageMemoryRegion_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut PageMemoryRegion { self.__i_.offset(__n) }
}

impl __wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PreFinalizer { self.__i_.offset(__n) }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut StatsCollector_AllocationObserver { self.__i_.offset(__n) }
}

impl __wrap_iter_9cd7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut f64 { self.__i_.offset(__n) }
}

impl __wrap_iter_f32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut f32 { self.__i_.offset(__n) }
}

impl __wrap_iter_Local_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Worklist_Tagged_HeapObject_64_Local { self.__i_.offset(__n) }
}

impl __wrap_iter_Locale_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Locale { self.__i_.offset(__n) }
}

impl __wrap_iter_UnicodeString_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut UnicodeString { self.__i_.offset(__n) }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut isize { self.__i_.offset(__n) }
}

impl __wrap_iter___state_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __state_i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i8_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i8_i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_const_i8_ptr_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_14cf {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_const_void_ptr_const_void_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i32_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i32_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i32_Label_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i32_Label_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i32_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i32_ValueNode_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_i32_String16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_i32_String16 { self.__i_.offset(__n) }
}

impl __wrap_iter_6c9e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_9527 { self.__i_.offset(__n) }
}

impl __wrap_iter_d26a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_shared_ptr_NativeModule_bool { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_f64 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_7fce0(self, __n: isize) -> *mut pair_string_string { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_CallTargetVector_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_CallTargetVector { self.__i_.offset(__n) }
}

impl __wrap_iter_c710 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_pair_u32_UnresolvedForwardRef_55b09 { self.__i_.offset(__n) }
}

impl __wrap_iter_9327 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_pair_u32_UnresolvedForwardRef_a616e { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_WellKnownImport { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_pair_fn_void_ptr_0232b { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_usize_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_usize_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_usize_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_usize_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_usize_NormalPage_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_b7e4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Global_Context_const_i8_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_JSDispatchHandle_u16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_JSDispatchHandle_u16 { self.__i_.offset(__n) }
}

impl __wrap_iter_ee99 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Node_ptr_PendingPhantomCallback { self.__i_.offset(__n) }
}

impl __wrap_iter_f261 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_41d9 { self.__i_.offset(__n) }
}

impl __wrap_iter_db74 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Handle_Object_Handle_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_f307 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_a11d { self.__i_.offset(__n) }
}

impl __wrap_iter_29dd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Handle_String__Handle_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_c4da {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Literal_ptr_f5fa { self.__i_.offset(__n) }
}

impl __wrap_iter_48fb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Literal_ptr_7e99 { self.__i_.offset(__n) }
}

impl __wrap_iter_0438 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_ParallelWorkItem_MutablePage_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_ffc0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Variable_ptr_Variable_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_VariableProxy_ptr_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_VariableProxy_ptr_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_2cb0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_String16_5977 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_pair_fn_void_ptr_b2c61 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_pair_fn_void_ptr_77475 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_a12b1 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_BackingStore_e6e27 { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_Global_Value_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_Global_Value { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_BackingStore_908c5 { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_NativeModule { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_SectionBuffer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_SectionBuffer { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_AsyncStackTrace_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_AsyncStackTrace { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_V8DebuggerScript { self.__i_.offset(__n) }
}

impl __wrap_iter_span_const_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut span_const_i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_647ae(self, __n: isize) -> *mut string { self.__i_.offset(__n) }
}

impl __wrap_iter_string_view_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut string_view { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_u32_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_u32_u32_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_Flag_ptr_Flag_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_7055 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_Tagged_HeapObject_SlotType_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_i8_array_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_i8_array { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_BaseSpace_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_BaseSpace { self.__i_.offset(__n) }
}

impl __wrap_iter_2ed5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_array_PersistentNode_256 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Node_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Node { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_Task_abff1 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ParallelItem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ParallelItem { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_TaskState_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_TaskState { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CpuProfile { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Evacuator_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Evacuator { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_HeapSnapshot { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Scavenger_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Scavenger { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_BlockVector_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_BlockVector { self.__i_.offset(__n) }
}

impl __wrap_iter_56fd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_TurbofanCompilationJob { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_UpdatingItem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_UpdatingItem { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_QueueImpl_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_QueueImpl { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_AsyncCompileJob_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_AsyncCompileJob { self.__i_.offset(__n) }
}

impl __wrap_iter_a013 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CompilationEventCallback { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_StackMemory_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_StackMemory { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_WasmCode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_WasmCode { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_WorkerThread_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_WorkerThread { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_V8DebuggerScript { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_7f165 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_SearchMatch_25ae3 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_BreakLocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_BreakLocation { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_CallFrame_ptr_89c17 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_CallFrame_bd9ae { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_DebugSymbols { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Location_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Location { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_LocationRange_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_LocationRange { self.__i_.offset(__n) }
}

impl __wrap_iter_3afa {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ResolvedBreakpoint { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Scope_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Scope { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ScriptPosition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ScriptPosition { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_c6b32 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_SearchMatch_f5056 { self.__i_.offset(__n) }
}

impl __wrap_iter_5ddc {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CollectGarbageCallback { self.__i_.offset(__n) }
}

impl __wrap_iter_d7e2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SamplingHeapProfileNode { self.__i_.offset(__n) }
}

impl __wrap_iter_ab78 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SamplingHeapProfileSample { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_CoverageRange_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CoverageRange { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_FunctionCoverage_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_FunctionCoverage { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_PositionTickInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_PositionTickInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ProfileNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ProfileNode { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ScriptCoverage_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ScriptCoverage { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_CallArgument_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CallArgument { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_CallFrame_ptr_dc601 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_CallFrame_2b440 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_EntryPreview_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_EntryPreview { self.__i_.offset(__n) }
}

impl __wrap_iter_b67f {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_InternalPropertyDescriptor { self.__i_.offset(__n) }
}

impl __wrap_iter_d7e5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_PrivatePropertyDescriptor { self.__i_.offset(__n) }
}

impl __wrap_iter_8fa0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_PropertyDescriptor_dfb65 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_PropertyPreview { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_RemoteObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_RemoteObject_46b3c { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_Domain_ptr_1db59 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_Domain_c2cac { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_unique_ptr_Domain_ptr_c7afd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_unique_ptr_Domain_886c1 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Value_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Value { self.__i_.offset(__n) }
}

impl __wrap_iter_7c1e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unordered_map_9342 { self.__i_.offset(__n) }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_HistogramUpdate_4b84 { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_u8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Part_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_Part { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_ValueType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_ValueType { self.__i_.offset(__n) }
}

impl __wrap_iter_weak_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut weak_ptr_NativeModule { self.__i_.offset(__n) }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_usize_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut usize { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut u16 { self.__i_.offset(__n) }
}

impl __wrap_iter_Allocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut AllocationProfile_Allocation { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut AllocationProfile_Node { self.__i_.offset(__n) }
}

impl __wrap_iter_Sample_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut AllocationProfile_Sample { self.__i_.offset(__n) }
}

impl __wrap_iter_CompiledWasmModule_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CompiledWasmModule { self.__i_.offset(__n) }
}

impl __wrap_iter_CpuProfileDeoptFrame_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CpuProfileDeoptFrame { self.__i_.offset(__n) }
}

impl __wrap_iter_CpuProfileDeoptInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CpuProfileDeoptInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_ArrayBuffer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_ArrayBuffer { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_String__ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_String_ { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_Script_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut v8_Global_Script_12db9 { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapStatsUpdate_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HeapStatsUpdate { self.__i_.offset(__n) }
}

impl __wrap_iter_line_info_t_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JitCodeEvent_line_info_t { self.__i_.offset(__n) }
}

impl __wrap_iter_Local_Value_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Local_Value { self.__i_.offset(__n) }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MemoryRange { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_407ac {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_StartupData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut StartupData { self.__i_.offset(__n) }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut AddressRegion { self.__i_.offset(__n) }
}

impl __wrap_iter_9b04 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DiscriminatedUnion_f0d8 { self.__i_.offset(__n) }
}

impl __wrap_iter_JSDispatchHandle_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JSDispatchHandle { self.__i_.offset(__n) }
}

impl __wrap_iter_Vector_const_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Vector_const_i8 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_BreakLocation_ptr_d4901 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut crate::src::debug::interface_types::BreakLocation {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmScript_DebugSymbols { self.__i_.offset(__n) }
}

impl __wrap_iter_ParallelItem_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ParallelItem { self.__i_.offset(__n) }
}

impl __wrap_iter_Part_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Part { self.__i_.offset(__n) }
}

impl __wrap_iter_PatternData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PatternData { self.__i_.offset(__n) }
}

impl __wrap_iter_PatternItem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PatternItem { self.__i_.offset(__n) }
}

impl __wrap_iter_SharedFunctionInfoAndCount_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SharedFunctionInfoAndCount { self.__i_.offset(__n) }
}

impl __wrap_iter_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut AllocationCounter_AllocationObserverCounter {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_AllocationTraceNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut AllocationTraceNode { self.__i_.offset(__n) }
}

impl __wrap_iter_FunctionInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut AllocationTracker_FunctionInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_NewCompiledDataForCachedSfi_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_BreakLocation_ptr_0e1bb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BreakLocation { self.__i_.offset(__n) }
}

impl __wrap_iter_Builtin_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Builtin { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinDensitySlot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BuiltinsSorter_BuiltinDensitySlot { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_0c112 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ChunkedStream_u8_Chunk { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_68dd6 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ChunkedStream_u16_Chunk { self.__i_.offset(__n) }
}

impl __wrap_iter_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Cluster { self.__i_.offset(__n) }
}

impl __wrap_iter_CodeCommentEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CodeCommentEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut CodeEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CodeEntryAndPosition { self.__i_.offset(__n) }
}

impl __wrap_iter_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ContextWorklistPair { self.__i_.offset(__n) }
}

impl __wrap_iter_CoverageBlock_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CoverageBlock { self.__i_.offset(__n) }
}

impl __wrap_iter_CoverageFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CoverageFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_CoverageScript_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CoverageScript { self.__i_.offset(__n) }
}

impl __wrap_iter_ContextChainElement_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_DeferredFinalizationJobData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DeferredFinalizationJobData { self.__i_.offset(__n) }
}

impl __wrap_iter_ValueToMaterialize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Deoptimizer_ValueToMaterialize { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_UnresolvedForwardRef_ptr_d9952 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Deserializer_Isolate_UnresolvedForwardRef { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_UnresolvedForwardRef_ptr_96488 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Deserializer_LocalIsolate_UnresolvedForwardRef {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_6fe9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_AccessorInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_54a0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_AccessorPair { self.__i_.offset(__n) }
}

impl __wrap_iter_DirectHandleUnchecked_BigInt_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_BigInt { self.__i_.offset(__n) }
}

impl __wrap_iter_ba1a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_ExposedTrustedObject {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_bf92 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_FeedbackCell { self.__i_.offset(__n) }
}

impl __wrap_iter_d9c0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_FeedbackVector { self.__i_.offset(__n) }
}

impl __wrap_iter_4815 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_FunctionTemplateInfo {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_2a69 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_HeapObject { self.__i_.offset(__n) }
}

impl __wrap_iter_4e6a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_InstructionStream { self.__i_.offset(__n) }
}

impl __wrap_iter_5fd4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_InterceptorInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_9f80 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_InternalizedString { self.__i_.offset(__n) }
}

impl __wrap_iter_ea8d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_JSMessageObject { self.__i_.offset(__n) }
}

impl __wrap_iter_08a7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_JSPromise { self.__i_.offset(__n) }
}

impl __wrap_iter_347a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_JSReceiver { self.__i_.offset(__n) }
}

impl __wrap_iter_DirectHandleUnchecked_Map_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_Map { self.__i_.offset(__n) }
}

impl __wrap_iter_DirectHandleUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_DirectHandleUnchecked_Script_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_Script { self.__i_.offset(__n) }
}

impl __wrap_iter_85e0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_SourceTextModule { self.__i_.offset(__n) }
}

impl __wrap_iter_b176 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_String_ { self.__i_.offset(__n) }
}

impl __wrap_iter_796c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_WasmModuleObject { self.__i_.offset(__n) }
}

impl __wrap_iter_ElementsKind_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ElementsKind { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Edge_ptr_6690c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EmbedderGraphImpl_Edge { self.__i_.offset(__n) }
}

impl __wrap_iter_EntrySourceLocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EntrySourceLocation { self.__i_.offset(__n) }
}

impl __wrap_iter_ExternalPointerSlot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ExternalPointerSlot { self.__i_.offset(__n) }
}

impl __wrap_iter_f452 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FinalizeUnoptimizedCompilationData { self.__i_.offset(__n) }
}

impl __wrap_iter_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Flag { self.__i_.offset(__n) }
}

impl __wrap_iter_FunctionLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut FunctionLiteral { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_CallbackData_ptr_855c7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GCCallbacks_CallbackData { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GCCallbacksInSafepoint_CallbackData { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Node_ptr_ptr_09203 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut GlobalHandles_Node { self.__i_.offset(__n) }
}

impl __wrap_iter_PendingPhantomCallback_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GlobalHandles_PendingPhantomCallback { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_BytecodeArray_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_BytecodeArray { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_Code_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_Code { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_HeapObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_JSFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_JSFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_JSObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_JSObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_JSTypedArray_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_JSTypedArray { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_NativeContext_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_NativeContext { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_PrototypeInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_PrototypeInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_ScopeInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_ScopeInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_Script_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_Script { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_SharedFunctionInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_68ac {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_3ca6 { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut HeapGraphEdge { self.__i_.offset(__n) }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut HeapObjectAllocationTracker { self.__i_.offset(__n) }
}

impl __wrap_iter_EntryInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HeapObjectsMap_EntryInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_TimeInterval_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HeapObjectsMap_TimeInterval { self.__i_.offset(__n) }
}

impl __wrap_iter_IsCompiledScope_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut IsCompiledScope { self.__i_.offset(__n) }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Isolate { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_JsonContinuation_ptr_6af12 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JsonParser_u8_JsonContinuation { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_JsonContinuation_ptr_6ebf2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JsonParser_u16_JsonContinuation { self.__i_.offset(__n) }
}

impl __wrap_iter_JumpInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JumpOptimizationInfo_JumpInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_JumpTableInfoEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JumpTableInfoEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut LargePage { self.__i_.offset(__n) }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut LazyCompileDispatcher_Job { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Array_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Array { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Context_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Context { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Message_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Message { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Module_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Module { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Name_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Name { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Value_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Value { self.__i_.offset(__n) }
}

impl __wrap_iter_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut LogEventListener { self.__i_.offset(__n) }
}

impl __wrap_iter_MachineType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MachineType { self.__i_.offset(__n) }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MemoryPool_PooledVirtualMemory { self.__i_.offset(__n) }
}

impl __wrap_iter_MigrationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut MigrationObserver { self.__i_.offset(__n) }
}

impl __wrap_iter_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut MutablePage { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut crate::src::heap::normal_page::NormalPage {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut NumberFormatSpan { self.__i_.offset(__n) }
}

impl __wrap_iter_ObjectData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ObjectStats_ObjectData { self.__i_.offset(__n) }
}

impl __wrap_iter_InlinedFunctionHolder_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut OptimizedCompilationInfo_InlinedFunctionHolder {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_Declaration_ptr_055f4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParserBase_Parser_DeclarationParsingResult_Declaration {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_Declaration_ptr_69d87 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParserBase_PreParser_DeclarationParsingResult_Declaration {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_PerClientSafepointData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PerClientSafepointData { self.__i_.offset(__n) }
}

impl __wrap_iter_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PinnedObjectEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PooledPage { self.__i_.offset(__n) }
}

impl __wrap_iter_Position_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Position { self.__i_.offset(__n) }
}

impl __wrap_iter_PrivateMember_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PrivateMember { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_ProfileNode_ptr_ptr_c9da1 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ProfileNode { self.__i_.offset(__n) }
}

impl __wrap_iter_ExternalPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_TrustedPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ReadOnlyPage { self.__i_.offset(__n) }
}

impl __wrap_iter_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Scope { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Segment_ptr_a80e7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentedTable_f810_Segment { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Segment_ptr_e5ff9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentedTable_63dc_Segment { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Segment_ptr_34fd3 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentedTable_JSDispatchEntry_536870912_Segment {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_Segment_ptr_da278 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentedTable_6649_Segment { self.__i_.offset(__n) }
}

impl __wrap_iter_Stream_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_41f4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SerializeEmbedderFieldsCallback { self.__i_.offset(__n) }
}

impl __wrap_iter_BackrefLocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Serializer_BackrefLocation { self.__i_.offset(__n) }
}

impl __wrap_iter_SerializableContext_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SnapshotCreatorImpl_SerializableContext { self.__i_.offset(__n) }
}

impl __wrap_iter_SnapshotData_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut SnapshotData { self.__i_.offset(__n) }
}

impl __wrap_iter_SourcePositionInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourcePositionInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourcePositionTable_SourcePositionTuple { self.__i_.offset(__n) }
}

impl __wrap_iter_SourceScopeInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourceScopeInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_SourceScopeUse_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourceScopeUse { self.__i_.offset(__n) }
}

impl __wrap_iter_ConcurrentMajorSweeper_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Sweeper_ConcurrentMajorSweeper { self.__i_.offset(__n) }
}

impl __wrap_iter_ConcurrentMinorSweeper_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Sweeper_ConcurrentMinorSweeper { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_Context_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_Context { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_HeapObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_SharedFunctionInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_WeakArrayList_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_WeakArrayList { self.__i_.offset(__n) }
}

impl __wrap_iter_TaggedImpl_1_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TaggedImpl_1_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_TracedNodeBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TracedNodeBlock { self.__i_.offset(__n) }
}

impl __wrap_iter_ObjectPosition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TranslatedState_ObjectPosition { self.__i_.offset(__n) }
}

impl __wrap_iter_TrustedPointerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TrustedPointerTableEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_TypedSlot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypedSlots_TypedSlot { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_52225 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Utf8ExternalStreamingStream_Chunk { self.__i_.offset(__n) }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Variable { self.__i_.offset(__n) }
}

impl __wrap_iter_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut VirtualMemory { self.__i_.offset(__n) }
}

impl __wrap_iter_MarkingItem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Zone { self.__i_.offset(__n) }
}

impl __wrap_iter_BaselineCompilerTask_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BaselineCompilerTask { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_ff33b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut BasicBlock { self.__i_.offset(__n) }
}

impl __wrap_iter_c557 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut CodeAssemblerExceptionHandlerLabel { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Edge_ptr_3d71d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Edge { self.__i_.offset(__n) }
}

impl __wrap_iter_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut MoveOperands { self.__i_.offset(__n) }
}

impl __wrap_iter_const_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const *mut MoveOperands { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Node_ptr_ptr_d37c7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Node { self.__i_.offset(__n) }
}

impl __wrap_iter_StatsScope_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ZoneStats_StatsScope { self.__i_.offset(__n) }
}

impl __wrap_iter_GeneratorSplitEdge_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GraphBuildingNodeProcessor_GeneratorSplitEdge {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_DeferredCodeInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut DeferredCodeInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_EagerDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut EagerDeoptInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_StackEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_LazyDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut LazyDeoptInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_LoopUsedNodes_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_Node_ptr_ptr_94f77 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut crate::src::maglev::maglev_ir::Node { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_NodeBase_ptr_ptr_f12fb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut NodeBase { self.__i_.offset(__n) }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_VirtualObject_ptr_ptr_4d963 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut VirtualObject { self.__i_.offset(__n) }
}

impl __wrap_iter_BytecodeArgument_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BytecodeArgument { self.__i_.offset(__n) }
}

impl __wrap_iter_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BytecodeArgumentCheck { self.__i_.offset(__n) }
}

impl __wrap_iter_BytecodeArgumentMapping_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BytecodeArgumentMapping { self.__i_.offset(__n) }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CompilationUnitQueues_BigUnit { self.__i_.offset(__n) }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_EntryBuilder_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugSideTableBuilder_EntryBuilder { self.__i_.offset(__n) }
}

impl __wrap_iter_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WeakScriptHandle { self.__i_.offset(__n) }
}

impl __wrap_iter_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CanonicalTypeIndex { self.__i_.offset(__n) }
}

impl __wrap_iter_CustomSectionOffset_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CustomSectionOffset { self.__i_.offset(__n) }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugInfoImpl_CachedDebuggingCode { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Entry_ptr_4991a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugSideTable_Entry { self.__i_.offset(__n) }
}

impl __wrap_iter_Value_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugSideTable_Entry_Value { self.__i_.offset(__n) }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DeserializationUnit { self.__i_.offset(__n) }
}

impl __wrap_iter_GlobalTraceEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GlobalTraceEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut InliningTree { self.__i_.offset(__n) }
}

impl __wrap_iter_LabelInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LabelInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_MemoryTraceEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MemoryTraceEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_ModuleTypeIndex_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ModuleTypeIndex { self.__i_.offset(__n) }
}

impl __wrap_iter_Line_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MultiLineStringBuilder_Line { self.__i_.offset(__n) }
}

impl __wrap_iter_CodeSpaceData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut NativeModule_CodeSpaceData { self.__i_.offset(__n) }
}

impl __wrap_iter_RecGroup_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut OffsetsProvider_RecGroup { self.__i_.offset(__n) }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut UnpublishedWasmCode { self.__i_.offset(__n) }
}

impl __wrap_iter_ValueType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ValueType { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut WasmCode { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmCompilationResult_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmCompilationResult { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmCompilationUnit { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmDataSegment_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmDataSegment { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmElemSegment_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmElemSegment { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmExport { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmFunctionBuilder_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut WasmFunctionBuilder { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmGlobal { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmImport_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmImport { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmInitExpr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmInitExpr { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmMemory_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmMemory { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmStringRefLiteral_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmStringRefLiteral { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmTable_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmTable { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmTag_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmTag { self.__i_.offset(__n) }
}

impl __wrap_iter_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WellKnownImport { self.__i_.offset(__n) }
}

impl __wrap_iter_ExportData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ExportData { self.__i_.offset(__n) }
}

impl __wrap_iter_0029 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_1f38 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DefaultForegroundTaskRunner_DelayedEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_WorkerThread_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Sampler { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Segment_ptr_45276 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ErrorSupport_Segment { self.__i_.offset(__n) }
}

impl __wrap_iter_EnvelopeEncoder_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EnvelopeEncoder { self.__i_.offset(__n) }
}

impl __wrap_iter_EntryMirror_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EntryMirror { self.__i_.offset(__n) }
}

impl __wrap_iter_InternalPropertyMirror_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InternalPropertyMirror { self.__i_.offset(__n) }
}

impl __wrap_iter_PrivatePropertyMirror_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PrivatePropertyMirror { self.__i_.offset(__n) }
}

impl __wrap_iter_PropertyMirror_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PropertyMirror { self.__i_.offset(__n) }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut String16 { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut V8ProfilerAgentImpl_ProfileDescriptor { self.__i_.offset(__n) }
}

impl __wrap_iter_V8StackFrame_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut V8StackFrame { self.__i_.offset(__n) }
}

impl __wrap_iter_V8StackTraceId_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut V8StackTraceId { self.__i_.offset(__n) }
}

impl __wrap_iter_ContainerState_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ValueParserHandler_ContainerState { self.__i_.offset(__n) }
}

impl __wrap_iter_DictionaryValue_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut DictionaryValue { self.__i_.offset(__n) }
}

impl __wrap_iter_fn_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut rt::c_void { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Entry_ptr_f5c0d {
    #[inline]
    pub unsafe fn new(__x: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Entry_ptr_8e023 {
    #[inline]
    pub unsafe fn new(__x: *mut FastIterateArray_Entry) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Entry_ptr_40c1e {
    #[inline]
    pub unsafe fn new(__x: *mut SwissNameDictionary_Rehash_Isolate_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LoopHeader_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RawMachineAssembler_MakeReschedulable_LoopHeader) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StackTraceDebugDetails_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StackTraceDebugDetails) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_i8_ptr_ptr_4b6f7 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_8ef6d(__x: *mut i8) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_u16_ptr_ef728 {
    #[inline]
    pub unsafe fn new(__x: *mut u16) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_i8_ptr_ptr_b91bf {
    #[inline]
    pub unsafe fn new(__x: *mut *const i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_4ee0c(__x: *const i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const i8) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_u16_ptr_b5047 {
    #[inline]
    pub unsafe fn new(__x: *const u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0ecf {
    #[inline]
    pub unsafe fn new(__x: *const BasicPersistent_MicrotaskQueue_1c92) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const HeapObjectHeader) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const HeapObjectHeader) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *const f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Locale_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Locale) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7d33 {
    #[inline]
    pub unsafe fn new(__x: *const pair_b633) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_56e2 {
    #[inline]
    pub unsafe fn new(__x: *const pair_const_void_ptr_const_void_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_i32_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6549 {
    #[inline]
    pub unsafe fn new(__x: *const pair_span_const_u8_span_const_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bf30 {
    #[inline]
    pub unsafe fn new(__x: *const pair_span_const_u8_f2cd) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5547 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_5423f) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1158 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_1a949) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7cd1 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_f376f) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_90f4 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_220ec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_93dc {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_1bc98) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9fa1 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_span_const_u8_member_022b3) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_f144a(__x: *const pair_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_u32_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_u32_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_171c {
    #[inline]
    pub unsafe fn new(__x: *const pair_u32_WellKnownImport) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_fn_void_ptr_0232b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2f3a {
    #[inline]
    pub unsafe fn new(__x: *const pair_JSDispatchHandle_u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b8d3 {
    #[inline]
    pub unsafe fn new(__x: *const pair_Literal_ptr_f5fa) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3c88 {
    #[inline]
    pub unsafe fn new(__x: *const pair_Literal_ptr_7e99) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_fn_void_ptr_b2c61) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_pair_fn_void_ptr_77475) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn new(__x: *const shared_ptr_StackFrame) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1b8f {
    #[inline]
    pub unsafe fn new(__x: *const shared_ptr_V8DebuggerScript) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_97998(__x: *const string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_string_view_ptr {
    #[inline]
    pub unsafe fn new(__x: *const string_view) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_22d8 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_const_i8_ptr_601b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2a72 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_const_i8_ptr_0dbc) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_CpuProfile) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9143 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_HeapSnapshot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_QueueImpl_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_QueueImpl) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ab39 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_BreakLocation) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_unique_ptr_CallFrame_ptr_c3911 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_CallFrame_bd9ae) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_968f {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_DebugSymbols) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Location_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Location) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ca64 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_ResolvedBreakpoint) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Scope_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Scope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_SearchMatch_ptr {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_SearchMatch_f5056) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3e44 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SamplingHeapProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bab4 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SamplingHeapProfileSample) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_29e1 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_CoverageRange) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e59b {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_FunctionCoverage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5b51 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_PositionTickInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_ProfileNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_ProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9944 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_ScriptCoverage) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_unique_ptr_CallFrame_ptr_71b30 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_CallFrame_2b440) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6d9a {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_EntryPreview) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_48a4 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_InternalPropertyDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2cbb {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_PrivatePropertyDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f40e {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_PropertyDescriptor_dfb65) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2b95 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_PropertyPreview) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8073 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_RemoteObject_46b3c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Domain_ptr {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_unique_ptr_Domain_886c1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6836 {
    #[inline]
    pub unsafe fn new(__x: *const unordered_map_9342) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *const u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const usize) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn new(__x: *const u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Allocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AllocationProfile_Allocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Sample_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AllocationProfile_Sample) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CpuProfileDeoptInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CpuProfileDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CpuProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const CpuProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Local_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Local_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_AddressRegion_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AddressRegion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_769d {
    #[inline]
    pub unsafe fn new(__x: *const DiscriminatedUnion_f0d8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e13a {
    #[inline]
    pub unsafe fn new(__x: *mut *const TemplateHashMapEntry_d008) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FlagMetadata_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FlagMetadata) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_OptionData_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OptionData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Part_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Part) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PatternData_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PatternData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PatternItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PatternItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PatternMap_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PatternMap) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ValueAndType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ValueAndType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_021d {
    #[inline]
    pub unsafe fn new(__x: *const AllocationCounter_AllocationObserverCounter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BreakLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BreakLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CodeEntryAndPosition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ContextWorklistPair) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CoverageBlock_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CoverageBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DirectHandle_Name_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DirectHandle_Name) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Edge_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EmbedderGraphImpl_Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ExternalPointerTag_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ExternalPointerTag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bc1b {
    #[inline]
    pub unsafe fn new(__x: *const FinalizeUnoptimizedCompilationData) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_CallbackData_ptr_1bb05 {
    #[inline]
    pub unsafe fn new(__x: *const GCCallbacks_CallbackData) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_CallbackData_ptr_0e9ab {
    #[inline]
    pub unsafe fn new(__x: *const GCCallbacksInSafepoint_CallbackData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EntryInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const HeapObjectsMap_EntryInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TimeInterval_ptr {
    #[inline]
    pub unsafe fn new(__x: *const HeapObjectsMap_TimeInterval) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_JsonContinuation_ptr_25afb {
    #[inline]
    pub unsafe fn new(__x: *const JsonParser_u8_JsonContinuation) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_JsonContinuation_ptr_66f08 {
    #[inline]
    pub unsafe fn new(__x: *const JsonParser_u16_JsonContinuation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PinnedObjectEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PooledPage_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PooledPage) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_ProfileNode_ptr_ptr_4eaf1 {
    #[inline]
    pub unsafe fn new(__x: *mut *const ProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_283d {
    #[inline]
    pub unsafe fn new(__x: *const ReadOnlyArtifacts_ExternalPointerRegistryEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9b36 {
    #[inline]
    pub unsafe fn new(__x: *const ReadOnlyArtifacts_TrustedPointerRegistryEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SourcePositionInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SourcePositionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SourcePositionTable_SourcePositionTuple) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Tagged_HeapObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *const VirtualMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_XMMRegister_ptr {
    #[inline]
    pub unsafe fn new(__x: *const XMMRegister) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CompilationDependency_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const CompilationDependency) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OpIndex) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Kind_ptr_15281 {
    #[inline]
    pub unsafe fn new(__x: *const Simd128BinopOp_Kind) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Kind_ptr_d300a {
    #[inline]
    pub unsafe fn new(__x: *const Simd128UnaryOp_Kind) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_NodeBase_ptr_ptr_f4c36 {
    #[inline]
    pub unsafe fn new(__x: *mut *const NodeBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const StraightForwardRegisterAllocator_SpillSlotInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_VirtualObject_ptr_ptr_3da8b {
    #[inline]
    pub unsafe fn new(__x: *mut *const VirtualObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BytecodeArgumentCheck) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Value_ptr_f3f47 {
    #[inline]
    pub unsafe fn new(__x: *const Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NameMap_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NameMap) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CanonicalTypeIndex) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Value_ptr_961c9 {
    #[inline]
    pub unsafe fn new(__x: *const ConstantExpressionInterface_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DebugInfoImpl_CachedDebuggingCode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DebugSideTable_Entry) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Value_ptr_6149b {
    #[inline]
    pub unsafe fn new(__x: *const DebugSideTable_Entry_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ModuleTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ModuleTypeIndex) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CodeSpaceData_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NativeModule_CodeSpaceData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ValueType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmDataSegment_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmDataSegment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmExport_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmExport) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmGlobal) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmImport_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmImport) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_String16_ptr {
    #[inline]
    pub unsafe fn new(__x: *const String16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn new(__x: *const V8ProfilerAgentImpl_ProfileDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CustomSpaceIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CustomSpaceIndex) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PageStatistics_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HeapStatistics_PageStatistics) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SpaceStatistics_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HeapStatistics_SpaceStatistics) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SweepingState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SweepingState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SweptPageState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SweepingState_SweptPageState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut BasePage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BasePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut BasePage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_eba5 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicPersistent_MicrotaskQueue_1c92) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FreeList_Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut FreeList_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Entry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut FreeList_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut HeapBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut HeapBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MoveListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut MoveListener) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_07381 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut NormalPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut NormalPageSpace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NormalPageSpace_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut NormalPageSpace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PageMemoryRegion_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut PageMemoryRegion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PageMemoryRegion_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut PageMemoryRegion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PersistentNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PersistentNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PreFinalizer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AllocationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut StatsCollector_AllocationObserver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9cd7 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Sweeper_SweepingOnMutatorThreadObserver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2ef9 {
    #[inline]
    pub unsafe fn new(__x: *const *mut Sweeper_SweepingOnMutatorThreadObserver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut f32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Local_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Worklist_Tagged_HeapObject_64_Local) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Locale_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Locale) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MeasureUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MeasureUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_UnicodeString_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut UnicodeString) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut isize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4a73 {
    #[inline]
    pub unsafe fn new(__x: *mut __map_const_iterator_c9b9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_68d0 {
    #[inline]
    pub unsafe fn new(__x: *mut __map_const_iterator_2e1c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter___state_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut __state_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i8_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i8_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_const_i8_ptr_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_14cf {
    #[inline]
    pub unsafe fn new(__x: *mut pair_const_void_ptr_const_void_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i32_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i32_Label_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_Label_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i32_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_ValueNode_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_i32_String16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_String16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6c9e {
    #[inline]
    pub unsafe fn new(__x: *mut pair_9527) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d26a {
    #[inline]
    pub unsafe fn new(__x: *mut pair_shared_ptr_NativeModule_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0d59 {
    #[inline]
    pub unsafe fn new_pair_span_const_u8_span_const_u8_ptr(__x: *mut pair_span_const_u8_span_const_u8) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_ed40 {
    #[inline]
    pub unsafe fn new_pair_span_const_u8_f2cd_ptr(__x: *mut pair_span_const_u8_f2cd) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_c9a27(__x: *mut pair_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_CallTargetVector_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_CallTargetVector) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c710 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9327 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_WellKnownImport) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_pair_fn_void_ptr_0232b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_usize_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_usize_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_usize_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_usize_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_usize_NormalPage_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b7e4 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Global_Context_const_i8_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_JSDispatchHandle_u16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_JSDispatchHandle_u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Builtin_JSEntryStub_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_cfea {
    #[inline]
    pub unsafe fn new(__x: *mut pair_DirectHandle_String__f64_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ee99 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Node_ptr_PendingPhantomCallback) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f261 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_41d9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_db74 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Handle_Object_Handle_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f307 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_a11d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_29dd {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Handle_String__Handle_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c4da {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Literal_ptr_f5fa) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_48fb {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Literal_ptr_7e99) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_MutablePage_ptr_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_MutablePage_ptr_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0438 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_ParallelWorkItem_MutablePage_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ffc0 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Variable_ptr_Variable_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_VariableProxy_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_VariableProxy_ptr_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_ArchInstResource_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_ArchInstResource_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2cb0 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_String16_5977) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_pair_fn_void_ptr_b2c61) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_pair_fn_void_ptr_77475) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_a12b1 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_BackingStore_e6e27) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_Global_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_Global_Value) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_BackingStore_908c5) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_NativeModule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_SectionBuffer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_SectionBuffer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_AsyncStackTrace_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_AsyncStackTrace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_StackFrame_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_StackFrame) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_V8DebuggerScript) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_span_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut span_const_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_cb8e8(__x: *mut string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_string_view_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut string_view) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_thread_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut thread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_u32_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_u32_u32_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_Flag_ptr_Flag_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7055 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_Tagged_HeapObject_SlotType_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_i8_array_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_i8_array) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_BaseSpace_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_BaseSpace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2ed5 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_array_PersistentNode_256) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_Task_abff1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_ParallelItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ParallelItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_TaskState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_TaskState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_CpuProfile_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CpuProfile) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Evacuator_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Evacuator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_HeapSnapshot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Scavenger_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Scavenger) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_BlockVector_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_BlockVector) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_56fd {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_TurbofanCompilationJob) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_UpdatingItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_UpdatingItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_QueueImpl_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_QueueImpl) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_AsyncCompileJob_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_AsyncCompileJob) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_a013 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CompilationEventCallback) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_StackMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_StackMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_WasmCode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_WorkerThread_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_WorkerThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_V8DebuggerScript_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_V8DebuggerScript) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Inspectable) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_7f165 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_SearchMatch_25ae3) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_BreakLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_BreakLocation) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_CallFrame_ptr_89c17 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_CallFrame_bd9ae) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_DebugSymbols) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Location_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Location) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_LocationRange_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_LocationRange) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3afa {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ResolvedBreakpoint) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Scope_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Scope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_ScriptPosition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ScriptPosition) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_SearchMatch_ptr_c6b32 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_SearchMatch_f5056) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5ddc {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CollectGarbageCallback) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d7e2 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SamplingHeapProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ab78 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SamplingHeapProfileSample) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_CoverageRange_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CoverageRange) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_FunctionCoverage_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_FunctionCoverage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_PositionTickInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_PositionTickInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_ProfileNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_ScriptCoverage_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ScriptCoverage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_CallArgument_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CallArgument) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_CallFrame_ptr_dc601 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_CallFrame_2b440) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_EntryPreview_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_EntryPreview) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b67f {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_InternalPropertyDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d7e5 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_PrivatePropertyDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8fa0 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_PropertyPreview) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_RemoteObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_RemoteObject_46b3c) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_Domain_ptr_1db59 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_Domain_c2cac) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_unique_ptr_Domain_ptr_c7afd {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_unique_ptr_Domain_886c1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7c1e {
    #[inline]
    pub unsafe fn new(__x: *mut unordered_map_9342) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_545b {
    #[inline]
    pub unsafe fn new(__x: *mut variant_HistogramUpdate_4b84) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Part_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Part) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_ValueType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_weak_ptr_NativeModule_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut weak_ptr_NativeModule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn new_u32_ptr(__x: *mut u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_usize_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut usize) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn new(__x: *mut u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Allocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AllocationProfile_Allocation) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut AllocationProfile_Node) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_e16e5 {
    #[inline]
    pub unsafe fn new(__x: *const *mut AllocationProfile_Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Sample_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AllocationProfile_Sample) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CompiledWasmModule_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CompiledWasmModule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CpuProfileDeoptFrame_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CpuProfileDeoptFrame) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CpuProfileDeoptInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CpuProfileDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_ArrayBuffer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_ArrayBuffer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_String__ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_String_) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_Script_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut v8_Global_Script_12db9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapStatsUpdate_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HeapStatsUpdate) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_line_info_t_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JitCodeEvent_line_info_t) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Local_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Local_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MaybeLocal_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MaybeLocal_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MemoryRange) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Chunk_ptr_407ac {
    #[inline]
    pub unsafe fn new(__x: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StartupData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StartupData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AddressRegion_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AddressRegion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9b04 {
    #[inline]
    pub unsafe fn new(__x: *mut DiscriminatedUnion_f0d8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JSDispatchHandle_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JSDispatchHandle) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Vector_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Vector_const_i8) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_BreakLocation_ptr_d4901 {
    #[inline]
    pub unsafe fn new(__x: *mut crate::src::debug::interface_types::BreakLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DebugSymbols_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmScript_DebugSymbols) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ParallelItem_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ParallelItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Part_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Part) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PatternData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PatternData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PatternItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PatternItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PatternMap_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PatternMap) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SharedFunctionInfoAndCount_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SharedFunctionInfoAndCount) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AllocationObserverCounter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AllocationCounter_AllocationObserverCounter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AllocationTraceNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut AllocationTraceNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bdb1 {
    #[inline]
    pub unsafe fn new(__x: *const *mut AllocationTraceNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FunctionInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut AllocationTracker_FunctionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FunctionInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut AllocationTracker_FunctionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NewCompiledDataForCachedSfi_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_BreakLocation_ptr_0e1bb {
    #[inline]
    pub unsafe fn new(__x: *mut BreakLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Builtin_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Builtin) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinDensitySlot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BuiltinsSorter_BuiltinDensitySlot) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Chunk_ptr_0c112 {
    #[inline]
    pub unsafe fn new(__x: *mut ChunkedStream_u8_Chunk) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Chunk_ptr_68dd6 {
    #[inline]
    pub unsafe fn new(__x: *mut ChunkedStream_u16_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Cluster_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Cluster) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CodeCommentEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CodeCommentEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut CodeEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CodeEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut CodeEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CodeEntryAndPosition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CodeEntryAndPosition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ContextWorklistPair_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ContextWorklistPair) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CoverageBlock_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CoverageBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CoverageFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CoverageFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CoverageScript_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CoverageScript) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ContextChainElement_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DebugEvaluate_ContextBuilder_ContextChainElement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DeferredFinalizationJobData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DeferredFinalizationJobData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ValueToMaterialize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Deoptimizer_ValueToMaterialize) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_UnresolvedForwardRef_ptr_d9952 {
    #[inline]
    pub unsafe fn new(__x: *mut Deserializer_Isolate_UnresolvedForwardRef) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_UnresolvedForwardRef_ptr_96488 {
    #[inline]
    pub unsafe fn new(__x: *mut Deserializer_LocalIsolate_UnresolvedForwardRef) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DirectHandle_Map_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandle_Map) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6fe9 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_AccessorInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_54a0 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_AccessorPair) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DirectHandleUnchecked_BigInt_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_BigInt) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ba1a {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_ExposedTrustedObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bf92 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_FeedbackCell) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d9c0 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_FeedbackVector) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4815 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_FunctionTemplateInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2a69 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_HeapObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4e6a {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_InstructionStream) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5fd4 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_InterceptorInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9f80 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_InternalizedString) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ea8d {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_JSMessageObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_08a7 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_JSPromise) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_347a {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_JSReceiver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DirectHandleUnchecked_Map_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_Map) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DirectHandleUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DirectHandleUnchecked_Script_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_Script) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_85e0 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_SourceTextModule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b176 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_String_) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_796c {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_WasmModuleObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ElementsKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ElementsKind) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Edge_ptr_6690c {
    #[inline]
    pub unsafe fn new(__x: *mut EmbedderGraphImpl_Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EntrySourceLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EntrySourceLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExternalPointerSlot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ExternalPointerSlot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f452 {
    #[inline]
    pub unsafe fn new(__x: *mut FinalizeUnoptimizedCompilationData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Flag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Flag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FunctionLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut FunctionLiteral) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_CallbackData_ptr_855c7 {
    #[inline]
    pub unsafe fn new(__x: *mut GCCallbacks_CallbackData) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    #[inline]
    pub unsafe fn new(__x: *mut GCCallbacksInSafepoint_CallbackData) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Node_ptr_ptr_09203 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut GlobalHandles_Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PendingPhantomCallback_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GlobalHandles_PendingPhantomCallback) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_BytecodeArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_BytecodeArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_Code_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_Code) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_HeapObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_HeapObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_JSFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_JSFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_JSObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_JSObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_JSTypedArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_JSTypedArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_NativeContext_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_NativeContext) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_PrototypeInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_PrototypeInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_ScopeInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_ScopeInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_Script_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_Script) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_SharedFunctionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_68ac {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_3ca6) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut HeapGraphEdge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_dceb {
    #[inline]
    pub unsafe fn new(__x: *mut *mut HeapObjectAllocationTracker) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EntryInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HeapObjectsMap_EntryInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TimeInterval_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HeapObjectsMap_TimeInterval) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ICInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ICInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_IsCompiledScope_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut IsCompiledScope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Isolate) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_JsonContinuation_ptr_6af12 {
    #[inline]
    pub unsafe fn new(__x: *mut JsonParser_u8_JsonContinuation) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_JsonContinuation_ptr_6ebf2 {
    #[inline]
    pub unsafe fn new(__x: *mut JsonParser_u16_JsonContinuation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JumpInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JumpOptimizationInfo_JumpInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JumpTableInfoEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JumpTableInfoEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LargePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut LargePage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Job_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut LazyCompileDispatcher_Job) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Array_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Array) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Context_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Context) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Message_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Message) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Name_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Name) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LocalUnchecked_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LocalUnchecked_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut LogEventListener) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_LogEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut LogEventListener) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MachineType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MachineType) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Entry_ptr_d80c0 {
    #[inline]
    pub unsafe fn new(__x: *mut MemoryChunkLiveBytesMap_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PooledVirtualMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MemoryPool_PooledVirtualMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MigrationObserver_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut MigrationObserver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut MutablePage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MutablePage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut MutablePage) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    #[inline]
    pub unsafe fn new(__x: *mut *mut crate::src::heap::normal_page::NormalPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NormalPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut crate::src::heap::normal_page::NormalPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NumberFormatSpan) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ObjectData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ObjectStats_ObjectData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InlinedFunctionHolder_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut OptimizedCompilationInfo_InlinedFunctionHolder) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Declaration_ptr_055f4 {
    #[inline]
    pub unsafe fn new(__x: *mut ParserBase_Parser_DeclarationParsingResult_Declaration) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Declaration_ptr_69d87 {
    #[inline]
    pub unsafe fn new(__x: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_PerClientSafepointData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PerClientSafepointData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PinnedObjectEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PinnedObjectEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PooledPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Position_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Position) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PrivateMember_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PrivateMember) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_ProfileNode_ptr_ptr_c9da1 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExternalPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TrustedPointerRegistryEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ReadOnlyPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut ReadOnlyPage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Scope) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Segment_ptr_a80e7 {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentedTable_f810_Segment) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Segment_ptr_e5ff9 {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentedTable_63dc_Segment) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Segment_ptr_34fd3 {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentedTable_JSDispatchEntry_536870912_Segment) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Segment_ptr_da278 {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentedTable_6649_Segment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Stream_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentsIterator_Segment_CompactionResult_Stream) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_41f4 {
    #[inline]
    pub unsafe fn new(__x: *mut SerializeEmbedderFieldsCallback) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BackrefLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Serializer_BackrefLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SerializableContext_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotCreatorImpl_SerializableContext) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SnapshotData_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SnapshotData_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut SnapshotData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourcePositionInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourcePositionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourcePositionTuple_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourcePositionTable_SourcePositionTuple) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourceScopeInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourceScopeInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourceScopeUse_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourceScopeUse) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InterruptLevel_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StackGuard_InterruptLevel) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StubCache_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut StubCache) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ConcurrentMajorSweeper_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Sweeper_ConcurrentMajorSweeper) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ConcurrentMinorSweeper_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Sweeper_ConcurrentMinorSweeper) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_Context_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_Context) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_HeapObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_HeapObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_SharedFunctionInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_SharedFunctionInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_WeakArrayList_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_WeakArrayList) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TaggedImpl_1_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TaggedImpl_1_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TracedNodeBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TracedNodeBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ObjectPosition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TranslatedState_ObjectPosition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TrustedPointerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TrustedPointerTableEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypedSlot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypedSlots_TypedSlot) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Chunk_ptr_52225 {
    #[inline]
    pub unsafe fn new(__x: *mut Utf8ExternalStreamingStream_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_VirtualMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut VirtualMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MarkingItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Zone) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Zone_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Zone) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BaselineCompilerTask_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BaselineCompilerTask) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_ff33b {
    #[inline]
    pub unsafe fn new(__x: *mut *mut BasicBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut BasicBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn new_CaseInfo_ptr(__x: *mut CaseInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c557 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut CodeAssemblerExceptionHandlerLabel) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Edge_ptr_3d71d {
    #[inline]
    pub unsafe fn new(__x: *mut Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut MoveOperands) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut MoveOperands) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Node_ptr_ptr_d37c7 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Node) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_0b575 {
    #[inline]
    pub unsafe fn new(__x: *const *mut Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StatsScope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ZoneStats_StatsScope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GeneratorSplitEdge_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DeferredCodeInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut DeferredCodeInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EagerDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut EagerDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EagerDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut EagerDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StackEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LazyDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut LazyDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_LazyDeoptInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut LazyDeoptInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LoopUsedNodes_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Node_ptr_ptr_94f77 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut crate::src::maglev::maglev_ir::Node) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_NodeBase_ptr_ptr_f12fb {
    #[inline]
    pub unsafe fn new(__x: *mut *mut NodeBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NodeBase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut NodeBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SpillSlotInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StraightForwardRegisterAllocator_SpillSlotInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut SubgraphBase_3fd1_Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ValueNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ValueNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut ValueNode) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_VirtualObject_ptr_ptr_4d963 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut VirtualObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BytecodeArgument_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BytecodeArgument) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BytecodeArgumentCheck_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BytecodeArgumentCheck) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BytecodeArgumentMapping_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BytecodeArgumentMapping) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BigUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CompilationUnitQueues_BigUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NonblockingPriorityUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CompilationUnitQueues_NonblockingPriorityUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EntryBuilder_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DebugSideTableBuilder_EntryBuilder) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WeakScriptHandle_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WeakScriptHandle) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CanonicalTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CanonicalTypeIndex) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CustomSectionOffset_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CustomSectionOffset) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DebugInfoImpl_CachedDebuggingCode) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Entry_ptr_4991a {
    #[inline]
    pub unsafe fn new(__x: *mut DebugSideTable_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DebugSideTable_Entry_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DeserializationUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GlobalTraceEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GlobalTraceEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InliningTree_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut InliningTree) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LabelInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LabelInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LiftoffVarState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MemoryTraceEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MemoryTraceEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ModuleTypeIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ModuleTypeIndex) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Line_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MultiLineStringBuilder_Line) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CodeSpaceData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NativeModule_CodeSpaceData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RecGroup_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut OffsetsProvider_RecGroup) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_UnpublishedWasmCode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut UnpublishedWasmCode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ValueType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut WasmCode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmCompilationResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmCompilationResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmCompilationUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmCompilationUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmDataSegment_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmDataSegment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmElemSegment_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmElemSegment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn new_WasmExport_ptr(__x: *mut WasmExport) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmFunctionBuilder_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut WasmFunctionBuilder) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmGlobal) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmImport_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmImport) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmInitExpr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmInitExpr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmMemory_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmMemory) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmStringRefLiteral_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmStringRefLiteral) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmTable_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmTable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmTag_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmTag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WellKnownImport_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WellKnownImport) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExportData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ExportData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0029 {
    #[inline]
    pub unsafe fn new(__x: *mut GarbageCollectionFullMainThreadIncrementalMark) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1f38 {
    #[inline]
    pub unsafe fn new(__x: *mut GarbageCollectionFullMainThreadIncrementalSweep) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DelayedEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DefaultForegroundTaskRunner_DelayedEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WorkerThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Sampler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Sampler) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Segment_ptr_45276 {
    #[inline]
    pub unsafe fn new(__x: *mut ErrorSupport_Segment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EnvelopeEncoder_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnvelopeEncoder) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EntryMirror_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EntryMirror) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InternalPropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InternalPropertyMirror) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PrivatePropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PrivatePropertyMirror) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PropertyMirror_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PropertyMirror) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_String16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut String16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_HeapSnapshotTask_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ProfileDescriptor_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut V8ProfilerAgentImpl_ProfileDescriptor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_V8StackFrame_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut V8StackFrame) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_V8StackTraceId_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut V8StackTraceId) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_V8URLBreakpoint_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut V8URLBreakpoint) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ContainerState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ValueParserHandler_ContainerState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DictionaryValue_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut DictionaryValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_fn_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_const_fn_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut rt::c_void) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_unique_ptr_Task_ptr_ref(
    p1: __wrap_iter_unique_ptr_Task_ptr,
    p2: __wrap_iter_unique_ptr_Task_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_a013_ref(p1: __wrap_iter_a013, p2: __wrap_iter_a013) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_c486d(
    p1: __Cr___wrap_iter_Chunk_ptr_0c112,
    p2: __Cr___wrap_iter_Chunk_ptr_0c112,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Value_ptr_ref(p1: __wrap_iter_Value_ptr, p2: __wrap_iter_Value_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_08f34(
    p1: __Cr___wrap_iter_const_Value_ptr_961c9,
    p2: __Cr___wrap_iter_const_Value_ptr_961c9,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_u8_ptr_ref(p1: __wrap_iter_const_u8_ptr, p2: __wrap_iter_const_u8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_NormalPage_ptr_ptr_ref(
    p1: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
    p2: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_NormalPageSpace_ptr_ptr_ref(
    p1: __wrap_iter_const_NormalPageSpace_ptr_ptr,
    p2: __wrap_iter_const_NormalPageSpace_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_f64_ptr_ref(
    p1: __wrap_iter_const_f64_ptr,
    p2: __wrap_iter_const_f64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_CodeCommentEntry_ptr_ref(
    p1: __wrap_iter_CodeCommentEntry_ptr,
    p2: __wrap_iter_CodeCommentEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_u8_ptr_ref(p1: __wrap_iter_u8_ptr, p2: __wrap_iter_u8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_EntryInfo_ptr_ref(
    p1: __wrap_iter_const_EntryInfo_ptr,
    p2: __wrap_iter_const_EntryInfo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_DeserializationUnit_ptr_ref(
    p1: __wrap_iter_DeserializationUnit_ptr,
    p2: __wrap_iter_DeserializationUnit_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_String16_ptr_ref(p1: __wrap_iter_String16_ptr, p2: __wrap_iter_String16_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_AllocationObserverCounter_ptr_ref(
    p1: __wrap_iter_AllocationObserverCounter_ptr,
    p2: __wrap_iter_AllocationObserverCounter_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_BytecodeArray_ptr_ref(
    p1: __wrap_iter_Handle_BytecodeArray_ptr,
    p2: __wrap_iter_Handle_BytecodeArray_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_7cd1_ref(p1: __wrap_iter_7cd1, p2: __wrap_iter_7cd1) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_ed40_ref(p1: __wrap_iter_ed40, p2: __wrap_iter_ed40) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_LocalUnchecked_Array_ptr_ref(
    p1: __wrap_iter_LocalUnchecked_Array_ptr,
    p2: __wrap_iter_LocalUnchecked_Array_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_SpillSlotInfo_ptr_ref(
    p1: __wrap_iter_SpillSlotInfo_ptr,
    p2: __wrap_iter_SpillSlotInfo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_7d33_ref(p1: __wrap_iter_7d33, p2: __wrap_iter_7d33) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Job_ptr_ptr_ref(p1: __wrap_iter_Job_ptr_ptr, p2: __wrap_iter_Job_ptr_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ContextChainElement_ptr_ref(
    p1: __wrap_iter_ContextChainElement_ptr,
    p2: __wrap_iter_ContextChainElement_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_9b81_ref(p1: __wrap_iter_9b81, p2: __wrap_iter_9b81) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Isolate_ptr_ptr_ref(
    p1: __wrap_iter_Isolate_ptr_ptr,
    p2: __wrap_iter_Isolate_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_bf30_ref(p1: __wrap_iter_bf30, p2: __wrap_iter_bf30) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_fn_ptr_ref(p1: __wrap_iter_fn_ptr, p2: __wrap_iter_fn_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_54a0_ref(p1: __wrap_iter_54a0, p2: __wrap_iter_54a0) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_shared_ptr_StackFrame_ptr_ref(
    p1: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    p2: __wrap_iter_const_shared_ptr_StackFrame_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_85e0_ref(p1: __wrap_iter_85e0, p2: __wrap_iter_85e0) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_string_string_ptr_ref(
    p1: __wrap_iter_const_pair_string_string_ptr,
    p2: __wrap_iter_const_pair_string_string_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_AllocationObserver_ptr_ptr_ref(
    p1: __wrap_iter_const_AllocationObserver_ptr_ptr,
    p2: __wrap_iter_const_AllocationObserver_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_u32_ptr_ref(
    p1: __wrap_iter_const_u32_ptr,
    p2: __wrap_iter_const_u32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_AddressRegion_ptr_ref(
    p1: __wrap_iter_AddressRegion_ptr,
    p2: __wrap_iter_AddressRegion_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Stream_ptr_ref(p1: __wrap_iter_Stream_ptr, p2: __wrap_iter_Stream_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_eea29(
    p1: __Cr___wrap_iter_const_u16_ptr_b5047,
    p2: __Cr___wrap_iter_const_u16_ptr_b5047,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_WasmExport_ptr_ref(
    p1: __wrap_iter_WasmExport_ptr,
    p2: __wrap_iter_WasmExport_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_56e2_ref(p1: __wrap_iter_56e2, p2: __wrap_iter_56e2) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PooledPage_ptr_ref(
    p1: __wrap_iter_const_PooledPage_ptr,
    p2: __wrap_iter_const_PooledPage_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SourcePositionTuple_ptr_ref(
    p1: __wrap_iter_const_SourcePositionTuple_ptr,
    p2: __wrap_iter_const_SourcePositionTuple_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_VirtualMemory_ptr_ref(
    p1: __wrap_iter_const_VirtualMemory_ptr,
    p2: __wrap_iter_const_VirtualMemory_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_2228_ref(p1: __wrap_iter_2228, p2: __wrap_iter_2228) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BasePage_ptr_ptr_ref(
    p1: __wrap_iter_const_BasePage_ptr_ptr,
    p2: __wrap_iter_const_BasePage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_f64_ptr_ref(p1: __wrap_iter_f64_ptr, p2: __wrap_iter_f64_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_AllocationObserver_ptr_ptr_ref(
    p1: __wrap_iter_AllocationObserver_ptr_ptr,
    p2: __wrap_iter_AllocationObserver_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Entry_ptr_ptr_ref(
    p1: __wrap_iter_const_Entry_ptr_ptr,
    p2: __wrap_iter_const_Entry_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_0d59_ref(p1: __wrap_iter_0d59, p2: __wrap_iter_0d59) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_2d91e(
    p1: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    p2: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_171c_ref(p1: __wrap_iter_171c, p2: __wrap_iter_171c) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_021d, p2: __wrap_iter_021d) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_CaseInfo_ptr_ref(p1: __wrap_iter_CaseInfo_ptr, p2: __wrap_iter_CaseInfo_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Node_ptr_ptr_ref(
    p1: __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
    p2: __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Cluster_ptr_ptr_ref(
    p1: __wrap_iter_Cluster_ptr_ptr,
    p2: __wrap_iter_Cluster_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_BigUnit_ptr_ref(p1: __wrap_iter_BigUnit_ptr, p2: __wrap_iter_BigUnit_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_dceb_ref(p1: __wrap_iter_dceb, p2: __wrap_iter_dceb) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_2cb0_ref(p1: __wrap_iter_2cb0, p2: __wrap_iter_2cb0) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Job_ptr_ptr_ref(
    p1: __wrap_iter_const_Job_ptr_ptr,
    p2: __wrap_iter_const_Job_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_string_string_ptr_ref(
    p1: __wrap_iter_pair_string_string_ptr,
    p2: __wrap_iter_pair_string_string_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_WeakScriptHandle_ptr_ref(
    p1: __wrap_iter_WeakScriptHandle_ptr,
    p2: __wrap_iter_WeakScriptHandle_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_BasicBlock_ptr_ptr_ref(
    p1: __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167,
    p2: __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_f32_ptr_ref(
    p1: __wrap_iter_const_f32_ptr,
    p2: __wrap_iter_const_f32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_d9c0_ref(p1: __wrap_iter_d9c0, p2: __wrap_iter_d9c0) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WasmCompilationUnit_ptr_ref(
    p1: __wrap_iter_const_WasmCompilationUnit_ptr,
    p2: __wrap_iter_const_WasmCompilationUnit_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i32_ptr_ref(p1: __wrap_iter_i32_ptr, p2: __wrap_iter_i32_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Cluster_ptr_ptr_ref(
    p1: __wrap_iter_const_Cluster_ptr_ptr,
    p2: __wrap_iter_const_Cluster_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_cc751(
    p1: __Cr___wrap_iter_const_Value_ptr_6149b,
    p2: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_5547_ref(p1: __wrap_iter_5547, p2: __wrap_iter_5547) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_SweepingState_ptr_ref(
    p1: __wrap_iter_SweepingState_ptr,
    p2: __wrap_iter_SweepingState_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_DirectHandleUnchecked_Map_ptr_ref(
    p1: __wrap_iter_DirectHandleUnchecked_Map_ptr,
    p2: __wrap_iter_DirectHandleUnchecked_Map_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PooledVirtualMemory_ptr_ref(
    p1: __wrap_iter_const_PooledVirtualMemory_ptr,
    p2: __wrap_iter_const_PooledVirtualMemory_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_MoveListener_ptr_ptr_ref(
    p1: __wrap_iter_const_MoveListener_ptr_ptr,
    p2: __wrap_iter_const_MoveListener_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr_ref(
    p1: __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr,
    p2: __wrap_iter_tuple_Flag_ptr_Flag_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_pair_fn_void_ptr_ptr_ref___wrap_ite_71bab(
    p1: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
    p2: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Local_ptr_ref(p1: __wrap_iter_Local_ptr, p2: __wrap_iter_Local_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_i32_usize_ptr_ref(
    p1: __wrap_iter_pair_i32_usize_ptr,
    p2: __wrap_iter_pair_i32_usize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_PooledPage_ptr_ref(
    p1: __wrap_iter_PooledPage_ptr,
    p2: __wrap_iter_PooledPage_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i32_ptr_ref(
    p1: __wrap_iter_const_i32_ptr,
    p2: __wrap_iter_const_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WasmMemory_ptr_ref(
    p1: __wrap_iter_const_WasmMemory_ptr,
    p2: __wrap_iter_const_WasmMemory_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_e4d7c(
    p1: __Cr___wrap_iter_CallbackData_ptr_855c7,
    p2: __Cr___wrap_iter_CallbackData_ptr_855c7,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WeakScriptHandle_ptr_ref(
    p1: __wrap_iter_const_WeakScriptHandle_ptr,
    p2: __wrap_iter_const_WeakScriptHandle_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_i32_i32_ptr_ref(
    p1: __wrap_iter_const_pair_i32_i32_ptr,
    p2: __wrap_iter_const_pair_i32_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_tuple_u32_u32_u32_ptr_ref(
    p1: __wrap_iter_tuple_u32_u32_u32_ptr,
    p2: __wrap_iter_tuple_u32_u32_u32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_string_ptr_ref(
    p1: __wrap_iter_const_string_ptr,
    p2: __wrap_iter_const_string_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_eba5_ref(p1: __wrap_iter_eba5, p2: __wrap_iter_eba5) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_fff64(
    p1: __Cr___wrap_iter_Chunk_ptr_407ac,
    p2: __Cr___wrap_iter_Chunk_ptr_407ac,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_6c9e_ref(p1: __wrap_iter_6c9e, p2: __wrap_iter_6c9e) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_347a_ref(p1: __wrap_iter_347a, p2: __wrap_iter_347a) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_JumpTableInfoEntry_ptr_ref(
    p1: __wrap_iter_JumpTableInfoEntry_ptr,
    p2: __wrap_iter_JumpTableInfoEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_BasePage_ptr_ptr_ref(
    p1: __wrap_iter_BasePage_ptr_ptr,
    p2: __wrap_iter_BasePage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ExternalPointerTag_ptr_ref(
    p1: __wrap_iter_const_ExternalPointerTag_ptr,
    p2: __wrap_iter_const_ExternalPointerTag_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ContextWorklistPair_ptr_ref(
    p1: __wrap_iter_ContextWorklistPair_ptr,
    p2: __wrap_iter_ContextWorklistPair_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_NonblockingPriorityUnit_ptr_ref(
    p1: __wrap_iter_NonblockingPriorityUnit_ptr,
    p2: __wrap_iter_NonblockingPriorityUnit_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_PooledVirtualMemory_ptr_ref(
    p1: __wrap_iter_PooledVirtualMemory_ptr,
    p2: __wrap_iter_PooledVirtualMemory_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_CodeEntryAndPosition_ptr_ref(
    p1: __wrap_iter_const_CodeEntryAndPosition_ptr,
    p2: __wrap_iter_const_CodeEntryAndPosition_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Entry_ptr_ref(
    p1: __wrap_iter_const_Entry_ptr,
    p2: __wrap_iter_const_Entry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref(
    p1: __wrap_iter_Handle_SharedFunctionInfo_ptr,
    p2: __wrap_iter_Handle_SharedFunctionInfo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_HeapObjectHeader_ptr_ptr_ref(
    p1: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    p2: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_MaybeLocal_Value_ptr_ref(
    p1: __wrap_iter_MaybeLocal_Value_ptr,
    p2: __wrap_iter_MaybeLocal_Value_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Sampler_ptr_ptr_ref(
    p1: __wrap_iter_Sampler_ptr_ptr,
    p2: __wrap_iter_Sampler_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_LargePage_ptr_ptr_ref(
    p1: __wrap_iter_const_LargePage_ptr_ptr,
    p2: __wrap_iter_const_LargePage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i8_ptr_ref(p1: __wrap_iter_i8_ptr, p2: __wrap_iter_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Locale_ptr_ref(
    p1: __wrap_iter_const_Locale_ptr,
    p2: __wrap_iter_const_Locale_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_0ecf_ref(p1: __wrap_iter_0ecf, p2: __wrap_iter_0ecf) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_LargePage_ptr_ptr_ref(
    p1: __wrap_iter_LargePage_ptr_ptr,
    p2: __wrap_iter_LargePage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_unique_ptr_HeapSnapshot_ptr_ref(
    p1: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    p2: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_2a72_ref(p1: __wrap_iter_2a72, p2: __wrap_iter_2a72) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_CachedDebuggingCode_ptr_ref(
    p1: __wrap_iter_CachedDebuggingCode_ptr,
    p2: __wrap_iter_CachedDebuggingCode_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_CodeEntry_ptr_ptr_ref(
    p1: __wrap_iter_const_CodeEntry_ptr_ptr,
    p2: __wrap_iter_const_CodeEntry_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ReadOnlyPage_ptr_ptr_ref(
    p1: __wrap_iter_ReadOnlyPage_ptr_ptr,
    p2: __wrap_iter_ReadOnlyPage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_InliningTree_ptr_ptr_ref(
    p1: __wrap_iter_InliningTree_ptr_ptr,
    p2: __wrap_iter_InliningTree_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ValueType_ptr_ref(
    p1: __wrap_iter_const_ValueType_ptr,
    p2: __wrap_iter_const_ValueType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ContextWorklistPair_ptr_ref(
    p1: __wrap_iter_const_ContextWorklistPair_ptr,
    p2: __wrap_iter_const_ContextWorklistPair_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BytecodeArgumentCheck_ptr_ref(
    p1: __wrap_iter_const_BytecodeArgumentCheck_ptr,
    p2: __wrap_iter_const_BytecodeArgumentCheck_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_29dd_ref(p1: __wrap_iter_29dd, p2: __wrap_iter_29dd) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Tagged_SharedFunctionInfo_ptr_ref(
    p1: __wrap_iter_Tagged_SharedFunctionInfo_ptr,
    p2: __wrap_iter_Tagged_SharedFunctionInfo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_1158_ref(p1: __wrap_iter_1158, p2: __wrap_iter_1158) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PreFinalizer_ptr_ref(
    p1: __wrap_iter_const_PreFinalizer_ptr,
    p2: __wrap_iter_const_PreFinalizer_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_ScopeInfo_ptr_ref(
    p1: __wrap_iter_Handle_ScopeInfo_ptr,
    p2: __wrap_iter_Handle_ScopeInfo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_90f4_ref(p1: __wrap_iter_90f4, p2: __wrap_iter_90f4) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_MoveListener_ptr_ptr_ref(
    p1: __wrap_iter_MoveListener_ptr_ptr,
    p2: __wrap_iter_MoveListener_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_NewCompiledDataForCachedSfi_ptr_ref(
    p1: __wrap_iter_NewCompiledDataForCachedSfi_ptr,
    p2: __wrap_iter_NewCompiledDataForCachedSfi_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_1f363(
    p1: __Cr___wrap_iter_const_Kind_ptr_d300a,
    p2: __Cr___wrap_iter_const_Kind_ptr_d300a,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_9327_ref(p1: __wrap_iter_9327, p2: __wrap_iter_9327) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_u32_u8_ptr_ref(
    p1: __wrap_iter_const_pair_u32_u8_ptr,
    p2: __wrap_iter_const_pair_u32_u8_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_MeasureUnit_ptr_ref(
    p1: __wrap_iter_MeasureUnit_ptr,
    p2: __wrap_iter_MeasureUnit_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_CanonicalTypeIndex_ptr_ref(
    p1: __wrap_iter_const_CanonicalTypeIndex_ptr,
    p2: __wrap_iter_const_CanonicalTypeIndex_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_c710_ref(p1: __wrap_iter_c710, p2: __wrap_iter_c710) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_OpIndex_ptr_ref(
    p1: __wrap_iter_const_OpIndex_ptr,
    p2: __wrap_iter_const_OpIndex_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_43c2_ref(p1: __wrap_iter_43c2, p2: __wrap_iter_43c2) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_796c_ref(p1: __wrap_iter_796c, p2: __wrap_iter_796c) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_HeapSnapshotTask_ptr_ptr_ref(
    p1: __wrap_iter_HeapSnapshotTask_ptr_ptr,
    p2: __wrap_iter_HeapSnapshotTask_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_DelayedEntry_ptr_ref(
    p1: __wrap_iter_DelayedEntry_ptr,
    p2: __wrap_iter_DelayedEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_usize_usize_ptr_ref(
    p1: __wrap_iter_pair_usize_usize_ptr,
    p2: __wrap_iter_pair_usize_usize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_String16_ptr_ref(
    p1: __wrap_iter_const_String16_ptr,
    p2: __wrap_iter_const_String16_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_93dc_ref(p1: __wrap_iter_93dc, p2: __wrap_iter_93dc) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_shared_ptr_BackingStore_ptr_ref(
    p1: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    p2: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_UnpublishedWasmCode_ptr_ref(
    p1: __wrap_iter_UnpublishedWasmCode_ptr,
    p2: __wrap_iter_UnpublishedWasmCode_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_string_ptr_ref(p1: __wrap_iter_string_ptr, p2: __wrap_iter_string_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_usize_ptr_ref(
    p1: __wrap_iter_const_usize_ptr,
    p2: __wrap_iter_const_usize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_LocalUnchecked_Object_ptr_ref(
    p1: __wrap_iter_LocalUnchecked_Object_ptr,
    p2: __wrap_iter_LocalUnchecked_Object_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_ArchInstResource_i8_ptr_ref(
    p1: __wrap_iter_pair_ArchInstResource_i8_ptr,
    p2: __wrap_iter_pair_ArchInstResource_i8_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(
    p1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    p2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_2a69_ref(p1: __wrap_iter_2a69, p2: __wrap_iter_2a69) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_u32_ptr_ref(p1: __wrap_iter_u32_ptr, p2: __wrap_iter_u32_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_JSFunction_ptr_ref(
    p1: __wrap_iter_Handle_JSFunction_ptr,
    p2: __wrap_iter_Handle_JSFunction_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_i32_ValueNode_ptr_ptr_ref(
    p1: __wrap_iter_pair_i32_ValueNode_ptr_ptr,
    p2: __wrap_iter_pair_i32_ValueNode_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ea8d_ref(p1: __wrap_iter_ea8d, p2: __wrap_iter_ea8d) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_MemoryRange_ptr_ref(
    p1: __wrap_iter_MemoryRange_ptr,
    p2: __wrap_iter_MemoryRange_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_9fa1_ref(p1: __wrap_iter_9fa1, p2: __wrap_iter_9fa1) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_pair_fn_void_ptr_ptr_ref___wrap_ite_43da8(
    p1: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    p2: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_HeapGraphEdge_ptr_ptr_ref(
    p1: __wrap_iter_HeapGraphEdge_ptr_ptr,
    p2: __wrap_iter_HeapGraphEdge_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_LogEventListener_ptr_ptr_ref(
    p1: __wrap_iter_LogEventListener_ptr_ptr,
    p2: __wrap_iter_LogEventListener_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i8_ptr_ptr_ref(
    p1: __wrap_iter_const_i8_ptr_ptr,
    p2: __wrap_iter_const_i8_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_MutablePage_ptr_ptr_ref(
    p1: __wrap_iter_MutablePage_ptr_ptr,
    p2: __wrap_iter_MutablePage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_2ed5_ref(p1: __wrap_iter_2ed5, p2: __wrap_iter_2ed5) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_6ab71(
    p1: __Cr___wrap_iter_const_Kind_ptr_15281,
    p2: __Cr___wrap_iter_const_Kind_ptr_15281,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Sampler_ptr_ptr_ref(
    p1: __wrap_iter_const_Sampler_ptr_ptr,
    p2: __wrap_iter_const_Sampler_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_SnapshotData_ptr_ptr_ref(
    p1: __wrap_iter_SnapshotData_ptr_ptr,
    p2: __wrap_iter_SnapshotData_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_22d8_ref(p1: __wrap_iter_22d8, p2: __wrap_iter_22d8) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_u32_u32_ptr_ref(
    p1: __wrap_iter_const_pair_u32_u32_ptr,
    p2: __wrap_iter_const_pair_u32_u32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_8cc0f(
    p1: __Cr___wrap_iter_const_Value_ptr_f3f47,
    p2: __Cr___wrap_iter_const_Value_ptr_f3f47,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PinnedObjectEntry_ptr_ref(
    p1: __wrap_iter_const_PinnedObjectEntry_ptr,
    p2: __wrap_iter_const_PinnedObjectEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_6549_ref(p1: __wrap_iter_6549, p2: __wrap_iter_6549) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_f32_ptr_ref(p1: __wrap_iter_f32_ptr, p2: __wrap_iter_f32_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ReadOnlyPage_ptr_ptr_ref(
    p1: __wrap_iter_const_ReadOnlyPage_ptr_ptr,
    p2: __wrap_iter_const_ReadOnlyPage_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_unique_ptr_CpuProfile_ptr_ref(
    p1: __wrap_iter_unique_ptr_CpuProfile_ptr,
    p2: __wrap_iter_unique_ptr_CpuProfile_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_e4cb2(
    p1: __Cr___wrap_iter_Chunk_ptr_68dd6,
    p2: __Cr___wrap_iter_Chunk_ptr_68dd6,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_PreFinalizer_ptr_ref(
    p1: __wrap_iter_PreFinalizer_ptr,
    p2: __wrap_iter_PreFinalizer_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_BasePage_ptr_ptr(
    __x: __wrap_iter_const_BasePage_ptr_ptr,
    __y: __wrap_iter_BasePage_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut BasePage
}

#[inline]
pub unsafe fn op_eq_HeapBase_ptr_ptr(
    __x: __wrap_iter_const_HeapBase_ptr_ptr,
    __y: __wrap_iter_HeapBase_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut HeapBase
}

#[inline]
pub unsafe fn op_eq_d5c4(__x: __wrap_iter_2ef9, __y: __wrap_iter_9cd7) -> bool {
    __x.__i_ == __y.__i_ as *const *mut Sweeper_SweepingOnMutatorThreadObserver
}

#[inline]
pub unsafe fn op_eq_i32_ptr(__x: __wrap_iter_const_i32_ptr, __y: __wrap_iter_i32_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const i32
}

#[inline]
pub unsafe fn op_eq_pair_i32_usize_ptr(
    __x: __wrap_iter_const_pair_i32_usize_ptr,
    __y: __wrap_iter_pair_i32_usize_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const pair_i32_usize
}

#[inline]
pub unsafe fn __Cr_op_eq_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_be7c8(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402,
    __y: __Cr___wrap_iter_pair_fn_void_ptr_ptr_e27aa,
) -> bool {
    __x.__i_ == __y.__i_ as *const __Cr_pair_fn_void_ptr_0232b
}

#[inline]
pub unsafe fn __Cr_op_eq_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_1257f(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55,
    __y: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
) -> bool {
    __x.__i_ == __y.__i_ as *const __Cr_pair_fn_void_ptr_b2c61
}

#[inline]
pub unsafe fn __Cr_op_eq_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_791e8(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f,
    __y: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
) -> bool {
    __x.__i_ == __y.__i_ as *const __Cr_pair_fn_void_ptr_77475
}

#[inline]
pub unsafe fn op_eq_string_ptr(__x: __wrap_iter_const_string_ptr, __y: __wrap_iter_string_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const string
}

#[inline]
pub unsafe fn op_eq_unique_ptr_CpuProfile_ptr(
    __x: __wrap_iter_const_unique_ptr_CpuProfile_ptr,
    __y: __wrap_iter_unique_ptr_CpuProfile_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const unique_ptr_CpuProfile
}

#[inline]
pub unsafe fn op_eq_unique_ptr_HeapSnapshot_ptr(
    __x: __wrap_iter_9143,
    __y: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const unique_ptr_HeapSnapshot
}

#[inline]
pub unsafe fn op_eq_usize_ptr(__x: __wrap_iter_const_usize_ptr, __y: __wrap_iter_usize_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const usize
}

#[inline]
pub unsafe fn op_eq_AddressRegion_ptr(
    __x: __wrap_iter_const_AddressRegion_ptr,
    __y: __wrap_iter_AddressRegion_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const AddressRegion
}

#[inline]
pub unsafe fn op_eq_AllocationObserverCounter_ptr(
    __x: __wrap_iter_021d,
    __y: __wrap_iter_AllocationObserverCounter_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const AllocationCounter_AllocationObserverCounter
}

#[inline]
pub unsafe fn op_eq_LogEventListener_ptr_ptr(
    __x: __wrap_iter_const_LogEventListener_ptr_ptr,
    __y: __wrap_iter_LogEventListener_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut LogEventListener
}

#[inline]
pub unsafe fn op_eq_MutablePage_ptr_ptr(
    __x: __wrap_iter_const_MutablePage_ptr_ptr,
    __y: __wrap_iter_MutablePage_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut MutablePage
}

#[inline]
pub unsafe fn op_eq_NormalPage_ptr_ptr(
    __x: __wrap_iter_const_NormalPage_ptr_ptr,
    __y: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut crate::src::heap::normal_page::NormalPage
}

#[inline]
pub unsafe fn op_eq_PooledPage_ptr(__x: __wrap_iter_const_PooledPage_ptr, __y: __wrap_iter_PooledPage_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const PooledPage
}

#[inline]
pub unsafe fn op_eq_Zone_ptr_ptr(__x: __wrap_iter_const_Zone_ptr_ptr, __y: __wrap_iter_Zone_ptr_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const *mut Zone
}

#[inline]
pub unsafe fn op_eq_SpillSlotInfo_ptr(
    __x: __wrap_iter_const_SpillSlotInfo_ptr,
    __y: __wrap_iter_SpillSlotInfo_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const StraightForwardRegisterAllocator_SpillSlotInfo
}

#[inline]
pub unsafe fn op_eq_HeapSnapshotTask_ptr_ptr(
    __x: __wrap_iter_const_HeapSnapshotTask_ptr_ptr,
    __y: __wrap_iter_HeapSnapshotTask_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask
}

#[inline]
pub unsafe fn op_eq_ProfileDescriptor_ptr(
    __x: __wrap_iter_const_ProfileDescriptor_ptr,
    __y: __wrap_iter_ProfileDescriptor_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const V8ProfilerAgentImpl_ProfileDescriptor
}

#[inline]
pub unsafe fn op_eq_fn_ptr(__x: __wrap_iter_const_fn_ptr, __y: __wrap_iter_fn_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>
}

#[inline]
pub unsafe fn op_cmp_const_i8_ptr(__x: __wrap_iter_const_i8_ptr, __y: __wrap_iter_const_i8_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_86d5(__x: __wrap_iter_0ecf, __y: __wrap_iter_0ecf) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_PreFinalizer_ptr(
    __x: __wrap_iter_const_PreFinalizer_ptr,
    __y: __wrap_iter_const_PreFinalizer_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_f64_ptr(__x: __wrap_iter_const_f64_ptr, __y: __wrap_iter_const_f64_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_f32_ptr(__x: __wrap_iter_const_f32_ptr, __y: __wrap_iter_const_f32_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_i32_ptr(__x: __wrap_iter_const_i32_ptr, __y: __wrap_iter_const_i32_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_shared_ptr_StackFrame_ptr(
    __x: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    __y: __wrap_iter_const_shared_ptr_StackFrame_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_string_ptr(
    __x: __wrap_iter_const_string_ptr,
    __y: __wrap_iter_const_string_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_53ae(__x: __wrap_iter_9b81, __y: __wrap_iter_9b81) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_068e(__x: __wrap_iter_43c2, __y: __wrap_iter_43c2) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_u32_ptr(__x: __wrap_iter_const_u32_ptr, __y: __wrap_iter_const_u32_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_usize_ptr(
    __x: __wrap_iter_const_usize_ptr,
    __y: __wrap_iter_const_usize_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_2c55(__x: __wrap_iter_021d, __y: __wrap_iter_021d) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_EntryInfo_ptr(
    __x: __wrap_iter_const_EntryInfo_ptr,
    __y: __wrap_iter_const_EntryInfo_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_PooledVirtualMemory_ptr(
    __x: __wrap_iter_const_PooledVirtualMemory_ptr,
    __y: __wrap_iter_const_PooledVirtualMemory_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_PooledPage_ptr(
    __x: __wrap_iter_const_PooledPage_ptr,
    __y: __wrap_iter_const_PooledPage_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_WeakScriptHandle_ptr(
    __x: __wrap_iter_const_WeakScriptHandle_ptr,
    __y: __wrap_iter_const_WeakScriptHandle_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Value_ptr(
    __x: __Cr___wrap_iter_const_Value_ptr_6149b,
    __y: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_WasmCompilationUnit_ptr(
    __x: __wrap_iter_const_WasmCompilationUnit_ptr,
    __y: __wrap_iter_const_WasmCompilationUnit_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_String16_ptr(
    __x: __wrap_iter_const_String16_ptr,
    __y: __wrap_iter_const_String16_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_MoveListener_ptr_ptr(
    __x: __wrap_iter_const_MoveListener_ptr_ptr,
    __y: __wrap_iter_const_MoveListener_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_AllocationObserver_ptr_ptr(
    __x: __wrap_iter_const_AllocationObserver_ptr_ptr,
    __y: __wrap_iter_const_AllocationObserver_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_string_ptr(__x: __wrap_iter_string_ptr, __y: __wrap_iter_string_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_u8_ptr(__x: __wrap_iter_u8_ptr, __y: __wrap_iter_u8_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Cluster_ptr_ptr(
    __x: __wrap_iter_const_Cluster_ptr_ptr,
    __y: __wrap_iter_const_Cluster_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_c69f(__x: __wrap_iter_2228, __y: __wrap_iter_2228) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_LargePage_ptr_ptr(
    __x: __wrap_iter_const_LargePage_ptr_ptr,
    __y: __wrap_iter_const_LargePage_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Job_ptr_ptr(
    __x: __wrap_iter_const_Job_ptr_ptr,
    __y: __wrap_iter_const_Job_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_NumberFormatSpan_ptr(
    __x: __wrap_iter_NumberFormatSpan_ptr,
    __y: __wrap_iter_NumberFormatSpan_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Sampler_ptr_ptr(
    __x: __wrap_iter_const_Sampler_ptr_ptr,
    __y: __wrap_iter_const_Sampler_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(
    __x: __wrap_iter_const_i8_ptr,
    __y: __wrap_iter_i8_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i8_ptr(__x: __wrap_iter_i8_ptr, __y: __wrap_iter_i8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u16_ptr(__x: __Cr___wrap_iter_const_u16_ptr_b5047, __y: __Cr___wrap_iter_u16_ptr_ef728) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_i8_ptr(__x: __wrap_iter_const_i8_ptr, __y: __wrap_iter_const_i8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_9619(__x: __wrap_iter_0ecf, __y: __wrap_iter_0ecf) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_PreFinalizer_ptr(
    __x: __wrap_iter_const_PreFinalizer_ptr,
    __y: __wrap_iter_const_PreFinalizer_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_f64_ptr(__x: __wrap_iter_const_f64_ptr, __y: __wrap_iter_const_f64_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_f32_ptr(__x: __wrap_iter_const_f32_ptr, __y: __wrap_iter_const_f32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_i32_ptr(__x: __wrap_iter_const_i32_ptr, __y: __wrap_iter_const_i32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_f224(__x: __wrap_iter_56e2, __y: __wrap_iter_56e2) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_pair_i32_i32_ptr(
    __x: __wrap_iter_const_pair_i32_i32_ptr,
    __y: __wrap_iter_const_pair_i32_i32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_pair_i32_usize_ptr(
    __x: __wrap_iter_const_pair_i32_usize_ptr,
    __y: __wrap_iter_const_pair_i32_usize_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_ea75(__x: __wrap_iter_6549, __y: __wrap_iter_6549) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_3062(__x: __wrap_iter_bf30, __y: __wrap_iter_bf30) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_fef2(__x: __wrap_iter_5547, __y: __wrap_iter_5547) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_7f13(__x: __wrap_iter_1158, __y: __wrap_iter_1158) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_e343(__x: __wrap_iter_7cd1, __y: __wrap_iter_7cd1) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_98d6(__x: __wrap_iter_90f4, __y: __wrap_iter_90f4) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_2801(__x: __wrap_iter_93dc, __y: __wrap_iter_93dc) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_0e55(__x: __wrap_iter_9fa1, __y: __wrap_iter_9fa1) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_pair_u32_u32_ptr(
    __x: __wrap_iter_const_pair_u32_u32_ptr,
    __y: __wrap_iter_const_pair_u32_u32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_sub_const_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_93a10(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402,
    __y: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_ba402,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_sub_const_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_dbac8(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55,
    __y: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_4bc55,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_sub_const_pair_fn_void_ptr_ptr___wrap_iter_const_pair_fn_void_ptr_ptr_ref___wr_bd649(
    __x: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f,
    __y: __Cr___wrap_iter_const_pair_fn_void_ptr_ptr_f404f,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_shared_ptr_StackFrame_ptr(
    __x: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    __y: __wrap_iter_const_shared_ptr_StackFrame_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_string_ptr(__x: __wrap_iter_const_string_ptr, __y: __wrap_iter_const_string_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_string_view_ptr(
    __x: __wrap_iter_const_string_view_ptr,
    __y: __wrap_iter_const_string_view_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_1924(__x: __wrap_iter_9b81, __y: __wrap_iter_9b81) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_unique_ptr_CpuProfile_ptr(
    __x: __wrap_iter_const_unique_ptr_CpuProfile_ptr,
    __y: __wrap_iter_const_unique_ptr_CpuProfile_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_9f72(__x: __wrap_iter_9143, __y: __wrap_iter_9143) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_c62e(__x: __wrap_iter_43c2, __y: __wrap_iter_43c2) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_u8_ptr(__x: __wrap_iter_const_u8_ptr, __y: __wrap_iter_const_u8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_u32_ptr(__x: __wrap_iter_const_u32_ptr, __y: __wrap_iter_const_u32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_usize_ptr(__x: __wrap_iter_const_usize_ptr, __y: __wrap_iter_const_usize_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_u16_ptr(
    __x: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __y: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_AddressRegion_ptr(
    __x: __wrap_iter_const_AddressRegion_ptr,
    __y: __wrap_iter_const_AddressRegion_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_381e(__x: __wrap_iter_769d, __y: __wrap_iter_769d) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_289d(__x: __wrap_iter_021d, __y: __wrap_iter_021d) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_EntryInfo_ptr(
    __x: __wrap_iter_const_EntryInfo_ptr,
    __y: __wrap_iter_const_EntryInfo_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_PooledVirtualMemory_ptr(
    __x: __wrap_iter_const_PooledVirtualMemory_ptr,
    __y: __wrap_iter_const_PooledVirtualMemory_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_PooledPage_ptr(
    __x: __wrap_iter_const_PooledPage_ptr,
    __y: __wrap_iter_const_PooledPage_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_SourcePositionTuple_ptr(
    __x: __wrap_iter_const_SourcePositionTuple_ptr,
    __y: __wrap_iter_const_SourcePositionTuple_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_SpillSlotInfo_ptr(
    __x: __wrap_iter_const_SpillSlotInfo_ptr,
    __y: __wrap_iter_const_SpillSlotInfo_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_WeakScriptHandle_ptr(
    __x: __wrap_iter_const_WeakScriptHandle_ptr,
    __y: __wrap_iter_const_WeakScriptHandle_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Entry_ptr(__x: __wrap_iter_const_Entry_ptr, __y: __wrap_iter_const_Entry_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Value_ptr(
    __x: __Cr___wrap_iter_const_Value_ptr_6149b,
    __y: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_WasmCompilationUnit_ptr(
    __x: __wrap_iter_const_WasmCompilationUnit_ptr,
    __y: __wrap_iter_const_WasmCompilationUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_String16_ptr(
    __x: __wrap_iter_const_String16_ptr,
    __y: __wrap_iter_const_String16_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_ProfileDescriptor_ptr(
    __x: __wrap_iter_const_ProfileDescriptor_ptr,
    __y: __wrap_iter_const_ProfileDescriptor_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_BasePage_ptr_ptr___wrap_iter_const_BasePage_ptr_ptr_ref(
    __x: __wrap_iter_const_BasePage_ptr_ptr,
    __y: __wrap_iter_BasePage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_BasePage_ptr_ptr(__x: __wrap_iter_BasePage_ptr_ptr, __y: __wrap_iter_BasePage_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_BasePage_ptr_ptr(
    __x: __wrap_iter_const_BasePage_ptr_ptr,
    __y: __wrap_iter_const_BasePage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_a08f(__x: __wrap_iter_0ecf, __y: __wrap_iter_eba5) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_Entry_ptr_ptr(__x: __wrap_iter_Entry_ptr_ptr, __y: __wrap_iter_Entry_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_HeapBase_ptr_ptr(
    __x: __wrap_iter_const_HeapBase_ptr_ptr,
    __y: __wrap_iter_const_HeapBase_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_MoveListener_ptr_ptr(
    __x: __wrap_iter_const_MoveListener_ptr_ptr,
    __y: __wrap_iter_MoveListener_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_MoveListener_ptr_ptr(
    __x: __wrap_iter_const_MoveListener_ptr_ptr,
    __y: __wrap_iter_const_MoveListener_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PreFinalizer_ptr(
    __x: __wrap_iter_const_PreFinalizer_ptr,
    __y: __wrap_iter_PreFinalizer_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_AllocationObserver_ptr_ptr(
    __x: __wrap_iter_const_AllocationObserver_ptr_ptr,
    __y: __wrap_iter_AllocationObserver_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_AllocationObserver_ptr_ptr(
    __x: __wrap_iter_const_AllocationObserver_ptr_ptr,
    __y: __wrap_iter_const_AllocationObserver_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_b571(__x: __wrap_iter_2ef9, __y: __wrap_iter_2ef9) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_f64_ptr___wrap_iter_const_f64_ptr_ref(
    __x: __wrap_iter_const_f64_ptr,
    __y: __wrap_iter_f64_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_f64_ptr(__x: __wrap_iter_f64_ptr, __y: __wrap_iter_f64_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_f32_ptr___wrap_iter_const_f32_ptr_ref(
    __x: __wrap_iter_const_f32_ptr,
    __y: __wrap_iter_f32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_f32_ptr(__x: __wrap_iter_f32_ptr, __y: __wrap_iter_f32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i32_ptr(__x: __wrap_iter_i32_ptr, __y: __wrap_iter_i32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i32_ptr___wrap_iter_const_i32_ptr_ref(
    __x: __wrap_iter_const_i32_ptr,
    __y: __wrap_iter_i32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_6dc1(__x: __wrap_iter_0d59, __y: __wrap_iter_0d59) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_740f(__x: __wrap_iter_6549, __y: __wrap_iter_0d59) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_78d2(__x: __wrap_iter_ed40, __y: __wrap_iter_ed40) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_f5a4(__x: __wrap_iter_bf30, __y: __wrap_iter_ed40) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_shared_ptr_BackingStore_ptr(
    __x: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    __y: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_shared_ptr_StackFrame_ptr(
    __x: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    __y: __wrap_iter_shared_ptr_StackFrame_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_string_ptr___wrap_iter_const_string_ptr_ref(
    __x: __wrap_iter_const_string_ptr,
    __y: __wrap_iter_string_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_string_ptr(__x: __wrap_iter_string_ptr, __y: __wrap_iter_string_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_2f5f(__x: __wrap_iter_9b81, __y: __wrap_iter_2ed5) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_unique_ptr_Task_ptr(
    __x: __wrap_iter_unique_ptr_Task_ptr,
    __y: __wrap_iter_unique_ptr_Task_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_unique_ptr_Task_ptr___wrap_iter_const_unique_ptr_Task_ptr_ref(
    __x: __wrap_iter_const_unique_ptr_Task_ptr,
    __y: __wrap_iter_unique_ptr_Task_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_9dc5(__x: __wrap_iter_43c2, __y: __wrap_iter_a013) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_unique_ptr_Inspectable_ptr(
    __x: __wrap_iter_const_unique_ptr_Inspectable_ptr,
    __y: __wrap_iter_unique_ptr_Inspectable_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_1a10(__x: __wrap_iter_1597, __y: __wrap_iter_545b) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_b512(__x: __wrap_iter_545b, __y: __wrap_iter_545b) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_u8_ptr___wrap_iter_const_u8_ptr_ref(
    __x: __wrap_iter_const_u8_ptr,
    __y: __wrap_iter_u8_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u8_ptr(__x: __wrap_iter_u8_ptr, __y: __wrap_iter_u8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u32_ptr___wrap_iter_const_u32_ptr_ref(
    __x: __wrap_iter_const_u32_ptr,
    __y: __wrap_iter_u32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u32_ptr(__x: __wrap_iter_u32_ptr, __y: __wrap_iter_u32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_usize_ptr(__x: __wrap_iter_usize_ptr, __y: __wrap_iter_usize_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_usize_ptr___wrap_iter_const_usize_ptr_ref(
    __x: __wrap_iter_const_usize_ptr,
    __y: __wrap_iter_usize_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_AddressRegion_ptr(
    __x: __wrap_iter_AddressRegion_ptr,
    __y: __wrap_iter_AddressRegion_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_AddressRegion_ptr___wrap_iter_const_AddressRegion_ptr_ref(
    __x: __wrap_iter_const_AddressRegion_ptr,
    __y: __wrap_iter_AddressRegion_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_AllocationObserverCounter_ptr(
    __x: __wrap_iter_021d,
    __y: __wrap_iter_AllocationObserverCounter_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Cluster_ptr_ptr(
    __x: __wrap_iter_const_Cluster_ptr_ptr,
    __y: __wrap_iter_Cluster_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Cluster_ptr_ptr(
    __x: __wrap_iter_const_Cluster_ptr_ptr,
    __y: __wrap_iter_const_Cluster_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_HeapGraphEdge_ptr_ptr(
    __x: __wrap_iter_HeapGraphEdge_ptr_ptr,
    __y: __wrap_iter_HeapGraphEdge_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_10e9(__x: __wrap_iter_2228, __y: __wrap_iter_dceb) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_f4ca(__x: __wrap_iter_2228, __y: __wrap_iter_2228) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_EntryInfo_ptr(__x: __wrap_iter_const_EntryInfo_ptr, __y: __wrap_iter_EntryInfo_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_LargePage_ptr_ptr(
    __x: __wrap_iter_const_LargePage_ptr_ptr,
    __y: __wrap_iter_LargePage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_LargePage_ptr_ptr(
    __x: __wrap_iter_const_LargePage_ptr_ptr,
    __y: __wrap_iter_const_LargePage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Job_ptr_ptr(__x: __wrap_iter_const_Job_ptr_ptr, __y: __wrap_iter_Job_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Job_ptr_ptr(
    __x: __wrap_iter_const_Job_ptr_ptr,
    __y: __wrap_iter_const_Job_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_LogEventListener_ptr_ptr(
    __x: __wrap_iter_const_LogEventListener_ptr_ptr,
    __y: __wrap_iter_const_LogEventListener_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PooledVirtualMemory_ptr___wrap_iter_const_PooledVirtualMemory_ptr_ref(
    __x: __wrap_iter_const_PooledVirtualMemory_ptr,
    __y: __wrap_iter_PooledVirtualMemory_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PooledVirtualMemory_ptr(
    __x: __wrap_iter_PooledVirtualMemory_ptr,
    __y: __wrap_iter_PooledVirtualMemory_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_MutablePage_ptr_ptr(
    __x: __wrap_iter_const_MutablePage_ptr_ptr,
    __y: __wrap_iter_const_MutablePage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_NormalPage_ptr_ptr(
    __x: __wrap_iter_const_NormalPage_ptr_ptr,
    __y: __wrap_iter_const_NormalPage_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PooledPage_ptr___wrap_iter_const_PooledPage_ptr_ref(
    __x: __wrap_iter_const_PooledPage_ptr,
    __y: __wrap_iter_PooledPage_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PooledPage_ptr(__x: __wrap_iter_PooledPage_ptr, __y: __wrap_iter_PooledPage_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Tagged_HeapObject_ptr(
    __x: __wrap_iter_Tagged_HeapObject_ptr,
    __y: __wrap_iter_Tagged_HeapObject_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Tagged_HeapObject_ptr___wrap_iter_const_Tagged_HeapObject_ptr_ref(
    __x: __wrap_iter_const_Tagged_HeapObject_ptr,
    __y: __wrap_iter_Tagged_HeapObject_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Zone_ptr_ptr(
    __x: __wrap_iter_const_Zone_ptr_ptr,
    __y: __wrap_iter_const_Zone_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_CaseInfo_ptr(__x: __wrap_iter_CaseInfo_ptr, __y: __wrap_iter_CaseInfo_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SpillSlotInfo_ptr(
    __x: __wrap_iter_SpillSlotInfo_ptr,
    __y: __wrap_iter_SpillSlotInfo_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_BigUnit_ptr(__x: __wrap_iter_BigUnit_ptr, __y: __wrap_iter_BigUnit_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_NonblockingPriorityUnit_ptr(
    __x: __wrap_iter_NonblockingPriorityUnit_ptr,
    __y: __wrap_iter_NonblockingPriorityUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WeakScriptHandle_ptr(
    __x: __wrap_iter_const_WeakScriptHandle_ptr,
    __y: __wrap_iter_WeakScriptHandle_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_CachedDebuggingCode_ptr(
    __x: __wrap_iter_const_CachedDebuggingCode_ptr,
    __y: __wrap_iter_CachedDebuggingCode_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Value_ptr(__x: __Cr___wrap_iter_const_Value_ptr_6149b, __y: __wrap_iter_Value_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DeserializationUnit_ptr___wrap_iter_const_DeserializationUnit_ptr_ref(
    __x: __wrap_iter_const_DeserializationUnit_ptr,
    __y: __wrap_iter_DeserializationUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DeserializationUnit_ptr(
    __x: __wrap_iter_DeserializationUnit_ptr,
    __y: __wrap_iter_DeserializationUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_InliningTree_ptr_ptr(
    __x: __wrap_iter_InliningTree_ptr_ptr,
    __y: __wrap_iter_InliningTree_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_UnpublishedWasmCode_ptr___wrap_iter_const_UnpublishedWasmCode_ptr_ref(
    __x: __wrap_iter_const_UnpublishedWasmCode_ptr,
    __y: __wrap_iter_UnpublishedWasmCode_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_UnpublishedWasmCode_ptr(
    __x: __wrap_iter_UnpublishedWasmCode_ptr,
    __y: __wrap_iter_UnpublishedWasmCode_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmCode_ptr_ptr(
    __x: __wrap_iter_const_WasmCode_ptr_ptr,
    __y: __wrap_iter_WasmCode_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmCompilationUnit_ptr___wrap_iter_const_WasmCompilationUnit_ptr_ref(
    __x: __wrap_iter_const_WasmCompilationUnit_ptr,
    __y: __wrap_iter_WasmCompilationUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmCompilationUnit_ptr(
    __x: __wrap_iter_WasmCompilationUnit_ptr,
    __y: __wrap_iter_WasmCompilationUnit_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmExport_ptr(__x: __wrap_iter_WasmExport_ptr, __y: __wrap_iter_WasmExport_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DelayedEntry_ptr(__x: __wrap_iter_DelayedEntry_ptr, __y: __wrap_iter_DelayedEntry_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Sampler_ptr_ptr(
    __x: __wrap_iter_const_Sampler_ptr_ptr,
    __y: __wrap_iter_Sampler_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Sampler_ptr_ptr(
    __x: __wrap_iter_const_Sampler_ptr_ptr,
    __y: __wrap_iter_const_Sampler_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_String16_ptr(__x: __wrap_iter_const_String16_ptr, __y: __wrap_iter_String16_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_HeapSnapshotTask_ptr_ptr(
    __x: __wrap_iter_const_HeapSnapshotTask_ptr_ptr,
    __y: __wrap_iter_const_HeapSnapshotTask_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_fn_ptr(__x: __wrap_iter_const_fn_ptr, __y: __wrap_iter_const_fn_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

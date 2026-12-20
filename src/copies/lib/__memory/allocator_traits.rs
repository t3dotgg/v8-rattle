// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue, ValueParserHandler_ContainerState};
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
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
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Platform, TaskPriority, TaskRunner};
use crate::include::v8_profiler::{AllocationProfile_Node, CpuProfileDeoptInfo, HeapStatsUpdate};
use crate::include::v8_promise::Promise_Resolver;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming};
use crate::lib::__hash_table::{
    __hash_node_013d, __hash_node_057e, __hash_node_0605, __hash_node_08ec, __hash_node_0e35, __hash_node_1443,
    __hash_node_2ed0, __hash_node_301c, __hash_node_4776, __hash_node_4a94, __hash_node_4e92, __hash_node_5227,
    __hash_node_54bb, __hash_node_5591, __hash_node_55d5, __hash_node_5af7, __hash_node_63f1, __hash_node_67c9,
    __hash_node_6f99, __hash_node_7615, __hash_node_7c4a, __hash_node_911d, __hash_node_9a30, __hash_node_a6ad,
    __hash_node_b561, __hash_node_bd3b, __hash_node_be0e, __hash_node_c54d, __hash_node_c5af, __hash_node_d457,
    __hash_node_d494, __hash_node_df8d, __hash_node_eaaf, __hash_node_ebb4, __hash_node_f2e5, __hash_node_f869,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    allocator, allocator_0066, allocator_1ee2, allocator_28b7, allocator_2b16, allocator_3772, allocator_37d1,
    allocator_4deb, allocator_54da, allocator_55cf, allocator_5c83, allocator_6b4e, allocator_6c1c, allocator_772a,
    allocator_85cf, allocator_8a49, allocator_Local, allocator_SmallVector_OpIndex_2, allocator_TaggedImpl_1_usize,
    allocator_UniqueArray_const_u8, allocator_beea, allocator_c2e5, allocator_c6d6, allocator_ce6d, allocator_dbf3,
    allocator_e3d5, allocator_ecf5, allocator_f4fb, allocator_f909, allocator_fb1f, allocator_fc35, allocator_fe2d,
    allocator_pair_VariableProxy_ptr_i32, allocator_pair_i32_String16, allocator_pair_usize_const_i8_ptr,
    allocator_pair_usize_usize, allocator_ssub_match, allocator_string_view,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_allocator_Handle_BytecodeArray, allocator_traits_allocator_Handle_Object,
    allocator_traits_allocator_NameMap, allocator_traits_allocator_UniqueArray_i8, allocator_traits_allocator_string,
    allocator_traits_allocator_weak_ptr_NativeModule, allocator_traits_b719,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, shared_ptr_UniqueArray_const_u8, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_JobTask_1a2db,
    __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3,
    __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1, unique_ptr_4834, unique_ptr_AllocationNode,
    unique_ptr_AssumptionsJournal, unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector,
    unique_ptr_BreakIterator, unique_ptr_BreakLocation, unique_ptr_BytecodeSequenceNode, unique_ptr_CallArgument,
    unique_ptr_CollectGarbageCallback, unique_ptr_CompilationEventCallback, unique_ptr_CoverageRange,
    unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSideTable, unique_ptr_DebugSymbols,
    unique_ptr_DelayedEventBase, unique_ptr_DictionaryValue, unique_ptr_DisassemblyCollectorImpl,
    unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage, unique_ptr_Global_Script,
    unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_InternalPropertyDescriptor, unique_ptr_IsolateInfo,
    unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_LogCodesTask, unique_ptr_NativeModuleInfo,
    unique_ptr_Node, unique_ptr_PageMemoryRegion, unique_ptr_ParallelItem, unique_ptr_PositionTickInfo,
    unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode, unique_ptr_PropertyPreview,
    unique_ptr_ProtocolPromiseHandler, unique_ptr_QueueImpl, unique_ptr_RememberedSetUpdatingItem,
    unique_ptr_ResolvedBreakpoint, unique_ptr_Sample, unique_ptr_SamplingHeapProfileNode,
    unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope, unique_ptr_ScriptCoverage,
    unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState, unique_ptr_TraceBufferChunk,
    unique_ptr_TurbofanCompilationJob, unique_ptr_UnoptimizedCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8ConsoleMessageStorage, unique_ptr_V8DebuggerScript, unique_ptr_Value,
    unique_ptr_WasmCode, unique_ptr_WasmStreamingImpl, unique_ptr_WorkerThread, unique_ptr_b4f2, unique_ptr_i8_array,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{
    __tree_const_iterator_Segment_007c, __tree_node_05fb, __tree_node_0f1e, __tree_node_1ad7, __tree_node_2b94,
    __tree_node_3bdf, __tree_node_3e1f, __tree_node_43a7, __tree_node_53ab, __tree_node_73e4, __tree_node_84b9,
    __tree_node_97ae, __tree_node_97bc, __tree_node_9f1a, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u8_u8_void_ptr, __tree_node_adf4, __tree_node_b09d, __tree_node_b6a4, __tree_node_cc8f,
    __tree_node_e851, __tree_node_f711, __tree_node_f713, __tree_node_f73a,
};
use crate::lib::__utility::pair::{
    pair, pair_0cf4, pair_1640, pair_3afd, pair_71cf, pair_9527, pair_Global_Context_const_i8_ptr,
    pair_Handle_String__Handle_Cell, pair_Isolate_ptr_3e0a, pair_Node_ptr_ZoneCompactSet_MapRef,
    pair_const_String16_041c, pair_const_i32_71f1, pair_const_i32_Global_Value, pair_const_i32_Handle_ScopeInfo,
    pair_const_i32_SmallVector_i32_32, pair_const_i32_Tagged_ScopeInfo, pair_const_i32_f71e,
    pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32, pair_const_string_InstanceType,
    pair_const_string_MeasureUnit, pair_const_string_OrderedStats, pair_const_string_PhaseStats,
    pair_const_string_const_string, pair_const_string_d470, pair_const_string_efc8, pair_const_string_i32,
    pair_const_string_pair_usize_usize, pair_const_string_unique_ptr_Calendar, pair_const_string_usize,
    pair_const_string_vector_Flag_ptr, pair_const_u32_NameMap, pair_const_u32_e47d, pair_const_usize_Global_Context,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_u32_CallTargetVector,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_c13ac, vector_BigO, vector_DeserializationUnit, vector_JsType, vector_Part,
    vector_UniqueArray_i8, vector_WeakScriptHandle, vector_pair_u32_CallTargetVector,
};
use crate::lib::list::__list_node;
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
use crate::lib::regex::{__state_i8, sub_match};
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::UDateRelativeDateTimeFormatterStyle;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_8fad, tuple_Flag_ptr_Flag_ptr, tuple_Isolate_ptr_ref_f986,
    tuple_SlotKind_i32_const_void_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_pair_i32_String16_ref,
};
use crate::lib::unordered_map::{
    CallProbabilities, unordered_map_9342, unordered_map_i32_set_Builtin, unordered_map_string_i32,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{SharedFlagTag, ValidationFlagTag};
use crate::src::ast::ast::{Block, JumpStatement, Suspend, SwitchStatement, Throw, VariableProxy};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::platform::Thread_Priority;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, TopLevelLiveRange,
};
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseData;
use crate::src::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_9f8dd,
    __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_0b86a,
    __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_1d30d,
    __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_5a8be,
    __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_c70e1,
    __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_47e41,
    __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_d86dd, __construct_at_0251,
    __construct_at_0808, __construct_at_0a67, __construct_at_0d78, __construct_at_10a4, __construct_at_12ce,
    __construct_at_13a8, __construct_at_192a, __construct_at_19d1, __construct_at_1c6e, __construct_at_1fc2,
    __construct_at_2027, __construct_at_26a2, __construct_at_2741, __construct_at_274a, __construct_at_27a3,
    __construct_at_27e4, __construct_at_2b84, __construct_at_2bc3, __construct_at_2e78, __construct_at_2f61,
    __construct_at_2fd9, __construct_at_3172, __construct_at_33bd, __construct_at_396e, __construct_at_39cc,
    __construct_at_3a5e, __construct_at_3cfd, __construct_at_3e6d, __construct_at_403f, __construct_at_40e8,
    __construct_at_4320, __construct_at_455f, __construct_at_45b4, __construct_at_46cc, __construct_at_46db,
    __construct_at_4937, __construct_at_4975, __construct_at_49ef, __construct_at_4d08, __construct_at_4d33,
    __construct_at_4d35, __construct_at_4daa, __construct_at_5071, __construct_at_5378, __construct_at_537c,
    __construct_at_559e, __construct_at_55be, __construct_at_55c8, __construct_at_5681, __construct_at_56f0,
    __construct_at_5727, __construct_at_583a, __construct_at_5d25, __construct_at_5ebb, __construct_at_5fc3,
    __construct_at_6004, __construct_at_6146, __construct_at_62a5, __construct_at_63c5, __construct_at_6501,
    __construct_at_6506, __construct_at_673d, __construct_at_6837, __construct_at_6881, __construct_at_6895,
    __construct_at_6b79, __construct_at_6c56, __construct_at_6cb5, __construct_at_6ed2, __construct_at_7142,
    __construct_at_7270, __construct_at_740d, __construct_at_76fb, __construct_at_775c, __construct_at_7843,
    __construct_at_7869, __construct_at_78c1, __construct_at_78e4, __construct_at_7aab, __construct_at_7c8c,
    __construct_at_7cf5, __construct_at_7f43, __construct_at_8313, __construct_at_840d, __construct_at_848d,
    __construct_at_8773, __construct_at_89b2, __construct_at_8c0d, __construct_at_9127, __construct_at_9177,
    __construct_at_91cb, __construct_at_91e0, __construct_at_91f5, __construct_at_9337, __construct_at_94bd,
    __construct_at_96ca, __construct_at_9922, __construct_at_9aff, __construct_at_9dfd, __construct_at_9e70,
    __construct_at_9fa6, __construct_at_AddressRegion_c9af, __construct_at_AsyncCallbacks_19cd,
    __construct_at_BigUnit_597e, __construct_at_BreakLocation_44d4, __construct_at_BreakLocation_7a7a,
    __construct_at_CachedScript_5508, __construct_at_CallbackData_2ea8, __construct_at_CallbackData_fc7b,
    __construct_at_Chunk_Chunk_Chunk_ptr, __construct_at_Chunk_u8_ptr_ref_ff4e, __construct_at_CodeCommentEntry_8cd0,
    __construct_at_CompressedEntry_317f, __construct_at_ContainerState_6179, __construct_at_ContainerState_e429,
    __construct_at_Counters_5fe4, __construct_at_CoverageBlock_76d5, __construct_at_CoverageBlock_CoverageBlock_ptr,
    __construct_at_CoverageBlock_e429, __construct_at_CoverageFunction_613d, __construct_at_CoverageFunction_78ab,
    __construct_at_CoverageScript_97e3, __construct_at_DefaultJobState_efac, __construct_at_DelayedEntry_d2d4,
    __construct_at_DisassemblyChunk_d370, __construct_at_DisassemblyChunk_fc5f, __construct_at_EntryBuilder_8b6d,
    __construct_at_EntryInfo_i32_12d0, __construct_at_EntryMirror_87a2, __construct_at_Entry_Entry_Entry_ptr,
    __construct_at_EnvelopeEncoder_1f63, __construct_at_ExportData_8aea,
    __construct_at_Handle_Object_Handle_Object_ptr, __construct_at_HeapEntry_f8aa, __construct_at_HeapGraphEdge_3257,
    __construct_at_HeapGraphEdge_467c, __construct_at_HeapStatsUpdate_5cd3, __construct_at_ICInfo_ICInfo_ptr,
    __construct_at_InjectedScript_ad64, __construct_at_Line_b3cc, __construct_at_Local_7379,
    __construct_at_Local_Local_Local_ptr, __construct_at_Locale_Locale_Locale_ptr,
    __construct_at_Locale_Locale_ref_Locale_ptr, __construct_at_LoopUsedNodes_c291, __construct_at_MarkingItem_300b,
    __construct_at_MarkingItem_cd6b, __construct_at_MeasureUnit_MeasureUnit_ptr,
    __construct_at_NameMap_NameMap_NameMap_ptr, __construct_at_NameMap_NameMap_ptr, __construct_at_Node_Node_Node_ptr,
    __construct_at_OsrHelper_a7c6, __construct_at_PageStatistics_2bc1, __construct_at_PageStatistics_ac65,
    __construct_at_Part_Part_Part_ptr, __construct_at_PatternData_8313, __construct_at_PatternData_a535,
    __construct_at_PatternItem_d236, __construct_at_PatternItem_dc5e, __construct_at_PatternMap_6231,
    __construct_at_PooledPage_67ce, __construct_at_PropertyMirror_e04c, __construct_at_Recorder_Recorder_ptr,
    __construct_at_Request_Request_Request_ptr, __construct_at_Resolver_Resolver_ptr,
    __construct_at_SectionBuffer_786e, __construct_at_Segment_Segment_ptr, __construct_at_SpaceStatistics_86ee,
    __construct_at_SpaceStatistics_90d7, __construct_at_StackFrame_f1d2, __construct_at_State_Container_State_ptr,
    __construct_at_Stream_e292, __construct_at_String16_String16_String16_ptr, __construct_at_String16_String16_ptr,
    __construct_at_String16_d9ed, __construct_at_SweepingState_SweepingState_ptr, __construct_at_SweptPageState_6dbb,
    __construct_at_TimeInterval_7fdd, __construct_at_TypeDefinition_a0b3, __construct_at_UnicodeString_8b46,
    __construct_at_UnicodeString_cf14, __construct_at_UniqueArray_i8_47d0, __construct_at_UniqueArray_i8_629b,
    __construct_at_V8StackTraceId_26bb, __construct_at_ValueType_ValueType_ptr, __construct_at_Value_Value_ptr,
    __construct_at_VirtualMemory_ee11, __construct_at_WasmDataSegment_3ed9,
    __construct_at_WasmFunction_WasmFunction_ptr, __construct_at_WasmMemory_WasmMemory_ptr,
    __construct_at_WasmModule_WasmModule_ptr, __construct_at_WasmStreaming_31ba,
    __construct_at_WasmTable_WasmTable_ptr, __construct_at_WeakScriptHandle_55e4, __construct_at_WeakScriptHandle_dcc6,
    __construct_at_WireBytesRef_WireBytesRef_ptr, __construct_at___state_i8_9c14, __construct_at_a29b,
    __construct_at_a667, __construct_at_a718, __construct_at_a735, __construct_at_a8e0, __construct_at_a8f0,
    __construct_at_a91a, __construct_at_aa48, __construct_at_af78, __construct_at_b295, __construct_at_b2a3,
    __construct_at_b386, __construct_at_b4c6, __construct_at_b4c9, __construct_at_ba5c, __construct_at_bd91,
    __construct_at_c0b9, __construct_at_c111, __construct_at_c2c0, __construct_at_c511, __construct_at_c870,
    __construct_at_c8d7, __construct_at_c99d, __construct_at_ccf3, __construct_at_cda5, __construct_at_ce54,
    __construct_at_d5fc, __construct_at_d785, __construct_at_d91b, __construct_at_da71, __construct_at_dcba,
    __construct_at_dd94, __construct_at_de6b, __construct_at_e09c, __construct_at_e1e3, __construct_at_e308,
    __construct_at_e525, __construct_at_e5d3, __construct_at_e677, __construct_at_e9cb, __construct_at_ecae,
    __construct_at_ed84, __construct_at_ee67, __construct_at_ee69, __construct_at_efe9, __construct_at_f08f,
    __construct_at_f24f, __construct_at_f322, __construct_at_f53e, __construct_at_f637, __construct_at_f73d,
    __construct_at_f7f1, __construct_at_f88e, __construct_at_fb90, __construct_at_fbba, __construct_at_ff08,
    __construct_at_i8_i8_ptr, __construct_at_isize_isize_ptr, __construct_at_pair_const_u8_u8_8ca9,
    __construct_at_pair_usize_usize_75cd, __construct_at_pair_usize_usize_aa1c,
    __construct_at_ssub_match_ssub_match_ptr, __construct_at_string_7dd7, __construct_at_string_i8_ptr_0ada,
    __construct_at_string_string_ptr, __construct_at_string_view_b4ec, __construct_at_u8_u16_ref_u8_ptr,
    __construct_at_usize_i32_usize_ptr, __construct_at_vector_u8_1c87, __construct_at_vector_u8_d4f8,
    __destroy_at_050b, __destroy_at_0c64, __destroy_at_1820, __destroy_at_18e4, __destroy_at_1b5b, __destroy_at_1dc4,
    __destroy_at_2b09, __destroy_at_2ecc, __destroy_at_38de, __destroy_at_43cf, __destroy_at_47d7, __destroy_at_4db4,
    __destroy_at_4f46, __destroy_at_51af, __destroy_at_5a33, __destroy_at_62f5, __destroy_at_642b, __destroy_at_6d2f,
    __destroy_at_7448, __destroy_at_76c1, __destroy_at_79bb, __destroy_at_7d96, __destroy_at_7fda, __destroy_at_82cd,
    __destroy_at_848a, __destroy_at_871a, __destroy_at_8f69, __destroy_at_96d2, __destroy_at_9ce1,
    __destroy_at_AsyncCallbacks, __destroy_at_AsyncCompilationResolver, __destroy_at_CachedDebuggingCode,
    __destroy_at_CachedScript, __destroy_at_Chunk, __destroy_at_CodeCacheForTesting, __destroy_at_CodeCommentEntry,
    __destroy_at_CompiledWasmModule, __destroy_at_ContextChainElement, __destroy_at_ContextWorklistPair,
    __destroy_at_Counters, __destroy_at_CoverageFunction, __destroy_at_CoverageScript,
    __destroy_at_CpuProfileDeoptInfo, __destroy_at_DefaultForegroundTaskRunner, __destroy_at_DefaultInSandboxAllocator,
    __destroy_at_DefaultJobState, __destroy_at_DefaultWorkerThreadsTaskRunner,
    __destroy_at_DeferredFinalizationJobData, __destroy_at_DelayedEntry, __destroy_at_DeserializationUnit,
    __destroy_at_DisassemblyChunk, __destroy_at_Entry, __destroy_at_EntryMirror, __destroy_at_ExportData,
    __destroy_at_IcuBreakIteratorWithText, __destroy_at_InjectedScript, __destroy_at_InternalPropertyMirror,
    __destroy_at_Local, __destroy_at_Locale, __destroy_at_LocalizedNumberFormatter, __destroy_at_LoopUsedNodes,
    __destroy_at_MeasureUnit, __destroy_at_NameMap, __destroy_at_NativeModuleWireBytesStorage, __destroy_at_Node,
    __destroy_at_OperationsBarrier, __destroy_at_PageStatistics, __destroy_at_Part, __destroy_at_PatternData,
    __destroy_at_PatternItem, __destroy_at_PatternMap, __destroy_at_PerClientSafepointData, __destroy_at_PooledPage,
    __destroy_at_PooledVirtualMemory, __destroy_at_PrivatePropertyMirror, __destroy_at_ProfileDescriptor,
    __destroy_at_PropertyMirror, __destroy_at_Recorder, __destroy_at_RelativeDateTimeFormatter, __destroy_at_Request,
    __destroy_at_Resolver, __destroy_at_SectionBuffer, __destroy_at_SmallVector_OpIndex_2,
    __destroy_at_SpaceStatistics, __destroy_at_StackFrame, __destroy_at_StackTraceDebugDetails,
    __destroy_at_SweepingState, __destroy_at_SweptPageState, __destroy_at_UnicodeString,
    __destroy_at_UniqueArray_const_u8, __destroy_at_UniqueArray_i8, __destroy_at_UnpublishedWasmCode,
    __destroy_at_V8DebuggerBarrier, __destroy_at_VirtualMemory, __destroy_at_WasmCompilationResult,
    __destroy_at_WasmDispatchTableData, __destroy_at_WasmModule, __destroy_at_WasmModuleCoverageData,
    __destroy_at_WasmStreaming, __destroy_at_WasmWrapperHandle, __destroy_at_WeakScriptHandle, __destroy_at___state_i8,
    __destroy_at_a379, __destroy_at_a801, __destroy_at_a8b3, __destroy_at_aae8, __destroy_at_afa1, __destroy_at_b0a9,
    __destroy_at_bad6, __destroy_at_bd1f, __destroy_at_bdc1, __destroy_at_bde3, __destroy_at_c124, __destroy_at_c377,
    __destroy_at_c49e, __destroy_at_c5ca, __destroy_at_c9fe, __destroy_at_ca13, __destroy_at_d159, __destroy_at_d435,
    __destroy_at_d5e1, __destroy_at_d669, __destroy_at_f297, __destroy_at_f441, __destroy_at_f45b, __destroy_at_f980,
    __destroy_at_pair_Global_Context_const_i8_ptr, __destroy_at_pair_const_i32_PerContextData,
    __destroy_at_pair_const_i32_ScriptData, __destroy_at_pair_const_i32_set_Builtin,
    __destroy_at_pair_const_i32_unordered_set_i32, __destroy_at_pair_const_string_MeasureUnit,
    __destroy_at_pair_const_string_OrderedStats, __destroy_at_pair_const_string_PhaseStats,
    __destroy_at_pair_const_u32_BranchHintMap, __destroy_at_pair_const_u32_NameMap, __destroy_at_thread,
    __destroy_at_unique_ptr_AsyncCompileJob, __destroy_at_unique_ptr_BaseSpace, __destroy_at_unique_ptr_BlockVector,
    __destroy_at_unique_ptr_BreakLocation, __destroy_at_unique_ptr_CallArgument, __destroy_at_unique_ptr_CoverageRange,
    __destroy_at_unique_ptr_CpuProfile, __destroy_at_unique_ptr_CustomSpaceBase, __destroy_at_unique_ptr_DebugSymbols,
    __destroy_at_unique_ptr_DelayedEventBase, __destroy_at_unique_ptr_EntryPreview, __destroy_at_unique_ptr_Evacuator,
    __destroy_at_unique_ptr_FunctionCoverage, __destroy_at_unique_ptr_HeapSnapshot, __destroy_at_unique_ptr_IdleTask,
    __destroy_at_unique_ptr_Inspectable, __destroy_at_unique_ptr_Location, __destroy_at_unique_ptr_LocationRange,
    __destroy_at_unique_ptr_Node, __destroy_at_unique_ptr_ParallelItem, __destroy_at_unique_ptr_PositionTickInfo,
    __destroy_at_unique_ptr_ProfileNode, __destroy_at_unique_ptr_PropertyDescriptor,
    __destroy_at_unique_ptr_PropertyPreview, __destroy_at_unique_ptr_QueueImpl, __destroy_at_unique_ptr_RemoteObject,
    __destroy_at_unique_ptr_ResolvedBreakpoint, __destroy_at_unique_ptr_Scavenger, __destroy_at_unique_ptr_Scope,
    __destroy_at_unique_ptr_ScriptCoverage, __destroy_at_unique_ptr_ScriptPosition,
    __destroy_at_unique_ptr_StackMemory, __destroy_at_unique_ptr_Task, __destroy_at_unique_ptr_TaskState,
    __destroy_at_unique_ptr_TraceBufferChunk, __destroy_at_unique_ptr_UpdatingItem,
    __destroy_at_unique_ptr_V8ConsoleMessage, __destroy_at_unique_ptr_V8DebuggerScript, __destroy_at_unique_ptr_Value,
    __destroy_at_unique_ptr_WasmCode, __destroy_at_unique_ptr_WorkerThread, __destroy_at_vector_Chunk,
    __destroy_at_vector_DeserializationUnit, __destroy_at_vector_Part, __destroy_at_weak_ptr_NativeModule,
};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::sweeper::{SweepingState, SweepingState_SweptPageState};
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_GCType, GCCallbacks_CallbackData,
};
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::minor_mark_sweep::{
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry,
};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet};
use crate::src::heap::sweeper::{Sweeper, Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
use crate::src::ic::ic_stats::ICInfo;
use crate::src::inspector::injected_script::{InjectedScript, InjectedScript_ProtocolPromiseHandler};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::{
    DisassemblyChunk, V8DebuggerAgentImpl_BreakpointInfo, V8DebuggerAgentImpl_CachedScript,
};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_DelayedEntry,
};
use crate::src::libplatform::default_job::DefaultJobState;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use crate::src::logging::counters::Counters;
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{InlinedAllocation, NodeBase};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::objects::Object;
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
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_d881_CompactionResult;
use crate::src::sandbox::external_pointer_table::SegmentsIterator_Segment_CompactionResult_Stream;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::baseline::liftoff_compiler::{DebugSideTableBuilder_EntryBuilder, MovableLabel};
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit,
};
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder_Line;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModuleWireBytesStorage, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{
    DebugInfoImpl_CachedDebuggingCode, DebugInfoImpl_PerIsolateDebugData, DebugSideTable_Entry,
    DebugSideTable_Entry_Value,
};
use crate::src::wasm::wasm_engine::{NativeModuleCache_Key, WasmEngine_IsolateInfo_CodeToLogPerModule, WeakScriptHandle};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
use crate::src::wasm::wasm_module::{
    AdaptiveMap, CallTarget, FunctionTypeFeedback, TypeDefinition, WasmDataSegment, WasmFunction, WasmMemory,
    WasmModule, WasmStringRefLiteral, WasmTable, WireBytesRef,
};
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator, ZoneAllocator, ZoneAllocator_0b7b, ZoneAllocator_19d4, ZoneAllocator_7cd5,
    ZoneAllocator_92ec, ZoneAllocator_f9a1,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

impl allocator_traits<StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn deallocate_StrongRootAllocator_usize_ref(
        __a: *mut StrongRootAllocator_usize,
        __p: *mut usize,
        __n: usize,
    ) {
        StrongRootAllocator_usize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits<allocator<StackTraceDebugDetails>> {
    #[inline]
    pub unsafe fn construct_56ce(
        p1: allocator<StackTraceDebugDetails>,
        __p: *mut StackTraceDebugDetails,
        __args: *mut StackTraceDebugDetails,
    ) {
        __construct_at_33bd(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_StackTraceDebugDetails_0(
        p1: allocator<StackTraceDebugDetails>,
        __p: *mut StackTraceDebugDetails,
    ) {
        __destroy_at_StackTraceDebugDetails(__p);
    }
}

impl allocator_traits<allocator<i8>> {
    #[inline]
    pub unsafe fn construct_i8_0(p1: allocator<i8>, __p: *mut i8) { __construct_at_i8_i8_ptr(__p); }
}

impl allocator_traits<allocator<HeapStatistics_PageStatistics>> {
    #[inline]
    pub unsafe fn construct_PageStatistics_0(
        p1: allocator<HeapStatistics_PageStatistics>,
        __p: *mut HeapStatistics_PageStatistics,
    ) {
        __construct_at_PageStatistics_ac65(__p);
    }

    #[inline]
    pub unsafe fn construct_PageStatistics_PageStatistics_0(
        p1: allocator<HeapStatistics_PageStatistics>,
        __p: *mut HeapStatistics_PageStatistics,
        __args: *mut HeapStatistics_PageStatistics,
    ) {
        __construct_at_PageStatistics_2bc1(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PageStatistics_0(
        p1: allocator<HeapStatistics_PageStatistics>,
        __p: *mut HeapStatistics_PageStatistics,
    ) {
        __destroy_at_PageStatistics(__p);
    }
}

impl allocator_traits<allocator<HeapStatistics_SpaceStatistics>> {
    #[inline]
    pub unsafe fn construct_SpaceStatistics_0(
        p1: allocator<HeapStatistics_SpaceStatistics>,
        __p: *mut HeapStatistics_SpaceStatistics,
    ) {
        __construct_at_SpaceStatistics_90d7(__p);
    }

    #[inline]
    pub unsafe fn construct_SpaceStatistics_2216(
        p1: allocator<HeapStatistics_SpaceStatistics>,
        __p: *mut HeapStatistics_SpaceStatistics,
        __args: *mut HeapStatistics_SpaceStatistics,
    ) {
        __construct_at_SpaceStatistics_86ee(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SpaceStatistics_0(
        p1: allocator<HeapStatistics_SpaceStatistics>,
        __p: *mut HeapStatistics_SpaceStatistics,
    ) {
        __destroy_at_SpaceStatistics(__p);
    }
}

impl allocator_traits<allocator<SweepingState_SweptPageState>> {
    #[inline]
    pub unsafe fn construct_SweptPageState_SweptPageState_0(
        p1: allocator<SweepingState_SweptPageState>,
        __p: *mut SweepingState_SweptPageState,
        __args: *mut SweepingState_SweptPageState,
    ) {
        __construct_at_SweptPageState_6dbb(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SweptPageState_0(
        p1: allocator<SweepingState_SweptPageState>,
        __p: *mut SweepingState_SweptPageState,
    ) {
        __destroy_at_SweptPageState(__p);
    }
}

impl allocator_traits<allocator<SweepingState>> {
    #[inline]
    pub unsafe fn construct_SweepingState_0(p1: allocator<SweepingState>, __p: *mut SweepingState) {
        __construct_at_SweepingState_SweepingState_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_SweepingState_0(p1: allocator<SweepingState>, __p: *mut SweepingState) {
        __destroy_at_SweepingState(__p);
    }
}

impl allocator_traits<allocator_1ee2> {
    #[inline]
    pub unsafe fn construct_15fd(
        p1: allocator_1ee2,
        __p: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
        __args: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        __construct_at_6895(__p, __args);
    }
}

impl allocator_traits<allocator_Local> {
    #[inline]
    pub unsafe fn construct_Local_1eba(
        p1: allocator_Local,
        __p: *mut Worklist_Local<Tagged_HeapObject, 64>,
        __args: *mut Worklist<Tagged_HeapObject, 64>,
    ) {
        __construct_at_Local_7379(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Local_Local_0(
        p1: allocator_Local,
        __p: *mut Worklist_Local<Tagged_HeapObject, 64>,
        __args: *mut Worklist_Local<Tagged_HeapObject, 64>,
    ) {
        __construct_at_Local_Local_Local_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Local_0(p1: allocator_Local, __p: *mut Worklist_Local<Tagged_HeapObject, 64>) {
        __destroy_at_Local(__p);
    }
}

impl allocator_traits<allocator<Locale>> {
    #[inline]
    pub unsafe fn construct_Locale_Locale_ref_0(p1: allocator<Locale>, __p: *mut Locale, __args: *const Locale) {
        __construct_at_Locale_Locale_ref_Locale_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Locale_Locale_0(p1: allocator<Locale>, __p: *mut Locale, __args: *mut Locale) {
        __construct_at_Locale_Locale_Locale_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Locale_0(p1: allocator<Locale>, __p: *mut Locale) { __destroy_at_Locale(__p); }
}

impl allocator_traits<allocator<MeasureUnit>> {
    #[inline]
    pub unsafe fn construct_MeasureUnit_0(p1: allocator<MeasureUnit>, __p: *mut MeasureUnit) {
        __construct_at_MeasureUnit_MeasureUnit_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_MeasureUnit_0(p1: allocator<MeasureUnit>, __p: *mut MeasureUnit) {
        __destroy_at_MeasureUnit(__p);
    }
}

impl allocator_traits<allocator<RelativeDateTimeFormatter>> {
    #[inline]
    pub unsafe fn construct_abeb(
        p1: allocator<RelativeDateTimeFormatter>,
        __p: *mut RelativeDateTimeFormatter,
        __args: *mut Locale,
        __args_4: *mut NumberFormat,
        __args_5: UDateRelativeDateTimeFormatterStyle,
        __args_6: UDisplayContext,
        __args_7: *mut UErrorCode,
    ) {
        __construct_at_f53e(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn destroy_RelativeDateTimeFormatter_0(
        p1: allocator<RelativeDateTimeFormatter>,
        __p: *mut RelativeDateTimeFormatter,
    ) {
        __destroy_at_RelativeDateTimeFormatter(__p);
    }
}

impl allocator_traits<allocator<UnicodeString>> {
    #[inline]
    pub unsafe fn construct_UnicodeString_ac07(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *const UnicodeString,
    ) {
        __construct_at_UnicodeString_8b46(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_UnicodeString_UnicodeString_0(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *mut UnicodeString,
    ) {
        __construct_at_UnicodeString_cf14(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_UnicodeString_0(p1: allocator<UnicodeString>, __p: *mut UnicodeString) {
        __destroy_at_UnicodeString(__p);
    }
}

impl allocator_traits<allocator<LocalizedNumberFormatter>> {
    #[inline]
    pub unsafe fn construct_9fa1(
        p1: allocator<LocalizedNumberFormatter>,
        __p: *mut LocalizedNumberFormatter,
        __args: *mut LocalizedNumberFormatter,
    ) {
        __construct_at_ba5c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_LocalizedNumberFormatter_0(
        p1: allocator<LocalizedNumberFormatter>,
        __p: *mut LocalizedNumberFormatter,
    ) {
        __destroy_at_LocalizedNumberFormatter(__p);
    }
}

impl allocator_traits<allocator<isize>> {
    #[inline]
    pub unsafe fn construct_isize_0(p1: allocator<isize>, __p: *mut isize) { __construct_at_isize_isize_ptr(__p); }
}

impl allocator_traits<allocator<__hash_node_a6ad>> {
    #[inline]
    pub unsafe fn construct_accf(
        p1: allocator<__hash_node_a6ad>,
        __p: *mut pair<*const WasmCode, unique_ptr_DebugSideTable>,
        __args: *mut WasmCode,
        __args_4: *mut unique_ptr_DebugSideTable,
    ) {
        __construct_at_396e(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_f0b7(
        p1: allocator<__hash_node_a6ad>,
        __p: *mut pair<*const WasmCode, unique_ptr_DebugSideTable>,
    ) {
        __destroy_at_bd1f(__p);
    }
}

impl allocator_traits<allocator_6b4e> {
    #[inline]
    pub unsafe fn construct_f7c0(
        p1: allocator_6b4e,
        __p: *mut pair_3afd,
        __args: *const WasmCode,
        __args_4: *mut UniqueArray<u8>,
    ) {
        __construct_at_12ce(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_66b6(p1: allocator_6b4e, __p: *mut pair_3afd) { __destroy_at_bde3(__p); }
}

impl allocator_traits<allocator<__hash_node_5227>> {
    #[inline]
    pub unsafe fn construct_03cd(
        p1: allocator<__hash_node_5227>,
        __p: *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_a718(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_780d(
        p1: allocator<__hash_node_5227>,
        __p: *mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
    ) {
        __destroy_at_b0a9(__p);
    }
}

impl allocator_traits<allocator<__hash_node_bd3b>> {
    #[inline]
    pub unsafe fn construct_1666(
        p1: allocator<__hash_node_bd3b>,
        __p: *mut pair<i32, set_i32>,
        __args: i32,
        __args_4: *mut set_i32,
    ) {
        __construct_at_4daa(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_i32_set_Builtin_0(p1: allocator<__hash_node_bd3b>, __p: *mut pair<i32, set_i32>) {
        __destroy_at_pair_const_i32_set_Builtin(__p);
    }
}

impl allocator_traits<allocator_3772> {
    #[inline]
    pub unsafe fn construct_ce70(
        p1: allocator_3772,
        __p: *mut pair_const_i32_f71e,
        __args: i32,
        __args_4: *mut shared_ptr<WasmWrapperHandle>,
    ) {
        __construct_at_a667(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_fb1f> {
    #[inline]
    pub unsafe fn construct_9ef3(
        p1: allocator_fb1f,
        __p: *mut pair_const_i32_Global_Value,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_91f5(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_85cf> {
    #[inline]
    pub unsafe fn construct_574e(
        p1: allocator_85cf,
        __p: *mut pair_const_i32_SmallVector_i32_32,
        __args: i32,
        __args_4: *mut base_SmallVector_fb147<i32, 32>,
    ) {
        __construct_at_583a(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_0e35>> {
    #[inline]
    pub unsafe fn construct_6fc7(
        p1: allocator<__hash_node_0e35>,
        __p: *mut pair<i32, AllocationTracker_ScriptData>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: *mut tuple_8fad,
    ) {
        __construct_at_ce54(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_i32_ScriptData_0(
        p1: allocator<__hash_node_0e35>,
        __p: *mut pair<i32, AllocationTracker_ScriptData>,
    ) {
        __destroy_at_pair_const_i32_ScriptData(__p);
    }
}

impl allocator_traits<allocator_8a49> {
    #[inline]
    pub unsafe fn construct_a81d(
        p1: allocator_8a49,
        __p: *mut pair_const_i32_Handle_ScopeInfo,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_b4c6(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_fe2d> {
    #[inline]
    pub unsafe fn construct_96f5(
        p1: allocator_fe2d,
        __p: *mut pair_const_i32_Tagged_ScopeInfo,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_fbba(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_5591>> {
    #[inline]
    pub unsafe fn construct_a59e(
        p1: allocator<__hash_node_5591>,
        __p: *mut pair<i32, String16>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_5071(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_e3d5> {
    #[inline]
    pub unsafe fn construct_e66f(
        p1: allocator_e3d5,
        __p: *mut pair_const_string_vector_Flag_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c99d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_7855(p1: allocator_e3d5, __p: *mut pair_const_string_vector_Flag_ptr) {
        __destroy_at_18e4(__p);
    }
}

impl allocator_traits<allocator_5c83> {
    #[inline]
    pub unsafe fn construct_a6b8(
        p1: allocator_5c83,
        __p: *mut pair_const_string_i32,
        __args: *mut basic_string<i8>,
        __args_4: *mut Builtin,
    ) {
        __construct_at_78e4(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_0066> {
    #[inline]
    pub unsafe fn construct_fab5(
        p1: allocator_0066,
        __p: *mut pair_const_string_InstanceType,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9e70(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_7615>> {
    #[inline]
    pub unsafe fn construct_ec19(
        p1: allocator<__hash_node_7615>,
        __p: *mut pair<u32, vector_BigO>,
        __args: i32,
        __args_4: *mut vector_BigO,
    ) {
        __construct_at_192a(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_4e92>> {
    #[inline]
    pub unsafe fn construct_e8cd(
        p1: allocator<__hash_node_4e92>,
        __p: *mut pair<u32, *mut usize>,
        __args: i32,
        __args_4: *mut usize,
    ) {
        __construct_at_403f(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_54bb>> {
    #[inline]
    pub unsafe fn construct_6bf5(
        p1: allocator<__hash_node_54bb>,
        __p: *mut pair<u32, BranchHintMap>,
        __args: u32,
        __args_4: *mut BranchHintMap,
    ) {
        __construct_at_ff08(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_u32_BranchHintMap_0(
        p1: allocator<__hash_node_54bb>,
        __p: *mut pair<u32, BranchHintMap>,
    ) {
        __destroy_at_pair_const_u32_BranchHintMap(__p);
    }
}

impl allocator_traits<allocator<__hash_node_d494>> {
    #[inline]
    pub unsafe fn construct_87f5_allocator_83dd_ref(
        p1: allocator<__hash_node_d494>,
        __p: *mut pair<u32, FunctionTypeFeedback>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_8773(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_4bea(
        p1: allocator<__hash_node_d494>,
        __p: *mut pair<u32, FunctionTypeFeedback>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_2f61(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_d08d(
        p1: allocator<__hash_node_d494>,
        __p: *mut pair<u32, FunctionTypeFeedback>,
        __args: u32,
        __args_4: *mut FunctionTypeFeedback,
    ) {
        __construct_at_a29b(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_1e8d(p1: allocator<__hash_node_d494>, __p: *mut pair<u32, FunctionTypeFeedback>) {
        __destroy_at_f441(__p);
    }
}

impl allocator_traits<allocator<__hash_node_08ec>> {
    #[inline]
    pub unsafe fn construct_fec7(
        p1: allocator<__hash_node_08ec>,
        __p: *mut pair<usize, unique_ptr_i8_array>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const usize>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_f322(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_8392(
        p1: allocator<__hash_node_08ec>,
        __p: *mut pair<usize, unique_ptr_i8_array>,
        __args: *mut pair<usize, unique_ptr_i8_array>,
    ) {
        __construct_at_aa48(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_170d(p1: allocator<__hash_node_08ec>, __p: *mut pair<usize, unique_ptr_i8_array>) {
        __destroy_at_96d2(__p);
    }
}

impl allocator_traits<allocator_2b16> {
    #[inline]
    pub unsafe fn construct_bd27(
        p1: allocator_2b16,
        __p: *mut pair_const_usize_Global_Context,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut usize>,
        __args_5: tuple_Isolate_ptr_ref_f986,
    ) {
        __construct_at_a8f0(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_301c>> {
    #[inline]
    pub unsafe fn construct_7089(
        p1: allocator<__hash_node_301c>,
        __p: *mut pair<i32, u32>,
        __args: Builtin,
        __args_4: i32,
    ) {
        __construct_at_b2a3(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_55d5>> {
    #[inline]
    pub unsafe fn construct_0ae8(
        p1: allocator<__hash_node_55d5>,
        __p: *mut pair<InstanceType, unordered_map_string_i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const InstanceType>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_4d35(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_9ae3(
        p1: allocator<__hash_node_55d5>,
        __p: *mut pair<InstanceType, unordered_map_string_i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut InstanceType>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9fa6(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_10f8(
        p1: allocator<__hash_node_55d5>,
        __p: *mut pair<InstanceType, unordered_map_string_i32>,
    ) {
        __destroy_at_a379(__p);
    }
}

impl allocator_traits<allocator<__hash_node_ebb4>> {
    #[inline]
    pub unsafe fn construct_f1e0(
        p1: allocator<__hash_node_ebb4>,
        __p: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut Isolate>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c0b9(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_e350(
        p1: allocator<__hash_node_ebb4>,
        __p: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_27a3(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_5533(
        p1: allocator<__hash_node_ebb4>,
        __p: *mut pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
    ) {
        __destroy_at_bad6(__p);
    }
}

impl allocator_traits<allocator<__hash_node_013d>> {
    #[inline]
    pub unsafe fn construct_95e8(
        p1: allocator<__hash_node_013d>,
        __p: *mut pair<*mut MutablePage, isize>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut MutablePage>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9dfd(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_fc35> {
    #[inline]
    pub unsafe fn construct_b064(p1: allocator_fc35, __p: *mut pair_0cf4, __args: *mut pair_0cf4) {
        __construct_at_94bd(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8de4(
        p1: allocator_fc35,
        __p: *mut pair_0cf4,
        __args: internal_Tagged_c3d49<EphemeronHashTable>,
        __args_4: *mut flat_hash_set_i32_Hash_i32_e113,
    ) {
        __construct_at_6cb5(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_3c99(p1: allocator_fc35, __p: *mut pair_0cf4) { __destroy_at_ca13(__p); }
}

impl allocator_traits<allocator<__hash_node_be0e>> {
    #[inline]
    pub unsafe fn construct_3457(
        p1: allocator<__hash_node_be0e>,
        __p: *mut pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __args: Tagged_JSPrototype,
        __args_4: V8HeapExplorer_NativeContextTagInfo,
    ) {
        __construct_at_d5fc(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_911d>> {
    #[inline]
    pub unsafe fn construct_9a39(
        p1: allocator<__hash_node_911d>,
        __p: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut NativeModule>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_efe9(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_7eb3(
        p1: allocator<__hash_node_911d>,
        __p: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut NativeModule>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_46db(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_06ad(
        p1: allocator<__hash_node_911d>,
        __p: *mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
    ) {
        __destroy_at_9ce1(__p);
    }
}

impl allocator_traits<allocator_6c1c> {
    #[inline]
    pub unsafe fn construct_15b8(
        p1: allocator_6c1c,
        __p: *mut pair_const_String16_041c,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_62a5(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_3d92(p1: allocator_6c1c, __p: *mut pair_const_String16_041c) { __destroy_at_aae8(__p); }
}

impl allocator_traits<allocator<__hash_node_67c9>> {
    #[inline]
    pub unsafe fn construct_b2f8(
        p1: allocator<__hash_node_67c9>,
        __p: *mut pair<String16, unordered_set_i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_3a5e(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_d9f9(p1: allocator<__hash_node_67c9>, __p: *mut pair<String16, unordered_set_i32>) {
        __destroy_at_848a(__p);
    }
}

impl allocator_traits<allocator<__hash_node_4a94>> {
    #[inline]
    pub unsafe fn construct_5dee(
        p1: allocator<__hash_node_4a94>,
        __p: *mut pair<String16, *mut PropertyPreview>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_27e4(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_f208(
        p1: allocator<__hash_node_4a94>,
        __p: *mut pair<String16, *mut PropertyPreview>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_39cc(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_beb2(p1: allocator<__hash_node_4a94>, __p: *mut pair<String16, *mut PropertyPreview>) {
        __destroy_at_4db4(__p);
    }
}

impl allocator_traits_b719 {
    #[inline]
    pub unsafe fn construct_Request_Request_0(
        p1: allocator<__list_node<MemoryMeasurement_Request>>,
        __p: *mut MemoryMeasurement_Request,
        __args: *mut MemoryMeasurement_Request,
    ) {
        __construct_at_Request_Request_Request_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Request_0(
        p1: allocator<__list_node<MemoryMeasurement_Request>>,
        __p: *mut MemoryMeasurement_Request,
    ) {
        __destroy_at_Request(__p);
    }
}

impl allocator_traits<allocator<__state_i8>> {
    #[inline]
    pub unsafe fn construct___state_i8___state_i8_0(
        p1: allocator<__state_i8>,
        __p: *mut __state_i8,
        __args: *mut __state_i8,
    ) {
        __construct_at___state_i8_9c14(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy___state_i8_0(p1: allocator<__state_i8>, __p: *mut __state_i8) {
        __destroy_at___state_i8(__p);
    }
}

impl allocator_traits<allocator_37d1> {
    #[inline]
    pub unsafe fn construct_87f5(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair<*const i8, *const i8>,
    ) {
        __construct_at_274a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_926c(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair_const_string_const_string,
    ) {
        __construct_at_f08f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_90c8(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair_const_string_const_string,
    ) {
        __construct_at_6c56(__p, __args);
    }
}

impl allocator_traits<allocator_dbf3> {
    #[inline]
    pub unsafe fn construct_f547(
        p1: allocator_dbf3,
        __p: *mut pair_const_string_MeasureUnit,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9177(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_MeasureUnit_0(p1: allocator_dbf3, __p: *mut pair_const_string_MeasureUnit) {
        __destroy_at_pair_const_string_MeasureUnit(__p);
    }
}

impl allocator_traits<allocator<__tree_node_cc8f>> {
    #[inline]
    pub unsafe fn construct_bbb3(
        p1: allocator<__tree_node_cc8f>,
        __p: *mut pair<i32, Stack_Segment>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_13a8(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_84b9>> {
    #[inline]
    pub unsafe fn construct_e613(
        p1: allocator<__tree_node_84b9>,
        __p: *mut pair<i32, unordered_set_i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_ed84(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_fd44(p1: allocator<__tree_node_84b9>, __p: *mut pair<i32, unordered_set_i32>) {
        __destroy_at_pair_const_i32_unordered_set_i32(__p);
    }
}

impl allocator_traits<allocator<__tree_node_f713>> {
    #[inline]
    pub unsafe fn construct_c8f5(
        p1: allocator<__tree_node_f713>,
        __p: *mut pair<i32, JumpOptimizationInfo_JumpInfo>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_bd91(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_1ad7>> {
    #[inline]
    pub unsafe fn construct_5adf(
        p1: allocator<__tree_node_1ad7>,
        __p: *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_af78(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_i32_PerContextData_0(
        p1: allocator<__tree_node_1ad7>,
        __p: *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
    ) {
        __destroy_at_pair_const_i32_PerContextData(__p);
    }
}

impl allocator_traits<allocator<__tree_node_05fb>> {
    #[inline]
    pub unsafe fn construct_d3f6(
        p1: allocator<__tree_node_05fb>,
        __p: *mut pair<isize, unique_ptr_ProtocolPromiseHandler>,
        __args: isize,
        __args_4: *mut InjectedScript_ProtocolPromiseHandler,
    ) {
        __construct_at_c870(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_2a52(
        p1: allocator<__tree_node_05fb>,
        __p: *mut pair<isize, unique_ptr_ProtocolPromiseHandler>,
    ) {
        __destroy_at_f980(__p);
    }
}

impl allocator_traits<allocator_c2e5> {
    #[inline]
    pub unsafe fn construct_b3ce(
        p1: allocator_c2e5,
        __p: *mut pair_const_pair_i32_String16_f64,
        __args: piecewise_construct_t,
        __args_4: tuple_pair_i32_String16_ref,
        __args_5: __Cr_tuple_39ed7<*mut f64>,
    ) {
        __construct_at_2b84(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_55cf> {
    #[inline]
    pub unsafe fn construct_c4af(
        p1: allocator_55cf,
        __p: *mut pair_const_pair_i32_String16_i32,
        __args: piecewise_construct_t,
        __args_4: tuple_pair_i32_String16_ref,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_6ed2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_ce6d> {
    #[inline]
    pub unsafe fn construct_78b4(
        p1: allocator_ce6d,
        __p: *mut pair_const_string_pair_usize_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_5ebb(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_28b7> {
    #[inline]
    pub unsafe fn construct_f3d6(
        p1: allocator_28b7,
        __p: *mut pair_const_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_78c1(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_c6d6> {
    #[inline]
    pub unsafe fn construct_a862(
        p1: allocator_c6d6,
        __p: *mut pair_const_string_OrderedStats,
        __args: *mut pair_const_string_OrderedStats,
    ) {
        __construct_at_e308(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_OrderedStats_0(
        p1: allocator_c6d6,
        __p: *mut pair_const_string_OrderedStats,
    ) {
        __destroy_at_pair_const_string_OrderedStats(__p);
    }
}

impl allocator_traits<allocator_f909> {
    #[inline]
    pub unsafe fn construct_3280(
        p1: allocator_f909,
        __p: *mut pair_const_string_PhaseStats,
        __args: *mut pair_const_string_PhaseStats,
    ) {
        __construct_at_26a2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_PhaseStats_0(p1: allocator_f909, __p: *mut pair_const_string_PhaseStats) {
        __destroy_at_pair_const_string_PhaseStats(__p);
    }
}

impl allocator_traits<allocator<__tree_node___value_type_u8_u8_void_ptr>> {
    #[inline]
    pub unsafe fn construct_pair_const_u8_u8_u8_ref_i32_0(
        p1: allocator<__tree_node___value_type_u8_u8_void_ptr>,
        __p: *mut pair<u8, u8>,
        __args: u8,
        __args_4: i32,
    ) {
        __construct_at_pair_const_u8_u8_8ca9(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__tree_node_0f1e>> {
    #[inline]
    pub unsafe fn construct_c128(
        p1: allocator<__tree_node_0f1e>,
        __p: *mut pair<u32, vector_UniqueArray_i8>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const u32>,
        __args_5: __Cr_tuple_39ed7<*mut usize>,
    ) {
        __construct_at_46cc(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_c7ac(p1: allocator<__tree_node_0f1e>, __p: *mut pair<u32, vector_UniqueArray_i8>) {
        __destroy_at_1b5b(__p);
    }
}

impl allocator_traits<allocator_4deb> {
    #[inline]
    pub unsafe fn construct_1eb2(
        p1: allocator_4deb,
        __p: *mut pair_const_u32_NameMap,
        __args: *mut pair_const_u32_NameMap,
    ) {
        __construct_at_ee69(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_u32_NameMap_0(p1: allocator_4deb, __p: *mut pair_const_u32_NameMap) {
        __destroy_at_pair_const_u32_NameMap(__p);
    }
}

impl allocator_traits<allocator_f4fb> {
    #[inline]
    pub unsafe fn construct_2522(
        p1: allocator_f4fb,
        __p: *mut pair_Isolate_ptr_3e0a,
        __args: *mut pair_Isolate_ptr_3e0a,
    ) {
        __construct_at_a8e0(__p, __args);
    }
}

impl allocator_traits<allocator<__tree_node_adf4>> {
    #[inline]
    pub unsafe fn construct_636b(
        p1: allocator<__tree_node_adf4>,
        __p: *mut pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_55be(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_97bc>> {
    #[inline]
    pub unsafe fn construct_93b6(
        p1: allocator<__tree_node_97bc>,
        __p: *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const OpIndex>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_6b79(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_40d1(
        p1: allocator<__tree_node_97bc>,
        __p: *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>,
    ) {
        __destroy_at_62f5(__p);
    }
}

impl allocator_traits<allocator<__tree_node_e851>> {
    #[inline]
    pub unsafe fn construct_deae(
        p1: allocator<__tree_node_e851>,
        __p: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
        __args: *const NativeModuleCache_Key,
        __args_4: *mut optional_weak_ptr_NativeModule,
    ) {
        __construct_at_4d33(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_9753(
        p1: allocator<__tree_node_e851>,
        __p: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
        __args: *mut NativeModuleCache_Key,
        __args_4: *const nullopt_t,
    ) {
        __construct_at_cda5(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_58e8(
        p1: allocator<__tree_node_e851>,
        __p: *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    ) {
        __destroy_at_51af(__p);
    }
}

impl allocator_traits<allocator<__tree_node_2b94>> {
    #[inline]
    pub unsafe fn construct_e1f1(
        p1: allocator<__tree_node_2b94>,
        __p: *mut pair<String16, unique_ptr_Location>,
        __args: *const String16,
        __args_4: *mut unique_ptr_Location,
    ) {
        __construct_at_7142(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_6549(p1: allocator<__tree_node_2b94>, __p: *mut pair<String16, unique_ptr_Location>) {
        __destroy_at_2ecc(__p);
    }
}

impl allocator_traits<allocator<__tree_node_3e1f>> {
    #[inline]
    pub unsafe fn construct_b089(
        p1: allocator<__tree_node_3e1f>,
        __p: *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_89b2(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_6f62(
        p1: allocator<__tree_node_3e1f>,
        __p: *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
    ) {
        __destroy_at_1820(__p);
    }
}

impl allocator_traits<allocator_pair_i32_String16> {
    #[inline]
    pub unsafe fn construct_c538(
        p1: allocator_pair_i32_String16,
        __p: *mut pair<i32, String16>,
        __args: *mut pair<i32, String16>,
    ) {
        __construct_at_848d(__p, __args);
    }
}

impl allocator_traits<allocator<pair_9527>> {
    #[inline]
    pub unsafe fn construct_a97a(
        p1: allocator<pair_9527>,
        __p: *mut pair_9527,
        __args: shared_ptr<TaskRunner>,
        __args_4: *mut unique_ptr_LogCodesTask,
    ) {
        __construct_at_2bc3(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_1cc2(p1: allocator<pair_9527>, __p: *mut pair_9527) { __destroy_at_c124(__p); }
}

impl allocator_traits<allocator<pair_shared_ptr_NativeModule_bool>> {
    #[inline]
    pub unsafe fn construct_d333(
        p1: allocator<pair_shared_ptr_NativeModule_bool>,
        __p: *mut pair_shared_ptr_NativeModule_bool,
        __args: *mut shared_ptr<NativeModule>,
        __args_4: *mut bool,
    ) {
        __construct_at_dcba(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_99b9(
        p1: allocator<pair_shared_ptr_NativeModule_bool>,
        __p: *mut pair_shared_ptr_NativeModule_bool,
    ) {
        __destroy_at_d435(__p);
    }
}

impl allocator_traits<allocator<pair_const_string_const_string>> {
    #[inline]
    pub unsafe fn construct_7849(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair_const_string_const_string,
    ) {
        __construct_at_40e8(__p, __args);
    }
}

impl allocator_traits<allocator<pair_u32_CallTargetVector>> {
    #[inline]
    pub unsafe fn construct_8c0b(
        p1: allocator<pair_u32_CallTargetVector>,
        __p: *mut pair_u32_CallTargetVector,
        __args: u32,
        __args_4: *mut base_SmallVector_fb147<CallTarget, 4>,
    ) {
        __construct_at_a735(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_pair_usize_const_i8_ptr> {
    #[inline]
    pub unsafe fn construct_pair_usize_const_i8_ptr_0(
        p1: allocator_pair_usize_const_i8_ptr,
        __p: *mut pair<usize, *const i8>,
    ) {
        __construct_at_f7f1(__p);
    }
}

impl allocator_traits<allocator_pair_usize_usize> {
    #[inline]
    pub unsafe fn construct_pair_usize_usize_dc97(
        p1: allocator_pair_usize_usize,
        __p: *mut pair<usize, usize>,
        __args: usize,
        __args_4: u32,
    ) {
        __construct_at_pair_usize_usize_75cd(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_pair_usize_usize_i32_usize_ref_0(
        p1: allocator_pair_usize_usize,
        __p: *mut pair<usize, usize>,
        __args: i32,
        __args_4: usize,
    ) {
        __construct_at_pair_usize_usize_aa1c(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<pair_Global_Context_const_i8_ptr>> {
    #[inline]
    pub unsafe fn construct_d72a(
        p1: allocator<pair_Global_Context_const_i8_ptr>,
        __p: *mut pair_Global_Context_const_i8_ptr,
        __args: *mut pair_Global_Context_const_i8_ptr,
    ) {
        __construct_at_f88e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c241(
        p1: allocator<pair_Global_Context_const_i8_ptr>,
        __p: *mut pair_Global_Context_const_i8_ptr,
        __args: *mut Global<Context>,
        __args_4: *mut *const i8,
    ) {
        __construct_at_2e78(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_f992(
        p1: allocator<pair_Global_Context_const_i8_ptr>,
        __p: *mut pair_Global_Context_const_i8_ptr,
    ) {
        __destroy_at_pair_Global_Context_const_i8_ptr(__p);
    }
}

impl allocator_traits<allocator_pair_VariableProxy_ptr_i32> {
    #[inline]
    pub unsafe fn construct_pair_VariableProxy_ptr_i32_0(
        p1: allocator_pair_VariableProxy_ptr_i32,
        __p: *mut pair<*mut VariableProxy, i32>,
    ) {
        __construct_at_3e6d(__p);
    }
}

impl allocator_traits<allocator_772a> {
    #[inline]
    pub unsafe fn construct_8bf6(
        p1: allocator_772a,
        __p: *mut pair<String16, unique_ptr_DictionaryValue>,
        __args: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) {
        __construct_at_e5d3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_7ecc(p1: allocator_772a, __p: *mut pair<String16, unique_ptr_DictionaryValue>) {
        __destroy_at_642b(__p);
    }
}

impl allocator_traits<allocator_ssub_match> {
    #[inline]
    pub unsafe fn construct_ssub_match_0(p1: allocator_ssub_match, __p: *mut sub_match<__wrap_iter<*const i8>>) {
        __construct_at_ssub_match_ssub_match_ptr(__p);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
    ) {
        __construct_at_string_string_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_string_i8_ptr_usize_ref_0(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut i8,
        __args_4: usize,
    ) {
        __construct_at_string_i8_ptr_0ada(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_string_const_i8_ptr_usize_0(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *const i8,
        __args_4: usize,
    ) {
        __construct_at_string_7dd7(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut basic_string<i8>,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_9f8dd(__p, __args);
    }
}

impl allocator_traits<allocator_string_view> {
    #[inline]
    pub unsafe fn construct_string_view_const_i8_ptr_usize_0(
        p1: allocator_string_view,
        __p: *mut basic_string_view<i8, char_traits_i8>,
        __args: *const i8,
        __args_4: usize,
    ) {
        __construct_at_string_view_b4ec(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_Flag_ptr_Flag_ptr>> {
    #[inline]
    pub unsafe fn construct_6db2(
        p1: allocator<tuple_Flag_ptr_Flag_ptr>,
        __p: *mut tuple_Flag_ptr_Flag_ptr,
        __args: *mut Flag,
        __args_4: *mut Flag,
    ) {
        __construct_at_9337(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_Tagged_HeapObject_SlotType_usize>> {
    #[inline]
    pub unsafe fn construct_da88(
        p1: allocator<tuple_Tagged_HeapObject_SlotType_usize>,
        __p: *mut tuple_Tagged_HeapObject_SlotType_usize,
        __args: Tagged_HeapObject,
        __args_4: SlotType,
        __args_5: usize,
    ) {
        __construct_at_f637(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<unique_ptr_UpdatingItem>> {
    #[inline]
    pub unsafe fn construct_05a8(
        p1: allocator<unique_ptr_UpdatingItem>,
        __p: *mut unique_ptr_UpdatingItem,
        __args: *mut unique_ptr_RememberedSetUpdatingItem,
    ) {
        __construct_at_6004(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_unique_ptr_UpdatingItem_0(
        p1: allocator<unique_ptr_UpdatingItem>,
        __p: *mut unique_ptr_UpdatingItem,
    ) {
        __destroy_at_unique_ptr_UpdatingItem(__p);
    }
}

impl allocator_traits<allocator<unordered_map_9342>> {
    #[inline]
    pub unsafe fn construct_3a20(
        p1: allocator<unordered_map_9342>,
        __p: *mut unordered_map_9342,
        __args: *mut unordered_map_9342,
    ) {
        __construct_at_e677(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_06e1(p1: allocator<unordered_map_9342>, __p: *mut unordered_map_9342) {
        __destroy_at_8f69(__p);
    }
}

impl allocator_traits<allocator<vector_JsType>> {
    #[inline]
    pub unsafe fn construct_vector_u8_vector_u8_ref_0(
        p1: allocator<vector_JsType>,
        __p: *mut vector_JsType,
        __args: *const vector_JsType,
    ) {
        __construct_at_vector_u8_1c87(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_vector_u8_8572(
        p1: allocator<vector_JsType>,
        __p: *mut vector_JsType,
        __args: __wrap_iter<*const u8>,
        __args_4: __wrap_iter<*const u8>,
    ) {
        __construct_at_vector_u8_d4f8(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn construct_d470(
        p1: allocator<weak_ptr<NativeModule>>,
        __p: *mut weak_ptr<NativeModule>,
        __args: weak_ptr<NativeModule>,
    ) {
        __construct_at_a91a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_weak_ptr_NativeModule_0(
        p1: allocator<weak_ptr<NativeModule>>,
        __p: *mut weak_ptr<NativeModule>,
    ) {
        __destroy_at_weak_ptr_NativeModule(__p);
    }
}

impl allocator_traits<allocator<u8>> {
    #[inline]
    pub unsafe fn construct_u8_u16_ref_0(p1: allocator<u8>, __p: *mut u8, __args: u16) {
        __construct_at_u8_u16_ref_u8_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<usize>> {
    #[inline]
    pub unsafe fn construct_usize_i32_0(p1: allocator<usize>, __p: *mut usize, __args: i32) {
        __construct_at_usize_i32_usize_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<AllocationProfile_Node>> {
    #[inline]
    pub unsafe fn construct_Node_Node_0(
        p1: allocator<AllocationProfile_Node>,
        __p: *mut AllocationProfile_Node,
        __args: *mut AllocationProfile_Node,
    ) {
        __construct_at_Node_Node_Node_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Node_0(p1: allocator<AllocationProfile_Node>, __p: *mut AllocationProfile_Node) {
        __destroy_at_Node(__p);
    }
}

impl allocator_traits<allocator<CompiledWasmModule>> {
    #[inline]
    pub unsafe fn construct_d91e(
        p1: allocator<CompiledWasmModule>,
        __p: *mut CompiledWasmModule,
        __args: *mut CompiledWasmModule,
    ) {
        __construct_at_8313(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CompiledWasmModule_0(p1: allocator<CompiledWasmModule>, __p: *mut CompiledWasmModule) {
        __destroy_at_CompiledWasmModule(__p);
    }
}

impl allocator_traits<allocator<CpuProfileDeoptInfo>> {
    #[inline]
    pub unsafe fn construct_0efc(
        p1: allocator<CpuProfileDeoptInfo>,
        __p: *mut CpuProfileDeoptInfo,
        __args: *mut CpuProfileDeoptInfo,
    ) {
        __construct_at_5fc3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CpuProfileDeoptInfo_0(p1: allocator<CpuProfileDeoptInfo>, __p: *mut CpuProfileDeoptInfo) {
        __destroy_at_CpuProfileDeoptInfo(__p);
    }
}

impl allocator_traits<allocator<HeapStatsUpdate>> {
    #[inline]
    pub unsafe fn construct_HeapStatsUpdate_9488(
        p1: allocator<HeapStatsUpdate>,
        __p: *mut HeapStatsUpdate,
        __args: u32,
        __args_4: u32,
        __args_5: u32,
    ) {
        __construct_at_HeapStatsUpdate_5cd3(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<WasmModuleCompilation_Impl_Resolver>> {
    #[inline]
    pub unsafe fn __Cr_construct_Resolver_0_allocator_Resolver_ref_Resolver_ptr_361_3edf9(
        p1: allocator<WasmModuleCompilation_Impl_Resolver>,
        __p: *mut WasmModuleCompilation_Impl_Resolver,
    ) {
        __construct_at_Resolver_Resolver_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_Resolver_0(
        p1: allocator<WasmModuleCompilation_Impl_Resolver>,
        __p: *mut WasmModuleCompilation_Impl_Resolver,
    ) {
        __destroy_at_Resolver(__p);
    }
}

impl allocator_traits<allocator<WasmStreaming>> {
    #[inline]
    pub unsafe fn construct_WasmStreaming_ce6b(
        p1: allocator<WasmStreaming>,
        __p: *mut WasmStreaming,
        __args: *mut unique_ptr_WasmStreamingImpl,
    ) {
        __construct_at_WasmStreaming_31ba(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_WasmStreaming_0(p1: allocator<WasmStreaming>, __p: *mut WasmStreaming) {
        __destroy_at_WasmStreaming(__p);
    }
}

impl allocator_traits<allocator<AddressRegion>> {
    #[inline]
    pub unsafe fn construct_AddressRegion_303a(
        p1: allocator<AddressRegion>,
        __p: *mut AddressRegion,
        __args: usize,
        __args_4: usize,
    ) {
        __construct_at_AddressRegion_c9af(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_SmallVector_OpIndex_2> {
    #[inline]
    pub unsafe fn construct_SmallVector_OpIndex_2_0(
        p1: allocator_SmallVector_OpIndex_2,
        __p: *mut base_SmallVector_fb147<OpIndex, 2>,
    ) {
        __construct_at_e1e3(__p);
    }

    #[inline]
    pub unsafe fn destroy_SmallVector_OpIndex_2_0(
        p1: allocator_SmallVector_OpIndex_2,
        __p: *mut base_SmallVector_fb147<OpIndex, 2>,
    ) {
        __destroy_at_SmallVector_OpIndex_2(__p);
    }
}

impl allocator_traits_allocator_UniqueArray_i8 {
    #[inline]
    pub unsafe fn construct_UniqueArray_i8_0(p1: allocator<UniqueArray<i8>>, __p: *mut UniqueArray<i8>) {
        __construct_at_UniqueArray_i8_47d0(__p);
    }

    #[inline]
    pub unsafe fn construct_UniqueArray_i8_UniqueArray_i8_0(
        p1: allocator<UniqueArray<i8>>,
        __p: *mut UniqueArray<i8>,
        __args: *mut UniqueArray<i8>,
    ) {
        __construct_at_UniqueArray_i8_629b(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_UniqueArray_i8_0(p1: allocator<UniqueArray<i8>>, __p: *mut UniqueArray<i8>) {
        __destroy_at_UniqueArray_i8(__p);
    }
}

impl allocator_traits<allocator_UniqueArray_const_u8> {
    #[inline]
    pub unsafe fn construct_b298(
        p1: allocator_UniqueArray_const_u8,
        __p: *mut UniqueArray<u8, *const u8>,
        __args: *mut UniqueArray<u8, *const u8>,
    ) {
        __construct_at_55c8(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_UniqueArray_const_u8_0(
        p1: allocator_UniqueArray_const_u8,
        __p: *mut UniqueArray<u8, *const u8>,
    ) {
        __destroy_at_UniqueArray_const_u8(__p);
    }
}

impl allocator_traits<allocator<BreakLocation>> {
    #[inline]
    pub unsafe fn construct_BreakLocation_ea1f(
        p1: allocator<BreakLocation>,
        __p: *mut BreakLocation,
        __args: i32,
        __args_4: i32,
        __args_5: BreakLocationType,
    ) {
        __construct_at_BreakLocation_44d4(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_BreakLocation_4ca8(
        p1: allocator<BreakLocation>,
        __p: *mut BreakLocation,
        __args: i32,
        __args_4: u32,
        __args_5: BreakLocationType,
    ) {
        __construct_at_BreakLocation_7a7a(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<AsyncCompilationResolver>> {
    #[inline]
    pub unsafe fn construct_f2c7(
        p1: allocator<AsyncCompilationResolver>,
        __p: *mut AsyncCompilationResolver,
        __args: *mut crate::include::v8_isolate::Isolate,
        __args_4: Local<Context>,
        __args_5: Local<Promise_Resolver>,
    ) {
        __construct_at_da71(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_AsyncCompilationResolver_0(
        p1: allocator<AsyncCompilationResolver>,
        __p: *mut AsyncCompilationResolver,
    ) {
        __destroy_at_AsyncCompilationResolver(__p);
    }
}

impl allocator_traits<allocator<AsyncInstantiateCompileResultResolver>> {
    #[inline]
    pub unsafe fn construct_2b5b(
        p1: allocator<AsyncInstantiateCompileResultResolver>,
        __p: *mut AsyncInstantiateCompileResultResolver,
        __args: *mut crate::include::v8_isolate::Isolate,
        __args_4: Local<Context>,
        __args_5: Local<Promise_Resolver>,
        __args_6: Local<Value>,
    ) {
        __construct_at_537c(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_dfa4(
        p1: allocator<AsyncInstantiateCompileResultResolver>,
        __p: *mut AsyncInstantiateCompileResultResolver,
    ) {
        __destroy_at_c5ca(__p);
    }
}

impl allocator_traits<allocator<CodeCacheForTesting>> {
    #[inline]
    pub unsafe fn construct_CodeCacheForTesting_0(p1: allocator<CodeCacheForTesting>, __p: *mut CodeCacheForTesting) {
        __construct_at_19d1(__p);
    }

    #[inline]
    pub unsafe fn destroy_CodeCacheForTesting_0(p1: allocator<CodeCacheForTesting>, __p: *mut CodeCacheForTesting) {
        __destroy_at_CodeCacheForTesting(__p);
    }
}

impl allocator_traits<allocator<CppgcPlatformAdapter>> {
    #[inline]
    pub unsafe fn construct_782f(
        p1: allocator<CppgcPlatformAdapter>,
        __p: *mut CppgcPlatformAdapter,
        __args: *mut Platform,
    ) {
        __construct_at_7869(__p, __args);
    }
}

impl allocator_traits<allocator<DefaultInSandboxAllocator>> {
    #[inline]
    pub unsafe fn construct_1d83(
        p1: allocator<DefaultInSandboxAllocator>,
        __p: *mut DefaultInSandboxAllocator,
        __args: *mut Sandbox,
    ) {
        __construct_at_840d(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DefaultInSandboxAllocator_0(
        p1: allocator<DefaultInSandboxAllocator>,
        __p: *mut DefaultInSandboxAllocator,
    ) {
        __destroy_at_DefaultInSandboxAllocator(__p);
    }
}

impl allocator_traits<allocator<Part>> {
    #[inline]
    pub unsafe fn construct_Part_Part_0(p1: allocator<Part>, __p: *mut Part, __args: *mut Part) {
        __construct_at_Part_Part_Part_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Part_0(p1: allocator<Part>, __p: *mut Part) { __destroy_at_Part(__p); }
}

impl allocator_traits<allocator<PatternData>> {
    #[inline]
    pub unsafe fn construct_PatternData_PatternData_ref_0(
        p1: allocator<PatternData>,
        __p: *mut PatternData,
        __args: *const PatternData,
    ) {
        __construct_at_PatternData_8313(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_PatternData_PatternData_0(
        p1: allocator<PatternData>,
        __p: *mut PatternData,
        __args: *mut PatternData,
    ) {
        __construct_at_PatternData_a535(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PatternData_0(p1: allocator<PatternData>, __p: *mut PatternData) {
        __destroy_at_PatternData(__p);
    }
}

impl allocator_traits<allocator<PatternItem>> {
    #[inline]
    pub unsafe fn construct_PatternItem_PatternItem_ref_0(
        p1: allocator<PatternItem>,
        __p: *mut PatternItem,
        __args: *const PatternItem,
    ) {
        __construct_at_PatternItem_dc5e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_PatternItem_PatternItem_0(
        p1: allocator<PatternItem>,
        __p: *mut PatternItem,
        __args: *mut PatternItem,
    ) {
        __construct_at_PatternItem_d236(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PatternItem_0(p1: allocator<PatternItem>, __p: *mut PatternItem) {
        __destroy_at_PatternItem(__p);
    }
}

impl allocator_traits<allocator<PatternMap>> {
    #[inline]
    pub unsafe fn construct_PatternMap_PatternMap_ref_0(
        p1: allocator<PatternMap>,
        __p: *mut PatternMap,
        __args: *const PatternMap,
    ) {
        __construct_at_PatternMap_6231(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PatternMap_0(p1: allocator<PatternMap>, __p: *mut PatternMap) {
        __destroy_at_PatternMap(__p);
    }
}

impl allocator_traits<allocator<SharedFunctionInfoAndCount>> {
    #[inline]
    pub unsafe fn construct_3ff1(
        p1: allocator<SharedFunctionInfoAndCount>,
        __p: *mut SharedFunctionInfoAndCount,
        __args: Handle<SharedFunctionInfo>,
        __args_4: u32,
    ) {
        __construct_at_1c6e(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<CodeCommentEntry>> {
    #[inline]
    pub unsafe fn construct_CodeCommentEntry_42b9(
        p1: allocator<CodeCommentEntry>,
        __p: *mut CodeCommentEntry,
        __args: *mut CodeCommentEntry,
    ) {
        __construct_at_CodeCommentEntry_8cd0(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CodeCommentEntry_0(p1: allocator<CodeCommentEntry>, __p: *mut CodeCommentEntry) {
        __destroy_at_CodeCommentEntry(__p);
    }
}

impl allocator_traits<allocator<ContextWorklistPair>> {
    #[inline]
    pub unsafe fn construct_ef01(
        p1: allocator<ContextWorklistPair>,
        __p: *mut ContextWorklistPair,
        __args: *mut ContextWorklistPair,
    ) {
        __construct_at_559e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ContextWorklistPair_0(p1: allocator<ContextWorklistPair>, __p: *mut ContextWorklistPair) {
        __destroy_at_ContextWorklistPair(__p);
    }
}

impl allocator_traits<allocator<Counters>> {
    #[inline]
    pub unsafe fn construct_Counters_Isolate_ptr_0(p1: allocator<Counters>, __p: *mut Counters, __args: *mut Isolate) {
        __construct_at_Counters_5fe4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Counters_0(p1: allocator<Counters>, __p: *mut Counters) { __destroy_at_Counters(__p); }
}

impl allocator_traits<allocator<CoverageBlock>> {
    #[inline]
    pub unsafe fn construct_CoverageBlock_0(p1: allocator<CoverageBlock>, __p: *mut CoverageBlock) {
        __construct_at_CoverageBlock_CoverageBlock_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_CoverageBlock_0f97(
        p1: allocator<CoverageBlock>,
        __p: *mut CoverageBlock,
        __args: i32,
        __args_4: i32,
        __args_5: i32,
    ) {
        __construct_at_CoverageBlock_76d5(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_CoverageBlock_u32_u32_u32_ref_0(
        p1: allocator<CoverageBlock>,
        __p: *mut CoverageBlock,
        __args: u32,
        __args_4: u32,
        __args_5: u32,
    ) {
        __construct_at_CoverageBlock_e429(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<CoverageFunction>> {
    #[inline]
    pub unsafe fn construct_CoverageFunction_9d89(
        p1: allocator<CoverageFunction>,
        __p: *mut CoverageFunction,
        __args: *mut CoverageFunction,
    ) {
        __construct_at_CoverageFunction_78ab(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_CoverageFunction_5936(
        p1: allocator<CoverageFunction>,
        __p: *mut CoverageFunction,
        __args: *mut CoverageFunction,
    ) {
        __construct_at_CoverageFunction_613d(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CoverageFunction_0(p1: allocator<CoverageFunction>, __p: *mut CoverageFunction) {
        __destroy_at_CoverageFunction(__p);
    }
}

impl allocator_traits<allocator<CoverageScript>> {
    #[inline]
    pub unsafe fn construct_CoverageScript_CoverageScript_0(
        p1: allocator<CoverageScript>,
        __p: *mut CoverageScript,
        __args: *mut CoverageScript,
    ) {
        __construct_at_CoverageScript_97e3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CoverageScript_0(p1: allocator<CoverageScript>, __p: *mut CoverageScript) {
        __destroy_at_CoverageScript(__p);
    }
}

impl allocator_traits<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>> {
    #[inline]
    pub unsafe fn construct_3487(
        p1: allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
        __p: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
        __args: *const DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        __construct_at_2741(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9fd4(
        p1: allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
        __p: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
        __args: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        __construct_at_b386(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ContextChainElement_0(
        p1: allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
        __p: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        __destroy_at_ContextChainElement(__p);
    }
}

impl allocator_traits<allocator<DeferredFinalizationJobData>> {
    #[inline]
    pub unsafe fn construct_de0a(
        p1: allocator<DeferredFinalizationJobData>,
        __p: *mut DeferredFinalizationJobData,
        __args: *mut DeferredFinalizationJobData,
    ) {
        __construct_at_6501(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_51c0(
        p1: allocator<DeferredFinalizationJobData>,
        __p: *mut DeferredFinalizationJobData,
        __args: *mut Isolate,
        __args_4: Handle<SharedFunctionInfo>,
        __args_5: *mut unique_ptr_UnoptimizedCompilationJob,
    ) {
        __construct_at_e09c(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_e80f(
        p1: allocator<DeferredFinalizationJobData>,
        __p: *mut DeferredFinalizationJobData,
        __args: *mut LocalIsolate,
        __args_4: Handle<SharedFunctionInfo>,
        __args_5: *mut unique_ptr_UnoptimizedCompilationJob,
    ) {
        __construct_at_7f43(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_DeferredFinalizationJobData_0(
        p1: allocator<DeferredFinalizationJobData>,
        __p: *mut DeferredFinalizationJobData,
    ) {
        __destroy_at_DeferredFinalizationJobData(__p);
    }
}

impl allocator_traits<allocator<DeoptimizationLiteral>> {
    #[inline]
    pub unsafe fn construct_DeoptimizationLiteral_0(
        p1: allocator<DeoptimizationLiteral>,
        __p: *mut DeoptimizationLiteral,
    ) {
        __construct_at_d91b(__p);
    }
}

impl allocator_traits<allocator<EntrySourceLocation>> {
    #[inline]
    pub unsafe fn construct_4500(
        p1: allocator<EntrySourceLocation>,
        __p: *mut EntrySourceLocation,
        __args: i32,
        __args_4: i32,
        __args_5: i32,
        __args_6: i32,
        __args_7: i32,
    ) {
        __construct_at_9922(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }
}

impl allocator_traits<allocator<FinalizeUnoptimizedCompilationData>> {
    #[inline]
    pub unsafe fn construct_025d(
        p1: allocator<FinalizeUnoptimizedCompilationData>,
        __p: *mut FinalizeUnoptimizedCompilationData,
        __args: *mut Isolate,
        __args_4: Handle<SharedFunctionInfo>,
        __args_5: MaybeHandle<CoverageInfo>,
        __args_6: TimeDelta,
        __args_7: TimeDelta,
    ) {
        __construct_at_91cb(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_3f04(
        p1: allocator<FinalizeUnoptimizedCompilationData>,
        __p: *mut FinalizeUnoptimizedCompilationData,
        __args: *mut LocalIsolate,
        __args_4: Handle<SharedFunctionInfo>,
        __args_5: MaybeHandle<CoverageInfo>,
        __args_6: TimeDelta,
        __args_7: TimeDelta,
    ) {
        __construct_at_4320(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }
}

impl allocator_traits<allocator<FutexManagedObjectWaitList>> {
    #[inline]
    pub unsafe fn construct_FutexManagedObjectWaitList_0(
        p1: allocator<FutexManagedObjectWaitList>,
        __p: *mut FutexManagedObjectWaitList,
    ) {
        __construct_at_7cf5(__p);
    }
}

impl allocator_traits<allocator<GCCallbacks_CallbackData>> {
    #[inline]
    pub unsafe fn construct_CallbackData_c405(
        p1: allocator<GCCallbacks_CallbackData>,
        __p: *mut GCCallbacks_CallbackData,
        __args: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_4: *mut crate::include::v8_isolate::Isolate,
        __args_5: GCType,
        __args_6: *mut rt::c_void,
    ) {
        __construct_at_CallbackData_2ea8(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits<allocator<GCCallbacksInSafepoint_CallbackData>> {
    #[inline]
    pub unsafe fn construct_CallbackData_c551(
        p1: allocator<GCCallbacksInSafepoint_CallbackData>,
        __p: *mut GCCallbacksInSafepoint_CallbackData,
        __args: Option<unsafe fn(*mut rt::c_void)>,
        __args_4: *mut rt::c_void,
        __args_5: GCCallbacksInSafepoint_GCType,
    ) {
        __construct_at_CallbackData_fc7b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_Handle_BytecodeArray {
    #[inline]
    pub unsafe fn construct_81e0(
        p1: allocator<Handle<BytecodeArray>>,
        __p: *mut Handle<BytecodeArray>,
        __args: internal_Tagged_c3d49<BytecodeArray>,
        __args_4: *mut LocalHeap,
    ) {
        __construct_at_de6b(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Handle_Object {
    #[inline]
    pub unsafe fn construct_Handle_Object_0(p1: allocator<Handle<Object>>, __p: *mut Handle<Object>) {
        __construct_at_Handle_Object_Handle_Object_ptr(__p);
    }
}

impl allocator_traits<allocator<HeapEntry>> {
    #[inline]
    pub unsafe fn construct_HeapEntry_bc0d(
        p1: allocator<HeapEntry>,
        __p: *mut HeapEntry,
        __args: *mut HeapSnapshot,
        __args_4: i32,
        __args_5: HeapEntry_Type,
        __args_6: *const i8,
        __args_7: u32,
        __args_8: usize,
        __args_9: u32,
    ) {
        __construct_at_HeapEntry_f8aa(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9);
    }
}

impl allocator_traits<allocator<HeapGraphEdge>> {
    #[inline]
    pub unsafe fn construct_HeapGraphEdge_6e71(
        p1: allocator<HeapGraphEdge>,
        __p: *mut HeapGraphEdge,
        __args: HeapGraphEdge_Type,
        __args_4: *const i8,
        __args_5: *mut HeapEntry,
        __args_6: *mut HeapEntry,
    ) {
        __construct_at_HeapGraphEdge_467c(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_HeapGraphEdge_b0d3(
        p1: allocator<HeapGraphEdge>,
        __p: *mut HeapGraphEdge,
        __args: HeapGraphEdge_Type,
        __args_4: i32,
        __args_5: *mut HeapEntry,
        __args_6: *mut HeapEntry,
    ) {
        __construct_at_HeapGraphEdge_3257(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits<allocator<HeapObjectsMap_EntryInfo>> {
    #[inline]
    pub unsafe fn construct_EntryInfo_i32_ee4a(
        p1: allocator<HeapObjectsMap_EntryInfo>,
        __p: *mut HeapObjectsMap_EntryInfo,
        __args: i32,
        __args_4: usize,
        __args_5: i32,
        __args_6: bool,
    ) {
        __construct_at_EntryInfo_i32_12d0(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits<allocator<HeapObjectsMap_TimeInterval>> {
    #[inline]
    pub unsafe fn construct_TimeInterval_u32_ref_0(
        p1: allocator<HeapObjectsMap_TimeInterval>,
        __p: *mut HeapObjectsMap_TimeInterval,
        __args: u32,
    ) {
        __construct_at_TimeInterval_7fdd(__p, __args);
    }
}

impl allocator_traits<allocator<ICInfo>> {
    #[inline]
    pub unsafe fn construct_ICInfo_0(p1: allocator<ICInfo>, __p: *mut ICInfo) { __construct_at_ICInfo_ICInfo_ptr(__p); }
}

impl allocator_traits<allocator<IcuBreakIteratorWithText>> {
    #[inline]
    pub unsafe fn construct_d651(
        p1: allocator<IcuBreakIteratorWithText>,
        __p: *mut IcuBreakIteratorWithText,
        __args: *mut unique_ptr_BreakIterator,
    ) {
        __construct_at_5d25(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c6d1(
        p1: allocator<IcuBreakIteratorWithText>,
        __p: *mut IcuBreakIteratorWithText,
        __args: *mut Isolate,
        __args_4: *mut unique_ptr_BreakIterator,
        __args_5: *mut DirectHandle<String_>,
    ) {
        __construct_at_6146(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_IcuBreakIteratorWithText_0(
        p1: allocator<IcuBreakIteratorWithText>,
        __p: *mut IcuBreakIteratorWithText,
    ) {
        __destroy_at_IcuBreakIteratorWithText(__p);
    }
}

impl allocator_traits<allocator<JumpTableInfoEntry>> {
    #[inline]
    pub unsafe fn construct_014e(
        p1: allocator<JumpTableInfoEntry>,
        __p: *mut JumpTableInfoEntry,
        __args: u32,
        __args_4: i32,
    ) {
        __construct_at_f24f(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<MemoryPool_PooledVirtualMemory>> {
    #[inline]
    pub unsafe fn construct_e7a9(
        p1: allocator<MemoryPool_PooledVirtualMemory>,
        __p: *mut MemoryPool_PooledVirtualMemory,
        __args: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __construct_at_ecae(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PooledVirtualMemory_0(
        p1: allocator<MemoryPool_PooledVirtualMemory>,
        __p: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __destroy_at_PooledVirtualMemory(__p);
    }
}

impl allocator_traits<allocator<OperationsBarrier>> {
    #[inline]
    pub unsafe fn construct_OperationsBarrier_0(p1: allocator<OperationsBarrier>, __p: *mut OperationsBarrier) {
        __construct_at_4d08(__p);
    }

    #[inline]
    pub unsafe fn destroy_OperationsBarrier_0(p1: allocator<OperationsBarrier>, __p: *mut OperationsBarrier) {
        __destroy_at_OperationsBarrier(__p);
    }
}

impl allocator_traits<allocator<PerClientSafepointData>> {
    #[inline]
    pub unsafe fn construct_ee6b(
        p1: allocator<PerClientSafepointData>,
        __p: *mut PerClientSafepointData,
        __args: *mut Isolate,
    ) {
        __construct_at_6837(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c99c(
        p1: allocator<PerClientSafepointData>,
        __p: *mut PerClientSafepointData,
        __args: *mut PerClientSafepointData,
    ) {
        __construct_at_45b4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PerClientSafepointData_0(
        p1: allocator<PerClientSafepointData>,
        __p: *mut PerClientSafepointData,
    ) {
        __destroy_at_PerClientSafepointData(__p);
    }
}

impl allocator_traits<allocator<PooledPage>> {
    #[inline]
    pub unsafe fn construct_PooledPage_PooledPage_0(
        p1: allocator<PooledPage>,
        __p: *mut PooledPage,
        __args: *mut PooledPage,
    ) {
        __construct_at_PooledPage_67ce(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PooledPage_0(p1: allocator<PooledPage>, __p: *mut PooledPage) {
        __destroy_at_PooledPage(__p);
    }
}

impl allocator_traits<allocator<PropertyDescriptor>> {
    #[inline]
    pub unsafe fn construct_PropertyDescriptor_0(p1: allocator<PropertyDescriptor>, __p: *mut PropertyDescriptor) {
        __construct_at_7c8c(__p);
    }
}

impl allocator_traits<allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>> {
    #[inline]
    pub unsafe fn construct_b5bc(
        p1: allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
        __p: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
        __args: u32,
        __args_4: usize,
        __args_5: ExternalPointerTag,
    ) {
        __construct_at_dd94(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>> {
    #[inline]
    pub unsafe fn construct_7393(
        p1: allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
        __p: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
        __args: u32,
        __args_4: usize,
        __args_5: TrustedPointerTag,
    ) {
        __construct_at_c111(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<SegmentsIterator_Segment_CompactionResult_Stream>> {
    #[inline]
    pub unsafe fn construct_Stream_8709(
        p1: allocator<SegmentsIterator_Segment_CompactionResult_Stream>,
        __p: *mut SegmentsIterator_Segment_CompactionResult_Stream,
        __args: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_4: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_5: CompactibleExternalEntityTable_d881_CompactionResult,
    ) {
        __construct_at_Stream_e292(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<SnapshotCreatorImpl_SerializableContext>> {
    #[inline]
    pub unsafe fn construct_38be(
        p1: allocator<SnapshotCreatorImpl_SerializableContext>,
        __p: *mut SnapshotCreatorImpl_SerializableContext,
        __args: *mut usize,
        __args_4: *mut SerializeEmbedderFieldsCallback,
    ) {
        __construct_at_3cfd(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<Sweeper_ConcurrentMajorSweeper>> {
    #[inline]
    pub unsafe fn construct_271d(
        p1: allocator<Sweeper_ConcurrentMajorSweeper>,
        __p: *mut Sweeper_ConcurrentMajorSweeper,
        __args: *mut Sweeper,
    ) {
        __construct_at_4975(__p, __args);
    }
}

impl allocator_traits<allocator<Sweeper_ConcurrentMinorSweeper>> {
    #[inline]
    pub unsafe fn construct_e6e9(
        p1: allocator<Sweeper_ConcurrentMinorSweeper>,
        __p: *mut Sweeper_ConcurrentMinorSweeper,
        __args: *mut Sweeper,
    ) {
        __construct_at_5681(__p, __args);
    }
}

impl allocator_traits<allocator_TaggedImpl_1_usize> {
    #[inline]
    pub unsafe fn construct_TaggedImpl_1_usize_0(p1: allocator_TaggedImpl_1_usize, __p: *mut TaggedImpl<1, usize>) {
        __construct_at_455f(__p);
    }
}

impl allocator_traits<allocator<Utf8ExternalStreamingStream_Chunk>> {
    #[inline]
    pub unsafe fn construct_Chunk_u8_ptr_ref_6c79(
        p1: allocator<Utf8ExternalStreamingStream_Chunk>,
        __p: *mut Utf8ExternalStreamingStream_Chunk,
        __args: *const u8,
        __args_4: usize,
        __args_5: *mut Utf8ExternalStreamingStream_StreamPosition,
    ) {
        __construct_at_Chunk_u8_ptr_ref_ff4e(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_Chunk_Chunk_0(
        p1: allocator<Utf8ExternalStreamingStream_Chunk>,
        __p: *mut Utf8ExternalStreamingStream_Chunk,
        __args: *mut Utf8ExternalStreamingStream_Chunk,
    ) {
        __construct_at_Chunk_Chunk_Chunk_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Chunk_0(
        p1: allocator<Utf8ExternalStreamingStream_Chunk>,
        __p: *mut Utf8ExternalStreamingStream_Chunk,
    ) {
        __destroy_at_Chunk(__p);
    }
}

impl allocator_traits<allocator<VirtualMemory>> {
    #[inline]
    pub unsafe fn construct_VirtualMemory_VirtualMemory_0(
        p1: allocator<VirtualMemory>,
        __p: *mut VirtualMemory,
        __args: *mut VirtualMemory,
    ) {
        __construct_at_VirtualMemory_ee11(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_VirtualMemory_0(p1: allocator<VirtualMemory>, __p: *mut VirtualMemory) {
        __destroy_at_VirtualMemory(__p);
    }
}

impl allocator_traits<allocator<WasmDispatchTableData>> {
    #[inline]
    pub unsafe fn construct_WasmDispatchTableData_0(
        p1: allocator<WasmDispatchTableData>,
        __p: *mut WasmDispatchTableData,
    ) {
        __construct_at_b295(__p);
    }

    #[inline]
    pub unsafe fn destroy_WasmDispatchTableData_0(
        p1: allocator<WasmDispatchTableData>,
        __p: *mut WasmDispatchTableData,
    ) {
        __destroy_at_WasmDispatchTableData(__p);
    }
}

impl allocator_traits<allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>> {
    #[inline]
    pub unsafe fn construct_MarkingItem_1444(
        p1: allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
        __p: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
        __args: *mut MutablePage,
        __args_4: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_5: *mut SlotSet,
        __args_6: *mut SlotSet,
    ) {
        __construct_at_MarkingItem_300b(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_MarkingItem_178d(
        p1: allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
        __p: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
        __args: *mut MutablePage,
        __args_4: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_5: *mut TypedSlotSet,
    ) {
        __construct_at_MarkingItem_cd6b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<BaselineCompilerTask>> {
    #[inline]
    pub unsafe fn construct_d085(
        p1: allocator<BaselineCompilerTask>,
        __p: *mut BaselineCompilerTask,
        __args: *mut Isolate,
        __args_4: *mut PersistentHandles,
        __args_5: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) {
        __construct_at_1fc2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<OsrHelper>> {
    #[inline]
    pub unsafe fn construct_OsrHelper_ed13(
        p1: allocator<OsrHelper>,
        __p: *mut OsrHelper,
        __args: *mut OptimizedCompilationInfo,
    ) {
        __construct_at_OsrHelper_a7c6(__p, __args);
    }
}

impl allocator_traits<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>> {
    #[inline]
    pub unsafe fn construct_LoopUsedNodes_LoopUsedNodes_0(
        p1: allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
        __p: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        __args: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) {
        __construct_at_LoopUsedNodes_c291(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_LoopUsedNodes_0(
        p1: allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
        __p: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) {
        __destroy_at_LoopUsedNodes(__p);
    }
}

impl allocator_traits<allocator<Recorder>> {
    #[inline]
    pub unsafe fn construct_Recorder_0(p1: allocator<Recorder>, __p: *mut Recorder) {
        __construct_at_Recorder_Recorder_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_Recorder_0(p1: allocator<Recorder>, __p: *mut Recorder) { __destroy_at_Recorder(__p); }
}

impl allocator_traits<allocator<CompilationUnitQueues_BigUnit>> {
    #[inline]
    pub unsafe fn construct_BigUnit_fcae(
        p1: allocator<CompilationUnitQueues_BigUnit>,
        __p: *mut CompilationUnitQueues_BigUnit,
        __args: usize,
        __args_4: WasmCompilationUnit,
    ) {
        __construct_at_BigUnit_597e(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<CompilationUnitQueues_NonblockingPriorityUnit>> {
    #[inline]
    pub unsafe fn construct_abb9(
        p1: allocator<CompilationUnitQueues_NonblockingPriorityUnit>,
        __p: *mut CompilationUnitQueues_NonblockingPriorityUnit,
        __args: usize,
        __args_4: WasmCompilationUnit,
    ) {
        __construct_at_ccf3(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<DebugSideTableBuilder_EntryBuilder>> {
    #[inline]
    pub unsafe fn construct_EntryBuilder_EntryBuilder_0(
        p1: allocator<DebugSideTableBuilder_EntryBuilder>,
        __p: *mut DebugSideTableBuilder_EntryBuilder,
        __args: *mut DebugSideTableBuilder_EntryBuilder,
    ) {
        __construct_at_EntryBuilder_8b6d(__p, __args);
    }
}

impl allocator_traits<allocator<NativeModuleWireBytesStorage>> {
    #[inline]
    pub unsafe fn construct_0023(
        p1: allocator<NativeModuleWireBytesStorage>,
        __p: *mut NativeModuleWireBytesStorage,
        __args: *mut shared_ptr_UniqueArray_const_u8,
    ) {
        __construct_at_f73d(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_NativeModuleWireBytesStorage_0(
        p1: allocator<NativeModuleWireBytesStorage>,
        __p: *mut NativeModuleWireBytesStorage,
    ) {
        __destroy_at_NativeModuleWireBytesStorage(__p);
    }
}

impl allocator_traits<allocator<WeakScriptHandle>> {
    #[inline]
    pub unsafe fn construct_WeakScriptHandle_1024(
        p1: allocator<WeakScriptHandle>,
        __p: *mut WeakScriptHandle,
        __args: DirectHandle<Script>,
        __args_4: *mut Isolate,
    ) {
        __construct_at_WeakScriptHandle_dcc6(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_WeakScriptHandle_69a7(
        p1: allocator<WeakScriptHandle>,
        __p: *mut WeakScriptHandle,
        __args: *mut WeakScriptHandle,
    ) {
        __construct_at_WeakScriptHandle_55e4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_WeakScriptHandle_0(p1: allocator<WeakScriptHandle>, __p: *mut WeakScriptHandle) {
        __destroy_at_WeakScriptHandle(__p);
    }
}

impl allocator_traits_allocator_NameMap {
    #[inline]
    pub unsafe fn construct_NameMap_0(p1: allocator<AdaptiveMap<WireBytesRef>>, __p: *mut AdaptiveMap<WireBytesRef>) {
        __construct_at_NameMap_NameMap_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_NameMap_NameMap_0(
        p1: allocator<AdaptiveMap<WireBytesRef>>,
        __p: *mut AdaptiveMap<WireBytesRef>,
        __args: *mut AdaptiveMap<WireBytesRef>,
    ) {
        __construct_at_NameMap_NameMap_NameMap_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_NameMap_0(p1: allocator<AdaptiveMap<WireBytesRef>>, __p: *mut AdaptiveMap<WireBytesRef>) {
        __destroy_at_NameMap(__p);
    }
}

impl allocator_traits<allocator<DebugInfoImpl_CachedDebuggingCode>> {
    #[inline]
    pub unsafe fn construct_3108(
        p1: allocator<DebugInfoImpl_CachedDebuggingCode>,
        __p: *mut DebugInfoImpl_CachedDebuggingCode,
        __args: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        __construct_at_e525(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CachedDebuggingCode_0(
        p1: allocator<DebugInfoImpl_CachedDebuggingCode>,
        __p: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        __destroy_at_CachedDebuggingCode(__p);
    }
}

impl allocator_traits<allocator<DebugSideTable_Entry_Value>> {
    #[inline]
    pub unsafe fn construct_Value_0(p1: allocator<DebugSideTable_Entry_Value>, __p: *mut DebugSideTable_Entry_Value) {
        __construct_at_Value_Value_ptr(__p);
    }
}

impl allocator_traits<allocator<DebugSideTable_Entry>> {
    #[inline]
    pub unsafe fn __Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_b3286(
        p1: allocator<DebugSideTable_Entry>,
        __p: *mut DebugSideTable_Entry,
        __args: *mut DebugSideTable_Entry,
    ) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_6dcad(
        p1: allocator<DebugSideTable_Entry>,
        __p: *mut DebugSideTable_Entry,
    ) {
        __destroy_at_Entry(__p);
    }
}

impl allocator_traits<allocator<DeserializationUnit>> {
    #[inline]
    pub unsafe fn construct_4ce1(
        p1: allocator<DeserializationUnit>,
        __p: *mut DeserializationUnit,
        __args: *mut DeserializationUnit,
    ) {
        __construct_at_5727(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DeserializationUnit_0(p1: allocator<DeserializationUnit>, __p: *mut DeserializationUnit) {
        __destroy_at_DeserializationUnit(__p);
    }
}

impl allocator_traits<allocator<MultiLineStringBuilder_Line>> {
    #[inline]
    pub unsafe fn construct_Line_f53a(
        p1: allocator<MultiLineStringBuilder_Line>,
        __p: *mut MultiLineStringBuilder_Line,
        __args: *const i8,
        __args_4: usize,
        __args_5: u32,
    ) {
        __construct_at_Line_b3cc(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<StreamingDecoder_SectionBuffer>> {
    #[inline]
    pub unsafe fn construct_SectionBuffer_f33a(
        p1: allocator<StreamingDecoder_SectionBuffer>,
        __p: *mut StreamingDecoder_SectionBuffer,
        __args: u32,
        __args_4: u8,
        __args_5: usize,
        __args_6: base_Vector_d161b<u8>,
    ) {
        __construct_at_SectionBuffer_786e(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_SectionBuffer_0(
        p1: allocator<StreamingDecoder_SectionBuffer>,
        __p: *mut StreamingDecoder_SectionBuffer,
    ) {
        __destroy_at_SectionBuffer(__p);
    }
}

impl allocator_traits<allocator<TypeDefinition>> {
    #[inline]
    pub unsafe fn construct_TypeDefinition_0(p1: allocator<TypeDefinition>, __p: *mut TypeDefinition) {
        __construct_at_TypeDefinition_a0b3(__p);
    }
}

impl allocator_traits<allocator<UnpublishedWasmCode>> {
    #[inline]
    pub unsafe fn construct_6a64(
        p1: allocator<UnpublishedWasmCode>,
        __p: *mut UnpublishedWasmCode,
        __args: *mut unique_ptr_WasmCode,
        __args_4: *mut unique_ptr_AssumptionsJournal,
    ) {
        __construct_at_9127(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_a0cd(
        p1: allocator<UnpublishedWasmCode>,
        __p: *mut UnpublishedWasmCode,
        __args: *mut UnpublishedWasmCode,
    ) {
        __construct_at_6881(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_UnpublishedWasmCode_0(p1: allocator<UnpublishedWasmCode>, __p: *mut UnpublishedWasmCode) {
        __destroy_at_UnpublishedWasmCode(__p);
    }
}

impl allocator_traits<allocator<ValueType>> {
    #[inline]
    pub unsafe fn construct_ValueType_0(p1: allocator<ValueType>, __p: *mut ValueType) {
        __construct_at_ValueType_ValueType_ptr(__p);
    }
}

impl allocator_traits<allocator<WasmCompilationResult>> {
    #[inline]
    pub unsafe fn construct_1e72(
        p1: allocator<WasmCompilationResult>,
        __p: *mut WasmCompilationResult,
        __args: *mut WasmCompilationResult,
    ) {
        __construct_at_b4c9(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_WasmCompilationResult_0(
        p1: allocator<WasmCompilationResult>,
        __p: *mut WasmCompilationResult,
    ) {
        __destroy_at_WasmCompilationResult(__p);
    }
}

impl allocator_traits<allocator<WasmCompilationUnit>> {
    #[inline]
    pub unsafe fn construct_d195(
        p1: allocator<WasmCompilationUnit>,
        __p: *mut WasmCompilationUnit,
        __args: i32,
        __args_4: ExecutionTier,
        __args_5: ForDebugging,
        __args_6: StrongAlias<ValidationFlagTag, bool>,
    ) {
        __construct_at_d785(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits<allocator<WasmDataSegment>> {
    #[inline]
    pub unsafe fn construct_WasmDataSegment_54bf(
        p1: allocator<WasmDataSegment>,
        __p: *mut WasmDataSegment,
        __args: bool,
        __args_4: StrongAlias<SharedFlagTag, bool>,
        __args_5: u32,
        __args_6: ConstantExpression,
        __args_7: WireBytesRef,
    ) {
        __construct_at_WasmDataSegment_3ed9(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }
}

impl allocator_traits<allocator<WasmFunction>> {
    #[inline]
    pub unsafe fn construct_WasmFunction_0(p1: allocator<WasmFunction>, __p: *mut WasmFunction) {
        __construct_at_WasmFunction_WasmFunction_ptr(__p);
    }
}

impl allocator_traits<allocator<WasmMemory>> {
    #[inline]
    pub unsafe fn construct_WasmMemory_0(p1: allocator<WasmMemory>, __p: *mut WasmMemory) {
        __construct_at_WasmMemory_WasmMemory_ptr(__p);
    }
}

impl allocator_traits<allocator<WasmModule>> {
    #[inline]
    pub unsafe fn construct_WasmModule_0(p1: allocator<WasmModule>, __p: *mut WasmModule) {
        __construct_at_WasmModule_WasmModule_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_WasmModule_0(p1: allocator<WasmModule>, __p: *mut WasmModule) {
        __destroy_at_WasmModule(__p);
    }
}

impl allocator_traits<allocator<WasmModuleCoverageData>> {
    #[inline]
    pub unsafe fn construct_WasmModuleCoverageData_u32_ref_0(
        p1: allocator<WasmModuleCoverageData>,
        __p: *mut WasmModuleCoverageData,
        __args: u32,
    ) {
        __construct_at_7270(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_WasmModuleCoverageData_0(
        p1: allocator<WasmModuleCoverageData>,
        __p: *mut WasmModuleCoverageData,
    ) {
        __destroy_at_WasmModuleCoverageData(__p);
    }
}

impl allocator_traits<allocator<WasmStringRefLiteral>> {
    #[inline]
    pub unsafe fn construct_8220(
        p1: allocator<WasmStringRefLiteral>,
        __p: *mut WasmStringRefLiteral,
        __args: WireBytesRef,
    ) {
        __construct_at_c511(__p, __args);
    }
}

impl allocator_traits<allocator<WasmTable>> {
    #[inline]
    pub unsafe fn construct_WasmTable_0(p1: allocator<WasmTable>, __p: *mut WasmTable) {
        __construct_at_WasmTable_WasmTable_ptr(__p);
    }
}

impl allocator_traits<allocator<WireBytesRef>> {
    #[inline]
    pub unsafe fn construct_WireBytesRef_0(p1: allocator<WireBytesRef>, __p: *mut WireBytesRef) {
        __construct_at_WireBytesRef_WireBytesRef_ptr(__p);
    }
}

impl allocator_traits<allocator<ExportData>> {
    #[inline]
    pub unsafe fn construct_ExportData_ExportData_0(
        p1: allocator<ExportData>,
        __p: *mut ExportData,
        __args: *mut ExportData,
    ) {
        __construct_at_ExportData_8aea(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ExportData_0(p1: allocator<ExportData>, __p: *mut ExportData) {
        __destroy_at_ExportData(__p);
    }
}

impl allocator_traits<allocator<GarbageCollectionFullMainThreadIncrementalMark>> {
    #[inline]
    pub unsafe fn construct_eb90(
        p1: allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        __p: *mut GarbageCollectionFullMainThreadIncrementalMark,
    ) {
        __construct_at_2fd9(__p);
    }
}

impl allocator_traits<allocator<GarbageCollectionFullMainThreadIncrementalSweep>> {
    #[inline]
    pub unsafe fn construct_01fb(
        p1: allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        __p: *mut GarbageCollectionFullMainThreadIncrementalSweep,
    ) {
        __construct_at_9aff(__p);
    }
}

impl allocator_traits<allocator<DefaultForegroundTaskRunner_DelayedEntry>> {
    #[inline]
    pub unsafe fn construct_DelayedEntry_DelayedEntry_0(
        p1: allocator<DefaultForegroundTaskRunner_DelayedEntry>,
        __p: *mut DefaultForegroundTaskRunner_DelayedEntry,
        __args: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) {
        __construct_at_DelayedEntry_d2d4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DelayedEntry_0(
        p1: allocator<DefaultForegroundTaskRunner_DelayedEntry>,
        __p: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) {
        __destroy_at_DelayedEntry(__p);
    }
}

impl allocator_traits<allocator<DefaultForegroundTaskRunner>> {
    #[inline]
    pub unsafe fn construct_881a(
        p1: allocator<DefaultForegroundTaskRunner>,
        __p: *mut DefaultForegroundTaskRunner,
        __args: IdleTaskSupport,
        __args_4: Option<unsafe fn() -> f64>,
    ) {
        __construct_at_7843(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_DefaultForegroundTaskRunner_0(
        p1: allocator<DefaultForegroundTaskRunner>,
        __p: *mut DefaultForegroundTaskRunner,
    ) {
        __destroy_at_DefaultForegroundTaskRunner(__p);
    }
}

impl allocator_traits<allocator<DefaultJobState>> {
    #[inline]
    pub unsafe fn construct_DefaultJobState_96f3(
        p1: allocator<DefaultJobState>,
        __p: *mut DefaultJobState,
        __args: *mut Platform,
        __args_4: *mut __Cr_unique_ptr_JobTask_1a2db,
        __args_5: *mut TaskPriority,
        __args_6: *mut usize,
    ) {
        __construct_at_DefaultJobState_efac(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_DefaultJobState_0(p1: allocator<DefaultJobState>, __p: *mut DefaultJobState) {
        __destroy_at_DefaultJobState(__p);
    }
}

impl allocator_traits<allocator<DefaultWorkerThreadsTaskRunner>> {
    #[inline]
    pub unsafe fn construct_223a(
        p1: allocator<DefaultWorkerThreadsTaskRunner>,
        __p: *mut DefaultWorkerThreadsTaskRunner,
        __args: i32,
        __args_4: Option<unsafe fn() -> f64>,
        __args_5: Thread_Priority,
    ) {
        __construct_at_673d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_DefaultWorkerThreadsTaskRunner_0(
        p1: allocator<DefaultWorkerThreadsTaskRunner>,
        __p: *mut DefaultWorkerThreadsTaskRunner,
    ) {
        __destroy_at_DefaultWorkerThreadsTaskRunner(__p);
    }
}

impl allocator_traits<allocator<ErrorSupport_Segment>> {
    #[inline]
    pub unsafe fn construct_Segment_0(p1: allocator<ErrorSupport_Segment>, __p: *mut ErrorSupport_Segment) {
        __construct_at_Segment_Segment_ptr(__p);
    }
}

impl allocator_traits<allocator<EnvelopeEncoder>> {
    #[inline]
    pub unsafe fn construct_EnvelopeEncoder_0(p1: allocator<EnvelopeEncoder>, __p: *mut EnvelopeEncoder) {
        __construct_at_EnvelopeEncoder_1f63(__p);
    }
}

impl allocator_traits<allocator<State>> {
    #[inline]
    pub unsafe fn construct_State_Container_0(p1: allocator<State>, __p: *mut State, __args: Container) {
        __construct_at_State_Container_State_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<EntryMirror>> {
    #[inline]
    pub unsafe fn construct_EntryMirror_EntryMirror_0(
        p1: allocator<EntryMirror>,
        __p: *mut EntryMirror,
        __args: *mut EntryMirror,
    ) {
        __construct_at_EntryMirror_87a2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_EntryMirror_0(p1: allocator<EntryMirror>, __p: *mut EntryMirror) {
        __destroy_at_EntryMirror(__p);
    }
}

impl allocator_traits<allocator<DisassemblyChunk>> {
    #[inline]
    pub unsafe fn construct_DisassemblyChunk_0(p1: allocator<DisassemblyChunk>, __p: *mut DisassemblyChunk) {
        __construct_at_DisassemblyChunk_d370(__p);
    }

    #[inline]
    pub unsafe fn construct_DisassemblyChunk_0002(
        p1: allocator<DisassemblyChunk>,
        __p: *mut DisassemblyChunk,
        __args: *mut DisassemblyChunk,
    ) {
        __construct_at_DisassemblyChunk_fc5f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DisassemblyChunk_0(p1: allocator<DisassemblyChunk>, __p: *mut DisassemblyChunk) {
        __destroy_at_DisassemblyChunk(__p);
    }
}

impl allocator_traits<allocator<InjectedScript>> {
    #[inline]
    pub unsafe fn construct_InjectedScript_2f0a(
        p1: allocator<InjectedScript>,
        __p: *mut InjectedScript,
        __args: *mut InspectedContext,
        __args_4: i32,
    ) {
        __construct_at_InjectedScript_ad64(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_InjectedScript_0(p1: allocator<InjectedScript>, __p: *mut InjectedScript) {
        __destroy_at_InjectedScript(__p);
    }
}

impl allocator_traits<allocator<InternalPropertyMirror>> {
    #[inline]
    pub unsafe fn construct_1220(
        p1: allocator<InternalPropertyMirror>,
        __p: *mut InternalPropertyMirror,
        __args: *mut InternalPropertyMirror,
    ) {
        __construct_at_c8d7(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_InternalPropertyMirror_0(
        p1: allocator<InternalPropertyMirror>,
        __p: *mut InternalPropertyMirror,
    ) {
        __destroy_at_InternalPropertyMirror(__p);
    }
}

impl allocator_traits<allocator<PrivatePropertyMirror>> {
    #[inline]
    pub unsafe fn construct_41d2(
        p1: allocator<PrivatePropertyMirror>,
        __p: *mut PrivatePropertyMirror,
        __args: *mut PrivatePropertyMirror,
    ) {
        __construct_at_49ef(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PrivatePropertyMirror_0(
        p1: allocator<PrivatePropertyMirror>,
        __p: *mut PrivatePropertyMirror,
    ) {
        __destroy_at_PrivatePropertyMirror(__p);
    }
}

impl allocator_traits<allocator<PropertyMirror>> {
    #[inline]
    pub unsafe fn construct_PropertyMirror_PropertyMirror_0(
        p1: allocator<PropertyMirror>,
        __p: *mut PropertyMirror,
        __args: *mut PropertyMirror,
    ) {
        __construct_at_PropertyMirror_e04c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PropertyMirror_0(p1: allocator<PropertyMirror>, __p: *mut PropertyMirror) {
        __destroy_at_PropertyMirror(__p);
    }
}

impl allocator_traits<allocator<StackFrame>> {
    #[inline]
    pub unsafe fn construct_StackFrame_77d0(
        p1: allocator<StackFrame>,
        __p: *mut StackFrame,
        __args: *mut String16,
        __args_4: i32,
        __args_5: *mut String16,
        __args_6: i32,
        __args_7: i32,
        __args_8: bool,
        __args_9: bool,
    ) {
        __construct_at_StackFrame_f1d2(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9);
    }

    #[inline]
    pub unsafe fn destroy_StackFrame_0(p1: allocator<StackFrame>, __p: *mut StackFrame) {
        __destroy_at_StackFrame(__p);
    }
}

impl allocator_traits<allocator<String16>> {
    #[inline]
    pub unsafe fn construct_String16_0(p1: allocator<String16>, __p: *mut String16) {
        __construct_at_String16_String16_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_String16_i8_ptr_ref_usize_ref_0(
        p1: allocator<String16>,
        __p: *mut String16,
        __args: *const i8,
        __args_4: usize,
    ) {
        __construct_at_String16_d9ed(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_String16_String16_0(p1: allocator<String16>, __p: *mut String16, __args: *mut String16) {
        __construct_at_String16_String16_String16_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<V8DebuggerAgentImpl_CachedScript>> {
    #[inline]
    pub unsafe fn construct_CachedScript_CachedScript_0(
        p1: allocator<V8DebuggerAgentImpl_CachedScript>,
        __p: *mut V8DebuggerAgentImpl_CachedScript,
        __args: *mut V8DebuggerAgentImpl_CachedScript,
    ) {
        __construct_at_CachedScript_5508(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CachedScript_0(
        p1: allocator<V8DebuggerAgentImpl_CachedScript>,
        __p: *mut V8DebuggerAgentImpl_CachedScript,
    ) {
        __destroy_at_CachedScript(__p);
    }
}

impl allocator_traits<allocator<V8DebuggerBarrier>> {
    #[inline]
    pub unsafe fn construct_8bcd(
        p1: allocator<V8DebuggerBarrier>,
        __p: *mut V8DebuggerBarrier,
        __args: *mut V8InspectorClient,
        __args_4: i32,
    ) {
        __construct_at_10a4(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_V8DebuggerBarrier_0(p1: allocator<V8DebuggerBarrier>, __p: *mut V8DebuggerBarrier) {
        __destroy_at_V8DebuggerBarrier(__p);
    }
}

impl allocator_traits<allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>> {
    #[inline]
    pub unsafe fn construct_AsyncCallbacks_0(
        p1: allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>,
        __p: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
    ) {
        __construct_at_AsyncCallbacks_19cd(__p);
    }

    #[inline]
    pub unsafe fn destroy_AsyncCallbacks_0(
        p1: allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>,
        __p: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
    ) {
        __destroy_at_AsyncCallbacks(__p);
    }
}

impl allocator_traits<allocator<V8ProfilerAgentImpl_ProfileDescriptor>> {
    #[inline]
    pub unsafe fn construct_071e(
        p1: allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
        __p: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __args: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) {
        __construct_at_775c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ProfileDescriptor_0(
        p1: allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
        __p: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) {
        __destroy_at_ProfileDescriptor(__p);
    }
}

impl allocator_traits<allocator<V8StackTraceId>> {
    #[inline]
    pub unsafe fn construct_V8StackTraceId_0(p1: allocator<V8StackTraceId>, __p: *mut V8StackTraceId) {
        __construct_at_V8StackTraceId_26bb(__p);
    }
}

impl allocator_traits<allocator<ValueParserHandler_ContainerState>> {
    #[inline]
    pub unsafe fn construct_ContainerState_604d(
        p1: allocator<ValueParserHandler_ContainerState>,
        __p: *mut ValueParserHandler_ContainerState,
        __args: *mut DictionaryValue,
    ) {
        __construct_at_ContainerState_e429(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ContainerState_8529(
        p1: allocator<ValueParserHandler_ContainerState>,
        __p: *mut ValueParserHandler_ContainerState,
        __args: *mut ListValue,
    ) {
        __construct_at_ContainerState_6179(__p, __args);
    }
}

impl allocator_traits<RecyclingZoneAllocator<SafepointTableBuilder_CompressedEntry>> {
    #[inline]
    pub unsafe fn construct_CompressedEntry_d44e(
        p1: *mut RecyclingZoneAllocator<SafepointTableBuilder_CompressedEntry>,
        __p: *mut SafepointTableBuilder_CompressedEntry,
        __args: i32,
        __args_4: u32,
        __args_5: u32,
        __args_6: *mut BitVector,
    ) {
        __construct_at_CompressedEntry_317f(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits<ZoneAllocator<__hash_node_b561>> {
    #[inline]
    pub unsafe fn construct_9ca1(
        p1: *mut ZoneAllocator<__hash_node_b561>,
        __p: *mut pair<*const NodeBase, OpIndex>,
        __args: *const NodeBase,
        __args_4: V<Any>,
    ) {
        __construct_at_0d78(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocator_f9a1> {
    #[inline]
    pub unsafe fn construct_29ac(
        p1: *mut ZoneAllocator_f9a1,
        __p: *mut pair_const_i32_71f1,
        __args: *mut pair_const_i32_71f1,
    ) {
        __construct_at_96ca(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator_19d4> {
    #[inline]
    pub unsafe fn construct_e257(
        p1: *mut ZoneAllocator_19d4,
        __p: *mut pair_1640,
        __args: pair_Handle_String__Handle_Cell,
    ) {
        __construct_at_fb90(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<__hash_node_f869>> {
    #[inline]
    pub unsafe fn construct_ec0f(
        p1: *mut ZoneAllocator<__hash_node_f869>,
        __p: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
        __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) {
        __construct_at_ee67(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<__hash_node_63f1>> {
    #[inline]
    pub unsafe fn construct_07e0(
        p1: *mut ZoneAllocator<__hash_node_63f1>,
        __p: *mut pair<OpIndex, BaseData>,
        __args: *mut pair<OpIndex, BaseData>,
    ) {
        __construct_at_76fb(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<__hash_node_4776>> {
    #[inline]
    pub unsafe fn construct_98a7(
        p1: *mut ZoneAllocator<__hash_node_4776>,
        __p: *mut pair<OpIndex, ValueType>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut OpIndex>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_e9cb(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_53ab>> {
    #[inline]
    pub unsafe fn construct_6277(
        p1: *mut ZoneAllocator<__tree_node_53ab>,
        __p: *mut pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>,
        __args: i32,
        __args_4: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) {
        __construct_at_740d(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>> {
    #[inline]
    pub unsafe fn construct_pair_const_i32_i32_u32_ref_i32_0(
        p1: *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
        __p: *mut pair<i32, i32>,
        __args: u32,
        __args_4: i32,
    ) {
        __construct_at_3172(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_73e4>> {
    #[inline]
    pub unsafe fn construct_332e(
        p1: *mut ZoneAllocator<__tree_node_73e4>,
        __p: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
        __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) {
        __construct_at_0a67(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator_7cd5> {
    #[inline]
    pub unsafe fn construct_a0f8(
        p1: *mut ZoneAllocator_7cd5,
        __p: *mut pair_const_u32_e47d,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_7aab(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_97ae>> {
    #[inline]
    pub unsafe fn construct_344e(
        p1: *mut ZoneAllocator<__tree_node_97ae>,
        __p: *mut pair<u32, MovableLabel>,
        __args: u32,
        __args_4: *mut Zone,
    ) {
        __construct_at_c2c0(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_3bdf>> {
    #[inline]
    pub unsafe fn construct_7a83(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut Block,
        __args_4: *mut BlockSourceRanges,
    ) {
        __construct_at_6506(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_8dbd(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut JumpStatement,
        __args_4: *mut JumpStatementSourceRanges,
    ) {
        __construct_at_0251(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_6376(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut Suspend,
        __args_4: *mut SuspendSourceRanges,
    ) {
        __construct_at_2027(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_ca6a(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut SwitchStatement,
        __args_4: *mut SwitchStatementSourceRanges,
    ) {
        __construct_at_5378(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_a23e(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut Throw,
        __args_4: *mut ThrowSourceRanges,
    ) {
        __construct_at_0808(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocator_92ec> {
    #[inline]
    pub unsafe fn construct_6cb4(
        p1: *mut ZoneAllocator_92ec,
        __p: *mut pair_Node_ptr_ZoneCompactSet_MapRef,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut Node>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_8c0d(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_f711>> {
    #[inline]
    pub unsafe fn construct_f06c(
        p1: *mut ZoneAllocator<__tree_node_f711>,
        __p: *mut pair<*mut Node, LoadElimination_FieldInfo>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut Node>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_63c5(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<ZoneAllocator<__tree_node_b09d>> {
    #[inline]
    pub unsafe fn construct_8379(
        p1: *mut ZoneAllocator<__tree_node_b09d>,
        __p: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __args_5: __Cr_tuple_39ed7<*mut i32>,
    ) {
        __construct_at_4937(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<ZoneAllocator_0b7b> {
    #[inline]
    pub unsafe fn construct_f0bb(
        p1: *mut ZoneAllocator_0b7b,
        __p: *mut pair_71cf,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __args_5: __Cr_tuple_39ed7<*mut *mut Zone>,
    ) {
        __construct_at_56f0(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_ab7d(
        p1: *mut ZoneAllocator_0b7b,
        __p: *mut pair_71cf,
        __args: *mut InlinedAllocation,
        __args_4: *mut Zone,
    ) {
        __construct_at_91e0(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__hash_node_df8d>> {
    #[inline]
    pub unsafe fn destroy_abc9(
        p1: allocator<__hash_node_df8d>,
        __p: *mut pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>,
    ) {
        __destroy_at_82cd(__p);
    }
}

impl allocator_traits<allocator<__hash_node_6f99>> {
    #[inline]
    pub unsafe fn destroy_e7dc(p1: allocator<__hash_node_6f99>, __p: *mut pair<i32, unique_ptr_b4f2>) {
        __destroy_at_7d96(__p);
    }
}

impl allocator_traits<allocator<__hash_node_2ed0>> {
    #[inline]
    pub unsafe fn destroy_aaad(
        p1: allocator<__hash_node_2ed0>,
        __p: *mut pair<i32, unique_ptr_V8ConsoleMessageStorage>,
    ) {
        __destroy_at_a801(__p);
    }
}

impl allocator_traits<allocator<__hash_node_7c4a>> {
    #[inline]
    pub unsafe fn destroy_4948(p1: allocator<__hash_node_7c4a>, __p: *mut pair<*mut BasePage, unique_ptr_4834>) {
        __destroy_at_c49e(__p);
    }
}

impl allocator_traits<allocator<__hash_node_c54d>> {
    #[inline]
    pub unsafe fn destroy_7092(
        p1: allocator<__hash_node_c54d>,
        __p: *mut pair<Builtin, unordered_map_i32_set_Builtin>,
    ) {
        __destroy_at_f45b(__p);
    }
}

impl allocator_traits<allocator<__hash_node_eaaf>> {
    #[inline]
    pub unsafe fn destroy_4690(p1: allocator<__hash_node_eaaf>, __p: *mut pair<Builtin, CallProbabilities>) {
        __destroy_at_47d7(__p);
    }
}

impl allocator_traits<allocator<__hash_node_d457>> {
    #[inline]
    pub unsafe fn destroy_be6e(p1: allocator<__hash_node_d457>, __p: *mut pair<*mut Isolate, unique_ptr_IsolateInfo>) {
        __destroy_at_38de(__p);
    }
}

impl allocator_traits<allocator<__hash_node_0605>> {
    #[inline]
    pub unsafe fn destroy_c1cf(
        p1: allocator<__hash_node_0605>,
        __p: *mut pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>,
    ) {
        __destroy_at_1dc4(__p);
    }
}

impl allocator_traits<allocator<__hash_node_057e>> {
    #[inline]
    pub unsafe fn destroy_4dd1(
        p1: allocator<__hash_node_057e>,
        __p: *mut pair<Bytecode, unique_ptr_BytecodeSequenceNode>,
    ) {
        __destroy_at_bdc1(__p);
    }
}

impl allocator_traits<allocator<__hash_node_5af7>> {
    #[inline]
    pub unsafe fn destroy_ce2d(
        p1: allocator<__hash_node_5af7>,
        __p: *mut pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>,
    ) {
        __destroy_at_d5e1(__p);
    }
}

impl allocator_traits<allocator<__hash_node_c5af>> {
    #[inline]
    pub unsafe fn destroy_0ca7(
        p1: allocator<__hash_node_c5af>,
        __p: *mut pair<*mut NativeModule, unique_ptr_NativeModuleInfo>,
    ) {
        __destroy_at_afa1(__p);
    }
}

impl allocator_traits<allocator<__hash_node_9a30>> {
    #[inline]
    pub unsafe fn destroy_88c3(
        p1: allocator<__hash_node_9a30>,
        __p: *mut pair<*mut NativeModule, vector_WeakScriptHandle>,
    ) {
        __destroy_at_d159(__p);
    }
}

impl allocator_traits<allocator<__hash_node_1443>> {
    #[inline]
    pub unsafe fn destroy_267a(p1: allocator<__hash_node_1443>, __p: *mut pair<String16, unique_ptr_Global_Script>) {
        __destroy_at_4f46(__p);
    }
}

impl allocator_traits<allocator<__hash_node_f2e5>> {
    #[inline]
    pub unsafe fn destroy_e11b(p1: allocator<__hash_node_f2e5>, __p: *mut pair<String16, unique_ptr_Value>) {
        __destroy_at_6d2f(__p);
    }
}

impl allocator_traits<allocator_ecf5> {
    #[inline]
    pub unsafe fn destroy_34ad(p1: allocator_ecf5, __p: *mut pair_const_string_unique_ptr_Calendar) {
        __destroy_at_c377(__p);
    }
}

impl allocator_traits<allocator_54da> {
    #[inline]
    pub unsafe fn destroy_5b5d(p1: allocator_54da, __p: *mut pair_const_string_d470) { __destroy_at_79bb(__p); }
}

impl allocator_traits<allocator_beea> {
    #[inline]
    pub unsafe fn destroy_349a(p1: allocator_beea, __p: *mut pair_const_string_efc8) { __destroy_at_050b(__p); }
}

impl allocator_traits<allocator<__tree_node_9f1a>> {
    #[inline]
    pub unsafe fn destroy_e7fb(p1: allocator<__tree_node_9f1a>, __p: *mut pair<u32, vector_pair_u32_CallTargetVector>) {
        __destroy_at_f297(__p);
    }
}

impl allocator_traits<allocator<__tree_node_43a7>> {
    #[inline]
    pub unsafe fn destroy_397e(p1: allocator<__tree_node_43a7>, __p: *mut pair<usize, unique_ptr_AllocationNode>) {
        __destroy_at_5a33(__p);
    }
}

impl allocator_traits<allocator<__tree_node_f73a>> {
    #[inline]
    pub unsafe fn destroy_5178(p1: allocator<__tree_node_f73a>, __p: *mut pair<usize, unique_ptr_WasmCode>) {
        __destroy_at_43cf(__p);
    }
}

impl allocator_traits<allocator<__tree_node_b6a4>> {
    #[inline]
    pub unsafe fn destroy_bacb(
        p1: allocator<__tree_node_b6a4>,
        __p: *mut pair<String16, unique_ptr_DisassemblyCollectorImpl>,
    ) {
        __destroy_at_d669(__p);
    }
}

impl allocator_traits<allocator<pair_span_const_u8_f2cd>> {
    #[inline]
    pub unsafe fn destroy_1010(p1: allocator<pair_span_const_u8_f2cd>, __p: *mut pair_span_const_u8_f2cd) {
        __destroy_at_871a(__p);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn destroy_thread_0(p1: allocator<thread>, __p: *mut thread) { __destroy_at_thread(__p); }
}

impl allocator_traits<allocator<unique_ptr_CustomSpaceBase>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CustomSpaceBase_0(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
    ) {
        __destroy_at_unique_ptr_CustomSpaceBase(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_BaseSpace>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_BaseSpace_0(p1: allocator<unique_ptr_BaseSpace>, __p: *mut unique_ptr_BaseSpace) {
        __destroy_at_unique_ptr_BaseSpace(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Node>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Node_0(p1: allocator<unique_ptr_Node>, __p: *mut unique_ptr_Node) {
        __destroy_at_unique_ptr_Node(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_IdleTask>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_IdleTask_0(p1: allocator<unique_ptr_IdleTask>, __p: *mut unique_ptr_IdleTask) {
        __destroy_at_unique_ptr_IdleTask(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_Task_abff1>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Task_0(
        p1: allocator<__Cr_unique_ptr_Task_abff1>,
        __p: *mut __Cr_unique_ptr_Task_abff1,
    ) {
        __destroy_at_unique_ptr_Task(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ParallelItem>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ParallelItem_0(
        p1: allocator<unique_ptr_ParallelItem>,
        __p: *mut unique_ptr_ParallelItem,
    ) {
        __destroy_at_unique_ptr_ParallelItem(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_TaskState>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_TaskState_0(p1: allocator<unique_ptr_TaskState>, __p: *mut unique_ptr_TaskState) {
        __destroy_at_unique_ptr_TaskState(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CpuProfile>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CpuProfile_0(
        p1: allocator<unique_ptr_CpuProfile>,
        __p: *mut unique_ptr_CpuProfile,
    ) {
        __destroy_at_unique_ptr_CpuProfile(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Evacuator>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Evacuator_0(p1: allocator<unique_ptr_Evacuator>, __p: *mut unique_ptr_Evacuator) {
        __destroy_at_unique_ptr_Evacuator(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_HeapSnapshot>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_HeapSnapshot_0(
        p1: allocator<unique_ptr_HeapSnapshot>,
        __p: *mut unique_ptr_HeapSnapshot,
    ) {
        __destroy_at_unique_ptr_HeapSnapshot(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Scavenger>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Scavenger_0(p1: allocator<unique_ptr_Scavenger>, __p: *mut unique_ptr_Scavenger) {
        __destroy_at_unique_ptr_Scavenger(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_BlockVector>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_BlockVector_0(
        p1: allocator<unique_ptr_BlockVector>,
        __p: *mut unique_ptr_BlockVector,
    ) {
        __destroy_at_unique_ptr_BlockVector(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_TurbofanCompilationJob>> {
    #[inline]
    pub unsafe fn destroy_366a(
        p1: allocator<unique_ptr_TurbofanCompilationJob>,
        __p: *mut unique_ptr_TurbofanCompilationJob,
    ) {
        __destroy_at_76c1(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_DelayedEventBase>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_DelayedEventBase_0(
        p1: allocator<unique_ptr_DelayedEventBase>,
        __p: *mut unique_ptr_DelayedEventBase,
    ) {
        __destroy_at_unique_ptr_DelayedEventBase(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_QueueImpl>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_QueueImpl_0(p1: allocator<unique_ptr_QueueImpl>, __p: *mut unique_ptr_QueueImpl) {
        __destroy_at_unique_ptr_QueueImpl(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_AsyncCompileJob>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_AsyncCompileJob_0(
        p1: allocator<unique_ptr_AsyncCompileJob>,
        __p: *mut unique_ptr_AsyncCompileJob,
    ) {
        __destroy_at_unique_ptr_AsyncCompileJob(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CompilationEventCallback>> {
    #[inline]
    pub unsafe fn destroy_b1dc(
        p1: allocator<unique_ptr_CompilationEventCallback>,
        __p: *mut unique_ptr_CompilationEventCallback,
    ) {
        __destroy_at_c9fe(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_StackMemory>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_StackMemory_0(
        p1: allocator<unique_ptr_StackMemory>,
        __p: *mut unique_ptr_StackMemory,
    ) {
        __destroy_at_unique_ptr_StackMemory(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_WasmCode>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_WasmCode_0(p1: allocator<unique_ptr_WasmCode>, __p: *mut unique_ptr_WasmCode) {
        __destroy_at_unique_ptr_WasmCode(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_WorkerThread>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_WorkerThread_0(
        p1: allocator<unique_ptr_WorkerThread>,
        __p: *mut unique_ptr_WorkerThread,
    ) {
        __destroy_at_unique_ptr_WorkerThread(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_TraceBufferChunk>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_TraceBufferChunk_0(
        p1: allocator<unique_ptr_TraceBufferChunk>,
        __p: *mut unique_ptr_TraceBufferChunk,
    ) {
        __destroy_at_unique_ptr_TraceBufferChunk(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_V8ConsoleMessage>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_V8ConsoleMessage_0(
        p1: allocator<unique_ptr_V8ConsoleMessage>,
        __p: *mut unique_ptr_V8ConsoleMessage,
    ) {
        __destroy_at_unique_ptr_V8ConsoleMessage(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_V8DebuggerScript>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_V8DebuggerScript_0(
        p1: allocator<unique_ptr_V8DebuggerScript>,
        __p: *mut unique_ptr_V8DebuggerScript,
    ) {
        __destroy_at_unique_ptr_V8DebuggerScript(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_Inspectable_231ba>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Inspectable_0(
        p1: allocator<__Cr_unique_ptr_Inspectable_231ba>,
        __p: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        __destroy_at_unique_ptr_Inspectable(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_SearchMatch_25ae3>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_b4d62(
        p1: allocator<__Cr_unique_ptr_SearchMatch_25ae3>,
        __p: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    ) {
        __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_d86dd(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_BreakLocation>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_BreakLocation_0(
        p1: allocator<unique_ptr_BreakLocation>,
        __p: *mut unique_ptr_BreakLocation,
    ) {
        __destroy_at_unique_ptr_BreakLocation(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_CallFrame_bd9ae>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_d7c68(
        p1: allocator<__Cr_unique_ptr_CallFrame_bd9ae>,
        __p: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    ) {
        __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_0b86a(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_DebugSymbols>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_DebugSymbols_0(
        p1: allocator<unique_ptr_DebugSymbols>,
        __p: *mut unique_ptr_DebugSymbols,
    ) {
        __destroy_at_unique_ptr_DebugSymbols(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Location>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Location_0(p1: allocator<unique_ptr_Location>, __p: *mut unique_ptr_Location) {
        __destroy_at_unique_ptr_Location(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_LocationRange>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_LocationRange_0(
        p1: allocator<unique_ptr_LocationRange>,
        __p: *mut unique_ptr_LocationRange,
    ) {
        __destroy_at_unique_ptr_LocationRange(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ResolvedBreakpoint>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ResolvedBreakpoint_0(
        p1: allocator<unique_ptr_ResolvedBreakpoint>,
        __p: *mut unique_ptr_ResolvedBreakpoint,
    ) {
        __destroy_at_unique_ptr_ResolvedBreakpoint(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Scope>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Scope_0(p1: allocator<unique_ptr_Scope>, __p: *mut unique_ptr_Scope) {
        __destroy_at_unique_ptr_Scope(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ScriptPosition>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ScriptPosition_0(
        p1: allocator<unique_ptr_ScriptPosition>,
        __p: *mut unique_ptr_ScriptPosition,
    ) {
        __destroy_at_unique_ptr_ScriptPosition(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_SearchMatch_f5056>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_d8591(
        p1: allocator<__Cr_unique_ptr_SearchMatch_f5056>,
        __p: *mut __Cr_unique_ptr_SearchMatch_f5056,
    ) {
        __Cr___destroy_at_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_58_47e41(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CollectGarbageCallback>> {
    #[inline]
    pub unsafe fn destroy_3966(
        p1: allocator<unique_ptr_CollectGarbageCallback>,
        __p: *mut unique_ptr_CollectGarbageCallback,
    ) {
        __destroy_at_7fda(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_SamplingHeapProfileNode>> {
    #[inline]
    pub unsafe fn destroy_6bf2(
        p1: allocator<unique_ptr_SamplingHeapProfileNode>,
        __p: *mut unique_ptr_SamplingHeapProfileNode,
    ) {
        __destroy_at_0c64(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_SamplingHeapProfileSample>> {
    #[inline]
    pub unsafe fn destroy_28e3(
        p1: allocator<unique_ptr_SamplingHeapProfileSample>,
        __p: *mut unique_ptr_SamplingHeapProfileSample,
    ) {
        __destroy_at_2b09(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CoverageRange>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CoverageRange_0(
        p1: allocator<unique_ptr_CoverageRange>,
        __p: *mut unique_ptr_CoverageRange,
    ) {
        __destroy_at_unique_ptr_CoverageRange(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_FunctionCoverage>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_FunctionCoverage_0(
        p1: allocator<unique_ptr_FunctionCoverage>,
        __p: *mut unique_ptr_FunctionCoverage,
    ) {
        __destroy_at_unique_ptr_FunctionCoverage(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_PositionTickInfo>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_PositionTickInfo_0(
        p1: allocator<unique_ptr_PositionTickInfo>,
        __p: *mut unique_ptr_PositionTickInfo,
    ) {
        __destroy_at_unique_ptr_PositionTickInfo(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ProfileNode>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ProfileNode_0(
        p1: allocator<unique_ptr_ProfileNode>,
        __p: *mut unique_ptr_ProfileNode,
    ) {
        __destroy_at_unique_ptr_ProfileNode(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ScriptCoverage>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ScriptCoverage_0(
        p1: allocator<unique_ptr_ScriptCoverage>,
        __p: *mut unique_ptr_ScriptCoverage,
    ) {
        __destroy_at_unique_ptr_ScriptCoverage(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CallArgument>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CallArgument_0(
        p1: allocator<unique_ptr_CallArgument>,
        __p: *mut unique_ptr_CallArgument,
    ) {
        __destroy_at_unique_ptr_CallArgument(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_CallFrame_2b440>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_02219(
        p1: allocator<__Cr_unique_ptr_CallFrame_2b440>,
        __p: *mut __Cr_unique_ptr_CallFrame_2b440,
    ) {
        __Cr___destroy_at_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_58_1d30d(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_EntryPreview>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_EntryPreview_0(
        p1: allocator<unique_ptr_EntryPreview>,
        __p: *mut unique_ptr_EntryPreview,
    ) {
        __destroy_at_unique_ptr_EntryPreview(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_InternalPropertyDescriptor>> {
    #[inline]
    pub unsafe fn destroy_5eb5(
        p1: allocator<unique_ptr_InternalPropertyDescriptor>,
        __p: *mut unique_ptr_InternalPropertyDescriptor,
    ) {
        __destroy_at_a8b3(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_PrivatePropertyDescriptor>> {
    #[inline]
    pub unsafe fn destroy_b520(
        p1: allocator<unique_ptr_PrivatePropertyDescriptor>,
        __p: *mut unique_ptr_PrivatePropertyDescriptor,
    ) {
        __destroy_at_7448(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_PropertyDescriptor_0(
        p1: allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>,
        __p: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    ) {
        __destroy_at_unique_ptr_PropertyDescriptor(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_PropertyPreview>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_PropertyPreview_0(
        p1: allocator<unique_ptr_PropertyPreview>,
        __p: *mut unique_ptr_PropertyPreview,
    ) {
        __destroy_at_unique_ptr_PropertyPreview(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_RemoteObject_46b3c>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_RemoteObject_0(
        p1: allocator<__Cr_unique_ptr_RemoteObject_46b3c>,
        __p: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        __destroy_at_unique_ptr_RemoteObject(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_Domain_c2cac>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_d8f63(
        p1: allocator<__Cr_unique_ptr_Domain_c2cac>,
        __p: *mut __Cr_unique_ptr_Domain_c2cac,
    ) {
        __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_5a8be(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_Domain_886c1>> {
    #[inline]
    pub unsafe fn __Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_7f321(
        p1: allocator<__Cr_unique_ptr_Domain_886c1>,
        __p: *mut __Cr_unique_ptr_Domain_886c1,
    ) {
        __Cr___destroy_at_unique_ptr_Domain_unique_ptr_Domain_ptr_58_c70e1(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Value>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Value_0(p1: allocator<unique_ptr_Value>, __p: *mut unique_ptr_Value) {
        __destroy_at_unique_ptr_Value(__p);
    }
}

impl allocator_traits<allocator<vector_Part>> {
    #[inline]
    pub unsafe fn destroy_vector_Part_0(p1: allocator<vector_Part>, __p: *mut vector_Part) {
        __destroy_at_vector_Part(__p);
    }
}

impl allocator_traits<allocator<__Cr_vector_Chunk_c13ac>> {
    #[inline]
    pub unsafe fn destroy_vector_Chunk_0(p1: allocator<__Cr_vector_Chunk_c13ac>, __p: *mut __Cr_vector_Chunk_c13ac) {
        __destroy_at_vector_Chunk(__p);
    }
}

impl allocator_traits<allocator<vector_DeserializationUnit>> {
    #[inline]
    pub unsafe fn destroy_vector_DeserializationUnit_0(
        p1: allocator<vector_DeserializationUnit>,
        __p: *mut vector_DeserializationUnit,
    ) {
        __destroy_at_vector_DeserializationUnit(__p);
    }
}

impl allocator_traits<allocator<WasmWrapperHandle>> {
    #[inline]
    pub unsafe fn destroy_WasmWrapperHandle_0(p1: allocator<WasmWrapperHandle>, __p: *mut WasmWrapperHandle) {
        __destroy_at_WasmWrapperHandle(__p);
    }
}

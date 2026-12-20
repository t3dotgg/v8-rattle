//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{
    LocalUnchecked_Array, LocalUnchecked_Context, LocalUnchecked_Message, LocalUnchecked_Module, LocalUnchecked_Name,
    LocalUnchecked_Object, LocalUnchecked_Value, Local_Value,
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
use crate::lib::__hash_table::{__hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_string_void_ptr};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __Cr_shared_ptr_BackingStore_e6e27, __shared_ptr_emplace_00d4,
    __shared_ptr_emplace_05e3, __shared_ptr_emplace_0df9, __shared_ptr_emplace_19cc, __shared_ptr_emplace_2614,
    __shared_ptr_emplace_35ca, __shared_ptr_emplace_3784, __shared_ptr_emplace_3dd8, __shared_ptr_emplace_52b4,
    __shared_ptr_emplace_65ea, __shared_ptr_emplace_6989, __shared_ptr_emplace_8159, __shared_ptr_emplace_8f17,
    __shared_ptr_emplace_9d0a, __shared_ptr_emplace_AsyncCallbacks_4194,
    __shared_ptr_emplace_Counters_allocator_Counters, __shared_ptr_emplace_DefaultJobState_f6ca,
    __shared_ptr_emplace_Global_Value_b758, __shared_ptr_emplace_InjectedScript_02af,
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper, __shared_ptr_emplace_Recorder_allocator_Recorder,
    __shared_ptr_emplace_Resolver_allocator_Resolver, __shared_ptr_emplace_SectionBuffer_f433,
    __shared_ptr_emplace_StackFrame_allocator_StackFrame, __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    __shared_ptr_emplace_WasmStreaming_68c6, __shared_ptr_emplace_bool_allocator_bool, __shared_ptr_emplace_c0e1,
    __shared_ptr_emplace_d581, __shared_ptr_emplace_dbc6, __shared_ptr_emplace_ecb4,
    __shared_ptr_emplace_string_allocator_string, __shared_ptr_emplace_vector_Chunk_26cb,
    __shared_ptr_emplace_vector_Chunk_ad4f, __shared_ptr_emplace_vector_Chunk_bdc7,
    __shared_ptr_emplace_vector_Chunk_fc5d, __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    __shared_ptr_pointer_001c, __shared_ptr_pointer_099a, __shared_ptr_pointer_0a70, __shared_ptr_pointer_2e3b,
    __shared_ptr_pointer_32eb, __shared_ptr_pointer_3555, __shared_ptr_pointer_3e14, __shared_ptr_pointer_42e5,
    __shared_ptr_pointer_5c71, __shared_ptr_pointer_62d0, __shared_ptr_pointer_7016, __shared_ptr_pointer_71ef,
    __shared_ptr_pointer_7b24, __shared_ptr_pointer_8991, __shared_ptr_pointer_8da1, __shared_ptr_pointer_91e1,
    __shared_ptr_pointer_97fc, __shared_ptr_pointer_9833, __shared_ptr_pointer_BackingStore_ptr_3c1f,
    __shared_ptr_pointer_CancelToken_ptr_aa3d, __shared_ptr_pointer_Collator_ptr_0828,
    __shared_ptr_pointer_Coverage_ptr_c6c3, __shared_ptr_pointer_Duration_ptr_5809,
    __shared_ptr_pointer_FastApiData_ptr_b585, __shared_ptr_pointer_Instant_ptr_822d,
    __shared_ptr_pointer_JSHeapBroker_ptr_856b, __shared_ptr_pointer_Locale_ptr_4ded,
    __shared_ptr_pointer_NativeModule_ptr_a4b4, __shared_ptr_pointer_PlainDate_ptr_93a6,
    __shared_ptr_pointer_PlainTime_ptr_8013, __shared_ptr_pointer_a244, __shared_ptr_pointer_ac3c,
    __shared_ptr_pointer_c37f, __shared_ptr_pointer_d3b9, __shared_ptr_pointer_d801, __shared_ptr_pointer_ecfa,
    __shared_ptr_pointer_f6b5, __shared_ptr_pointer_i8_ptr_822f, __shared_ptr_pointer_vector_u8_ptr_2732,
    shared_ptr_AsyncStackTrace, shared_ptr_Global_Value, shared_ptr_NativeModule, shared_ptr_SectionBuffer,
    shared_ptr_StackFrame, shared_ptr_V8DebuggerScript, weak_ptr_NativeModule,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::forward_list::{
    __forward_list_node_HeapNumberRequest_void_ptr, __forward_list_node_MessageDetails_void_ptr,
    __forward_list_node_const_AstRawString_ptr_void_ptr,
};
use crate::lib::regex::{__state_i8, csub_match, ssub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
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
use crate::src::base::vector::{Vector_const_i8, Vector_const_u8};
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
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::instruction::{InstructionOperand, MoveOperands};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, SwitchOp_Case};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{FieldValuesTable_Snapshot, SnapshotTable_ValueType_Snapshot};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleReducer_c6d1_DeinterleaveLoad,
    WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__hash_table::{
    __Cr___hash_node_base_a514_5a514, __Cr___hash_node_base_a514_fa514, __hash_node_013d, __hash_node_031a,
    __hash_node_057e, __hash_node_0605, __hash_node_08ec, __hash_node_0ddd, __hash_node_0e35, __hash_node_105c,
    __hash_node_1443, __hash_node_18d6, __hash_node_1b5b, __hash_node_1d02, __hash_node_203f, __hash_node_2387,
    __hash_node_26d2, __hash_node_29fa, __hash_node_2a22, __hash_node_2d00, __hash_node_2d30, __hash_node_2e31,
    __hash_node_2ed0, __hash_node_301c, __hash_node_3a4c, __hash_node_3bf9, __hash_node_3fde, __hash_node_4213,
    __hash_node_4254, __hash_node_4798, __hash_node_4a94, __hash_node_4b0f, __hash_node_4e92, __hash_node_51ec,
    __hash_node_5227, __hash_node_54bb, __hash_node_54df, __hash_node_5591, __hash_node_55d5, __hash_node_5a41,
    __hash_node_5af7, __hash_node_5bed, __hash_node_5cec, __hash_node_6196, __hash_node_6213, __hash_node_62c5,
    __hash_node_639c, __hash_node_63ff, __hash_node_65cb, __hash_node_67c9, __hash_node_6bfd, __hash_node_6e32,
    __hash_node_6f99, __hash_node_7495, __hash_node_7511, __hash_node_7615, __hash_node_7c43, __hash_node_7c4a,
    __hash_node_7fb2, __hash_node_82e0, __hash_node_8ab7, __hash_node_8afb, __hash_node_9117, __hash_node_911d,
    __hash_node_92b2, __hash_node_9648, __hash_node_98e3, __hash_node_9a30, __hash_node_9a32, __hash_node_9fbc,
    __hash_node_AllocationObserver_ptr_void_ptr, __hash_node_Builtin_void_ptr, __hash_node_CanonicalGroup_void_ptr,
    __hash_node_CanonicalSingletonGroup_void_ptr, __hash_node_CodeEntry_ptr_void_ptr,
    __hash_node_Handle_HeapObject_void_ptr, __hash_node_Isolate_ptr_void_ptr, __hash_node_NativeModule_ptr_void_ptr,
    __hash_node_Node_ptr_void_ptr, __hash_node_String16_void_ptr, __hash_node_Tagged_HeapObject_void_ptr,
    __hash_node_Tagged_NativeContext_void_ptr, __hash_node_Tagged_Object_void_ptr,
    __hash_node_TraceStateObserver_ptr_void_ptr, __hash_node_WasmCode_ptr_void_ptr, __hash_node_WeakPtr_ptr_void_ptr,
    __hash_node_a2cf, __hash_node_a67a, __hash_node_a6ad, __hash_node_a7c8, __hash_node_a7e2, __hash_node_aab3,
    __hash_node_ab28, __hash_node_ada3, __hash_node_af08, __hash_node_b42f, __hash_node_b5c9, __hash_node_b8cc,
    __hash_node_base_0370, __hash_node_base_03cf, __hash_node_base_0443, __hash_node_base_075a, __hash_node_base_0a34,
    __hash_node_base_0df2, __hash_node_base_12ee, __hash_node_base_1586, __hash_node_base_187c, __hash_node_base_1928,
    __hash_node_base_197b, __hash_node_base_1f8b, __hash_node_base_215a, __hash_node_base_222c, __hash_node_base_274b,
    __hash_node_base_279e, __hash_node_base_28e0, __hash_node_base_2d7e, __hash_node_base_336e, __hash_node_base_3395,
    __hash_node_base_347d, __hash_node_base_39ca, __hash_node_base_3bbe, __hash_node_base_3f41, __hash_node_base_3f67,
    __hash_node_base_4466, __hash_node_base_44e6, __hash_node_base_4589, __hash_node_base_46a5, __hash_node_base_4850,
    __hash_node_base_4974, __hash_node_base_49ad, __hash_node_base_4a4c, __hash_node_base_4a58, __hash_node_base_4b55,
    __hash_node_base_4bd9, __hash_node_base_4fd1, __hash_node_base_4fdb, __hash_node_base_50f7, __hash_node_base_5474,
    __hash_node_base_566a, __hash_node_base_575d, __hash_node_base_576a, __hash_node_base_5c7a, __hash_node_base_5dc5,
    __hash_node_base_5e1b, __hash_node_base_621a, __hash_node_base_6428, __hash_node_base_6f96, __hash_node_base_7111,
    __hash_node_base_72bd, __hash_node_base_736b, __hash_node_base_751e, __hash_node_base_7968, __hash_node_base_7b51,
    __hash_node_base_7ba7, __hash_node_base_7ca1, __hash_node_base_812e, __hash_node_base_8385, __hash_node_base_8610,
    __hash_node_base_86ab, __hash_node_base_8a54, __hash_node_base_8a6b, __hash_node_base_8ca3, __hash_node_base_90ec,
    __hash_node_base_91b8, __hash_node_base_949c, __hash_node_base_9697, __hash_node_base_9739, __hash_node_base_9d25,
    __hash_node_base_9e93, __hash_node_base_9eba, __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    __hash_node_base___hash_node_i32_ptr_void_ptr_ptr, __hash_node_base___hash_node_i32_void_ptr_ptr,
    __hash_node_base___hash_node_u32_void_ptr_ptr, __hash_node_base_a2c4, __hash_node_base_a3bc, __hash_node_base_a64b,
    __hash_node_base_a809, __hash_node_base_a917, __hash_node_base_ab82, __hash_node_base_ad8e, __hash_node_base_afbc,
    __hash_node_base_b089, __hash_node_base_b21d, __hash_node_base_b5af, __hash_node_base_b790, __hash_node_base_b968,
    __hash_node_base_bc70, __hash_node_base_bd74, __hash_node_base_be2e, __hash_node_base_bf86, __hash_node_base_c07d,
    __hash_node_base_c0bd, __hash_node_base_c2fb, __hash_node_base_c47a, __hash_node_base_c782, __hash_node_base_c8c2,
    __hash_node_base_cd1f, __hash_node_base_ce3c, __hash_node_base_ce89, __hash_node_base_d106, __hash_node_base_d268,
    __hash_node_base_d2f5, __hash_node_base_d668, __hash_node_base_d7aa, __hash_node_base_ddde, __hash_node_base_de23,
    __hash_node_base_e0f6, __hash_node_base_e199, __hash_node_base_e1ce, __hash_node_base_e37f, __hash_node_base_e528,
    __hash_node_base_e612, __hash_node_base_e8f9, __hash_node_base_e959, __hash_node_base_eb0c, __hash_node_base_ecac,
    __hash_node_base_ed8e, __hash_node_base_edbe, __hash_node_base_ef42, __hash_node_base_f02a, __hash_node_base_f4a0,
    __hash_node_base_fade, __hash_node_base_fafc, __hash_node_base_fb85, __hash_node_base_fc49, __hash_node_bd3b,
    __hash_node_bd3e, __hash_node_be0e, __hash_node_c0d8, __hash_node_c1bf, __hash_node_c54d, __hash_node_c5af,
    __hash_node_c957, __hash_node_cae0, __hash_node_const_BasicBlock_ptr_void_ptr,
    __hash_node_const_DeoptFrame_ptr_void_ptr, __hash_node_const_MemoryChunk_ptr_void_ptr,
    __hash_node_const_VirtualObject_ptr_void_ptr, __hash_node_const_Zone_ptr_void_ptr, __hash_node_d241,
    __hash_node_d24d, __hash_node_d457, __hash_node_d494, __hash_node_d669, __hash_node_d9d0, __hash_node_de26,
    __hash_node_df8d, __hash_node_e118, __hash_node_e6e8, __hash_node_e770, __hash_node_eaaf, __hash_node_ebb4,
    __hash_node_f2c3, __hash_node_f2e5, __hash_node_f523, __hash_node_i32_ptr_void_ptr, __hash_node_i32_void_ptr,
    __hash_node_u32_void_ptr, __hash_node_void_ptr_void_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_Task_abff1,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback, unique_ptr_CompilationEventCallback,
    unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSymbols,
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
use crate::src::copies::lib::__tree::{
    __Cr___tree_node_Segment_void_ptr_06d8a, __Cr___tree_node_Segment_void_ptr_0e26b,
    __Cr___tree_node_Segment_void_ptr_9b7e3, __Cr___tree_node_Segment_void_ptr_b157e, __tree_node_0184,
    __tree_node_020e, __tree_node_05fb, __tree_node_0f1e, __tree_node_11e7, __tree_node_1ad7, __tree_node_1f21,
    __tree_node_2b94, __tree_node_3008, __tree_node_3428, __tree_node_3e1f, __tree_node_43a7, __tree_node_5714,
    __tree_node_6134, __tree_node_651f, __tree_node_66eb, __tree_node_6a12, __tree_node_73f1, __tree_node_77c2,
    __tree_node_7b5e, __tree_node_81d7, __tree_node_84b9, __tree_node_8aee, __tree_node_8b9f, __tree_node_8e2d,
    __tree_node_8f77, __tree_node_97bc, __tree_node_9c0f, __tree_node_9cf2, __tree_node_9f1a,
    __tree_node_AddressRegion_void_ptr, __tree_node_BasicBlock_ptr_void_ptr, __tree_node_Builtin_void_ptr,
    __tree_node_ElementsKind_void_ptr, __tree_node_HeapObjectHeader_ptr_void_ptr, __tree_node_Node_ptr_void_ptr,
    __tree_node_RpoNumber_void_ptr, __tree_node_String16_void_ptr, __tree_node_Tagged_AccessorPair_void_ptr,
    __tree_node_Variable_ptr_void_ptr, __tree_node_WeakCallbackItem_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_u32_i32_void_ptr,
    __tree_node___value_type_u32_string_void_ptr, __tree_node___value_type_u32_u32_void_ptr,
    __tree_node___value_type_u8_u8_void_ptr, __tree_node___value_type_usize_i32_void_ptr,
    __tree_node___value_type_usize_u32_void_ptr, __tree_node_a0cb, __tree_node_a66a, __tree_node_adf4,
    __tree_node_b17c, __tree_node_b1f7, __tree_node_b2bc, __tree_node_b63b, __tree_node_b6a4, __tree_node_bc6c,
    __tree_node_bd7b, __tree_node_c255, __tree_node_cc8f, __tree_node_const_MemoryChunk_ptr_void_ptr, __tree_node_d314,
    __tree_node_d3eb, __tree_node_dafc, __tree_node_e1ab, __tree_node_e851, __tree_node_eb0c, __tree_node_efc7,
    __tree_node_f713, __tree_node_f73a, __tree_node_fa79, __tree_node_i32_void_ptr,
    __tree_node_shared_ptr_NativeModule_void_ptr, __tree_node_string_view_void_ptr, __tree_node_u16_void_ptr,
    __tree_node_u32_void_ptr, __tree_node_usize_void_ptr, __tree_node_void_ptr_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_41d9, pair_9527,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_InstanceType_MapRef, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_Nestability_unique_ptr_Task, pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr,
    pair_String16_5977, pair_Tagged_String__i32, pair_VariableProxy_ptr_i32, pair_Variable_ptr_Variable_ptr, pair_a11d,
    pair_const_PhiOp_ptr_const_OpIndex, pair_const_i8_ptr_i32, pair_const_void_ptr_const_void_ptr, pair_i32_Label_ptr,
    pair_i32_Node_ptr, pair_i32_String16, pair_i32_V8StackTraceId, pair_i32_ValueNode_ptr, pair_i32_usize, pair_i8_i8,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_string_f64,
    pair_u32_CallTargetVector, pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8, pair_usize_NormalPage_ptr,
    pair_usize_const_i8_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, __Cr_vector_u16_afb8d, vector_DeserializationUnit, vector_Part, vector_ValueType,
    vector_u8,
};
use crate::src::copies::lib::list::{
    __list_node_2e71, __list_node_EntryBuilder_void_ptr, __list_node_Request_void_ptr, __list_node_d1f4,
};
use crate::src::copies::lib::map::{__map_const_iterator_2e1c, __map_const_iterator_c9b9};
use crate::src::copies::lib::span::span_const_i8;
use crate::src::copies::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b,
    tuple_u32_u32_u32,
};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_4;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::WasmScript_DebugSymbols;
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState_ObjectPosition, TranslatedValue,
};
use crate::src::diagnostics::gdb_jit::MaglevVariableInfo;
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
    DirectHandleUnchecked_InternalizedString, DirectHandleUnchecked_JSAny, DirectHandleUnchecked_JSGeneratorObject,
    DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_JSPromise, DirectHandleUnchecked_JSReceiver,
    DirectHandleUnchecked_Map, DirectHandleUnchecked_Object, DirectHandleUnchecked_Script,
    DirectHandleUnchecked_SourceTextModule, DirectHandleUnchecked_String_, DirectHandleUnchecked_WasmModuleObject,
    DirectHandleUnchecked_WasmTagObject, Handle_3ca6, Handle_BytecodeArray, Handle_Code, Handle_HeapObject,
    Handle_JSFunction, Handle_JSObject, Handle_JSTypedArray, Handle_Map, Handle_NativeContext, Handle_Object,
    Handle_PrototypeInfo, Handle_ScopeInfo, Handle_Script, Handle_SharedFunctionInfo,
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
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData, GCRootsProvider};
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_heap::LocalHeap;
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
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation, JsonProperty};
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range_Iterator__StackEntry;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_ir::{ControlNode, EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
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
use crate::src::objects::string_forwarding_table::StringForwardingTable_Block;
use crate::src::objects::swiss_name_dictionary::{
    SwissNameDictionary_Rehash_Isolate_Entry, SwissNameDictionary_Rehash_LocalIsolate_Entry,
};
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_HeapObject, Tagged_Map, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_String_,
    Tagged_WeakArrayList,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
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
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
use crate::src::runtime::runtime_object::PrivateMember;
use crate::src::runtime::runtime_regexp::CompiledReplacement_ReplacementPart;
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
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::{WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    CallTarget, NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal,
    WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[inline]
pub unsafe fn __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_c183f(
    __n: __element_count,
    __align: usize,
) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
    let size: usize = __n.wrapping_mul(size_of::<WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry;
    }
    rt::operator_new(size) as *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_7ac6a(
    __n: __element_count,
    __align: usize,
) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
    let size: usize = __n.wrapping_mul(size_of::<WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry;
    }
    rt::operator_new(size) as *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Entry___element_count_usize_35_a2729(
    __n: __element_count,
    __align: usize,
) -> *mut SwissNameDictionary_Rehash_LocalIsolate_Entry {
    let size: usize = __n.wrapping_mul(size_of::<SwissNameDictionary_Rehash_LocalIsolate_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SwissNameDictionary_Rehash_LocalIsolate_Entry;
    }
    rt::operator_new(size) as *mut SwissNameDictionary_Rehash_LocalIsolate_Entry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Entry___element_count_usize_35_6ade4(
    __n: __element_count,
    __align: usize,
) -> *mut FastIterateArray_Entry {
    let size: usize = __n.wrapping_mul(size_of::<FastIterateArray_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FastIterateArray_Entry;
    }
    rt::operator_new(size) as *mut FastIterateArray_Entry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Entry___element_count_usize_35_8a7c2(
    __n: __element_count,
    __align: usize,
) -> *mut SwissNameDictionary_Rehash_Isolate_Entry {
    let size: usize = __n.wrapping_mul(size_of::<SwissNameDictionary_Rehash_Isolate_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SwissNameDictionary_Rehash_Isolate_Entry;
    }
    rt::operator_new(size) as *mut SwissNameDictionary_Rehash_Isolate_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_LoopHeader(
    __n: __element_count,
    __align: usize,
) -> *mut RawMachineAssembler_MakeReschedulable_LoopHeader {
    let size: usize = __n.wrapping_mul(size_of::<RawMachineAssembler_MakeReschedulable_LoopHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RawMachineAssembler_MakeReschedulable_LoopHeader;
    }
    rt::operator_new(size) as *mut RawMachineAssembler_MakeReschedulable_LoopHeader
}

#[inline]
pub unsafe fn __libcpp_allocate_ScriptData(
    __n: __element_count,
    __align: usize,
) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    let size: usize = __n.wrapping_mul(size_of::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData;
    }
    rt::operator_new(size) as *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_State_ptr___element_count_usize_35_8b509(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Formatter_State {
    let size: usize = __n.wrapping_mul(size_of::<*mut Formatter_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Formatter_State;
    }
    rt::operator_new(size) as *mut *mut Formatter_State
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_State___element_count_usize_35_294b8(
    __n: __element_count,
    __align: usize,
) -> *mut Formatter_State {
    let size: usize = __n.wrapping_mul(size_of::<Formatter_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Formatter_State;
    }
    rt::operator_new(size) as *mut Formatter_State
}

#[inline]
pub unsafe fn __libcpp_allocate_StackTraceDebugDetails(
    __n: __element_count,
    __align: usize,
) -> *mut StackTraceDebugDetails {
    let size: usize = __n.wrapping_mul(size_of::<StackTraceDebugDetails>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StackTraceDebugDetails;
    }
    rt::operator_new(size) as *mut StackTraceDebugDetails
}

#[inline]
pub unsafe fn __libcpp_allocate_AlignedType_4(__n: __element_count, __align: usize) -> *mut AlignedType_4 {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AlignedType_4;
    }
    rt::operator_new(size) as *mut AlignedType_4
}

#[inline]
pub unsafe fn __libcpp_allocate_FormatArgImpl(__n: __element_count, __align: usize) -> *mut FormatArgImpl {
    let size: usize = __n.wrapping_mul(size_of::<FormatArgImpl>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FormatArgImpl;
    }
    rt::operator_new(size) as *mut FormatArgImpl
}

#[inline]
pub unsafe fn __libcpp_allocate_bool(__n: __element_count, __align: usize) -> *mut bool {
    let size: usize = __n.wrapping_mul(size_of::<bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut bool;
    }
    rt::operator_new(size) as *mut bool
}

#[inline]
pub unsafe fn __libcpp_allocate_i8_ptr(__n: __element_count, __align: usize) -> *mut *mut i8 {
    let size: usize = __n.wrapping_mul(size_of::<*mut i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut i8;
    }
    rt::operator_new(size) as *mut *mut i8
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_u16___element_count_usize_35_8e338(
    __n: __element_count,
    __align: usize,
) -> *mut u16 {
    let size: usize = __n.wrapping_mul(size_of::<u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut u16;
    }
    rt::operator_new(size) as *mut u16
}

#[inline]
pub unsafe fn __libcpp_allocate_i8(__n: __element_count, __align: usize) -> *mut i8 {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i8;
    }
    rt::operator_new(size) as *mut i8
}

#[inline]
pub unsafe fn __libcpp_allocate_const_i8_ptr(__n: __element_count, __align: usize) -> *mut *const i8 {
    let size: usize = __n.wrapping_mul(size_of::<*const i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const i8;
    }
    rt::operator_new(size) as *mut *const i8
}

#[inline]
pub unsafe fn __libcpp_allocate_const_HeapObjectHeader_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const HeapObjectHeader {
    let size: usize = __n.wrapping_mul(size_of::<*const HeapObjectHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const HeapObjectHeader;
    }
    rt::operator_new(size) as *mut *const HeapObjectHeader
}

#[inline]
pub unsafe fn __libcpp_allocate_const_CpuProfileNode_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const CpuProfileNode {
    let size: usize = __n.wrapping_mul(size_of::<*const CpuProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const CpuProfileNode;
    }
    rt::operator_new(size) as *mut *const CpuProfileNode
}

#[inline]
pub unsafe fn __libcpp_allocate_7b1a(__n: __element_count, __align: usize) -> *mut *const TemplateHashMapEntry_d008 {
    let size: usize = __n.wrapping_mul(size_of::<*const TemplateHashMapEntry_d008>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const TemplateHashMapEntry_d008;
    }
    rt::operator_new(size) as *mut *const TemplateHashMapEntry_d008
}

#[inline]
pub unsafe fn __libcpp_allocate_const_ProfileNode_ptr(__n: __element_count, __align: usize) -> *mut *const ProfileNode {
    let size: usize = __n.wrapping_mul(size_of::<*const ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const ProfileNode;
    }
    rt::operator_new(size) as *mut *const ProfileNode
}

#[inline]
pub unsafe fn __libcpp_allocate_const_CompilationDependency_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const CompilationDependency {
    let size: usize = __n.wrapping_mul(size_of::<*const CompilationDependency>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const CompilationDependency;
    }
    rt::operator_new(size) as *mut *const CompilationDependency
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Block_ptr(__n: __element_count, __align: usize) -> *mut *const Block {
    let size: usize = __n.wrapping_mul(size_of::<*const Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Block;
    }
    rt::operator_new(size) as *mut *const Block
}

#[inline]
pub unsafe fn __libcpp_allocate_const_FrameStateOp_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const FrameStateOp {
    let size: usize = __n.wrapping_mul(size_of::<*const FrameStateOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const FrameStateOp;
    }
    rt::operator_new(size) as *mut *const FrameStateOp
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Operation_ptr(__n: __element_count, __align: usize) -> *mut *const Operation {
    let size: usize = __n.wrapping_mul(size_of::<*const Operation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Operation;
    }
    rt::operator_new(size) as *mut *const Operation
}

#[inline]
pub unsafe fn __libcpp_allocate_const_BasicBlock_ptr(__n: __element_count, __align: usize) -> *mut *const BasicBlock {
    let size: usize = __n.wrapping_mul(size_of::<*const BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const BasicBlock;
    }
    rt::operator_new(size) as *mut *const BasicBlock
}

#[inline]
pub unsafe fn __libcpp_allocate_const_NodeBase_ptr(__n: __element_count, __align: usize) -> *mut *const NodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*const NodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const NodeBase;
    }
    rt::operator_new(size) as *mut *const NodeBase
}

#[inline]
pub unsafe fn __libcpp_allocate_const_VirtualObject_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const VirtualObject {
    let size: usize = __n.wrapping_mul(size_of::<*const VirtualObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const VirtualObject;
    }
    rt::operator_new(size) as *mut *const VirtualObject
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectStatsEntry(
    __n: __element_count,
    __align: usize,
) -> *mut HeapStatistics_ObjectStatsEntry {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_ObjectStatsEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapStatistics_ObjectStatsEntry;
    }
    rt::operator_new(size) as *mut HeapStatistics_ObjectStatsEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_PageStatistics(
    __n: __element_count,
    __align: usize,
) -> *mut HeapStatistics_PageStatistics {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_PageStatistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapStatistics_PageStatistics;
    }
    rt::operator_new(size) as *mut HeapStatistics_PageStatistics
}

#[inline]
pub unsafe fn __libcpp_allocate_SpaceStatistics(
    __n: __element_count,
    __align: usize,
) -> *mut HeapStatistics_SpaceStatistics {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_SpaceStatistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapStatistics_SpaceStatistics;
    }
    rt::operator_new(size) as *mut HeapStatistics_SpaceStatistics
}

#[inline]
pub unsafe fn __libcpp_allocate_SweptPageState(
    __n: __element_count,
    __align: usize,
) -> *mut SweepingState_SweptPageState {
    let size: usize = __n.wrapping_mul(size_of::<SweepingState_SweptPageState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SweepingState_SweptPageState;
    }
    rt::operator_new(size) as *mut SweepingState_SweptPageState
}

#[inline]
pub unsafe fn __libcpp_allocate_SweepingState(__n: __element_count, __align: usize) -> *mut SweepingState {
    let size: usize = __n.wrapping_mul(size_of::<SweepingState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SweepingState;
    }
    rt::operator_new(size) as *mut SweepingState
}

#[inline]
pub unsafe fn __libcpp_allocate_BasePage_ptr(__n: __element_count, __align: usize) -> *mut *mut BasePage {
    let size: usize = __n.wrapping_mul(size_of::<*mut BasePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut BasePage;
    }
    rt::operator_new(size) as *mut *mut BasePage
}

#[inline]
pub unsafe fn __libcpp_allocate_eb15(__n: __element_count, __align: usize) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_MicrotaskQueue_1c92>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicPersistent_MicrotaskQueue_1c92;
    }
    rt::operator_new(size) as *mut BasicPersistent_MicrotaskQueue_1c92
}

#[inline]
pub unsafe fn __libcpp_allocate_Block(__n: __element_count, __align: usize) -> *mut FreeList_Block {
    let size: usize = __n.wrapping_mul(size_of::<FreeList_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FreeList_Block;
    }
    rt::operator_new(size) as *mut FreeList_Block
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapBase_ptr(__n: __element_count, __align: usize) -> *mut *mut HeapBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut HeapBase;
    }
    rt::operator_new(size) as *mut *mut HeapBase
}

#[inline]
pub unsafe fn __libcpp_allocate_MoveListener_ptr(__n: __element_count, __align: usize) -> *mut *mut MoveListener {
    let size: usize = __n.wrapping_mul(size_of::<*mut MoveListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut MoveListener;
    }
    rt::operator_new(size) as *mut *mut MoveListener
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_7580c(
    __n: __element_count,
    __align: usize,
) -> *mut *mut NormalPage {
    let size: usize = __n.wrapping_mul(size_of::<*mut NormalPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut NormalPage;
    }
    rt::operator_new(size) as *mut *mut NormalPage
}

#[inline]
pub unsafe fn __libcpp_allocate_NormalPageSpace_ptr(__n: __element_count, __align: usize) -> *mut *mut NormalPageSpace {
    let size: usize = __n.wrapping_mul(size_of::<*mut NormalPageSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut NormalPageSpace;
    }
    rt::operator_new(size) as *mut *mut NormalPageSpace
}

#[inline]
pub unsafe fn __libcpp_allocate_PageMemoryRegion_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut PageMemoryRegion {
    let size: usize = __n.wrapping_mul(size_of::<*mut PageMemoryRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut PageMemoryRegion;
    }
    rt::operator_new(size) as *mut *mut PageMemoryRegion
}

#[inline]
pub unsafe fn __libcpp_allocate_PreFinalizer(__n: __element_count, __align: usize) -> *mut PreFinalizer {
    let size: usize = __n.wrapping_mul(size_of::<PreFinalizer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PreFinalizer;
    }
    rt::operator_new(size) as *mut PreFinalizer
}

#[inline]
pub unsafe fn __libcpp_allocate_AllocationObserver_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut StatsCollector_AllocationObserver {
    let size: usize = __n.wrapping_mul(size_of::<*mut StatsCollector_AllocationObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut StatsCollector_AllocationObserver;
    }
    rt::operator_new(size) as *mut *mut StatsCollector_AllocationObserver
}

#[inline]
pub unsafe fn __libcpp_allocate_a090(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    let size: usize = __n.wrapping_mul(size_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Sweeper_SweepingOnMutatorThreadObserver;
    }
    rt::operator_new(size) as *mut *mut Sweeper_SweepingOnMutatorThreadObserver
}

#[inline]
pub unsafe fn __libcpp_allocate_f64(__n: __element_count, __align: usize) -> *mut f64 {
    let size: usize = __n.wrapping_mul(size_of::<f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut f64;
    }
    rt::operator_new(size) as *mut f64
}

#[inline]
pub unsafe fn __libcpp_allocate_f32(__n: __element_count, __align: usize) -> *mut f32 {
    let size: usize = __n.wrapping_mul(size_of::<f32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut f32;
    }
    rt::operator_new(size) as *mut f32
}

#[inline]
pub unsafe fn __libcpp_allocate_Local(
    __n: __element_count,
    __align: usize,
) -> *mut Worklist_Tagged_HeapObject_64_Local {
    let size: usize = __n.wrapping_mul(size_of::<Worklist_Tagged_HeapObject_64_Local>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Worklist_Tagged_HeapObject_64_Local;
    }
    rt::operator_new(size) as *mut Worklist_Tagged_HeapObject_64_Local
}

#[inline]
pub unsafe fn __libcpp_allocate_Locale(__n: __element_count, __align: usize) -> *mut Locale {
    let size: usize = __n.wrapping_mul(size_of::<Locale>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Locale;
    }
    rt::operator_new(size) as *mut Locale
}

#[inline]
pub unsafe fn __libcpp_allocate_MeasureUnit(__n: __element_count, __align: usize) -> *mut MeasureUnit {
    let size: usize = __n.wrapping_mul(size_of::<MeasureUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MeasureUnit;
    }
    rt::operator_new(size) as *mut MeasureUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_UnicodeString(__n: __element_count, __align: usize) -> *mut UnicodeString {
    let size: usize = __n.wrapping_mul(size_of::<UnicodeString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut UnicodeString;
    }
    rt::operator_new(size) as *mut UnicodeString
}

#[inline]
pub unsafe fn __libcpp_allocate_i32_ptr(__n: __element_count, __align: usize) -> *mut *mut i32 {
    let size: usize = __n.wrapping_mul(size_of::<*mut i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut i32;
    }
    rt::operator_new(size) as *mut *mut i32
}

#[inline]
pub unsafe fn __libcpp_allocate_i32(__n: __element_count, __align: usize) -> *mut i32 {
    let size: usize = __n.wrapping_mul(size_of::<i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i32;
    }
    rt::operator_new(size) as *mut i32
}

#[inline]
pub unsafe fn __libcpp_allocate_isize(__n: __element_count, __align: usize) -> *mut isize {
    let size: usize = __n.wrapping_mul(size_of::<isize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut isize;
    }
    rt::operator_new(size) as *mut isize
}

#[inline]
pub unsafe fn __libcpp_allocate_i16(__n: __element_count, __align: usize) -> *mut i16 {
    let size: usize = __n.wrapping_mul(size_of::<i16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i16;
    }
    rt::operator_new(size) as *mut i16
}

#[inline]
pub unsafe fn __libcpp_allocate_36b1(
    __n: __element_count,
    __align: usize,
) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_const_AstRawString_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __forward_list_node_const_AstRawString_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __forward_list_node_const_AstRawString_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_0b90(
    __n: __element_count,
    __align: usize,
) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_HeapNumberRequest_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __forward_list_node_HeapNumberRequest_void_ptr;
    }
    rt::operator_new(size) as *mut __forward_list_node_HeapNumberRequest_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_5e4d(
    __n: __element_count,
    __align: usize,
) -> *mut __forward_list_node_MessageDetails_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_MessageDetails_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __forward_list_node_MessageDetails_void_ptr;
    }
    rt::operator_new(size) as *mut __forward_list_node_MessageDetails_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_eef8(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_MemoryChunk_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_MemoryChunk_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_MemoryChunk_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_MemoryChunk_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_9758(__n: __element_count, __align: usize) -> *mut __hash_node_const_Zone_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Zone_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_Zone_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_Zone_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_77f6(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_BasicBlock_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_BasicBlock_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_BasicBlock_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_BasicBlock_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_25cf(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_DeoptFrame_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_DeoptFrame_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_DeoptFrame_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_DeoptFrame_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_86a6(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_VirtualObject_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_VirtualObject_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_VirtualObject_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_VirtualObject_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_i32_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_i32_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_i32_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_i32_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_i32_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_i32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_3fda(__n: __element_count, __align: usize) -> *mut __hash_node_a7e2 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a7e2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_a7e2;
    }
    rt::operator_new(size) as *mut __hash_node_a7e2
}

#[inline]
pub unsafe fn __libcpp_allocate_437a(__n: __element_count, __align: usize) -> *mut __hash_node_a67a {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a67a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_a67a;
    }
    rt::operator_new(size) as *mut __hash_node_a67a
}

#[inline]
pub unsafe fn __libcpp_allocate_218d(__n: __element_count, __align: usize) -> *mut __hash_node_a7c8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a7c8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_a7c8;
    }
    rt::operator_new(size) as *mut __hash_node_a7c8
}

#[inline]
pub unsafe fn __libcpp_allocate_6735(__n: __element_count, __align: usize) -> *mut __hash_node_639c {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_639c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_639c;
    }
    rt::operator_new(size) as *mut __hash_node_639c
}

#[inline]
pub unsafe fn __libcpp_allocate_839e(__n: __element_count, __align: usize) -> *mut __hash_node_ada3 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ada3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_ada3;
    }
    rt::operator_new(size) as *mut __hash_node_ada3
}

#[inline]
pub unsafe fn __libcpp_allocate_85a7(__n: __element_count, __align: usize) -> *mut __hash_node_aab3 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_aab3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_aab3;
    }
    rt::operator_new(size) as *mut __hash_node_aab3
}

#[inline]
pub unsafe fn __libcpp_allocate_a789(__n: __element_count, __align: usize) -> *mut __hash_node_a6ad {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a6ad>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_a6ad;
    }
    rt::operator_new(size) as *mut __hash_node_a6ad
}

#[inline]
pub unsafe fn __libcpp_allocate_f3a9(__n: __element_count, __align: usize) -> *mut __hash_node_b8cc {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b8cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b8cc;
    }
    rt::operator_new(size) as *mut __hash_node_b8cc
}

#[inline]
pub unsafe fn __libcpp_allocate_1d50(__n: __element_count, __align: usize) -> *mut __hash_node_c957 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c957>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_c957;
    }
    rt::operator_new(size) as *mut __hash_node_c957
}

#[inline]
pub unsafe fn __libcpp_allocate_cce0(__n: __element_count, __align: usize) -> *mut __hash_node_9fbc {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9fbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9fbc;
    }
    rt::operator_new(size) as *mut __hash_node_9fbc
}

#[inline]
pub unsafe fn __libcpp_allocate_58dc(__n: __element_count, __align: usize) -> *mut __hash_node_9648 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9648>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9648;
    }
    rt::operator_new(size) as *mut __hash_node_9648
}

#[inline]
pub unsafe fn __libcpp_allocate_8873(__n: __element_count, __align: usize) -> *mut __hash_node_df8d {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_df8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_df8d;
    }
    rt::operator_new(size) as *mut __hash_node_df8d
}

#[inline]
pub unsafe fn __libcpp_allocate_07a6(__n: __element_count, __align: usize) -> *mut __hash_node_54df {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_54df>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_54df;
    }
    rt::operator_new(size) as *mut __hash_node_54df
}

#[inline]
pub unsafe fn __libcpp_allocate_279f(__n: __element_count, __align: usize) -> *mut __hash_node_5227 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5227>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5227;
    }
    rt::operator_new(size) as *mut __hash_node_5227
}

#[inline]
pub unsafe fn __libcpp_allocate_7d1e(__n: __element_count, __align: usize) -> *mut __hash_node_bd3b {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bd3b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_bd3b;
    }
    rt::operator_new(size) as *mut __hash_node_bd3b
}

#[inline]
pub unsafe fn __libcpp_allocate_0037(__n: __element_count, __align: usize) -> *mut __hash_node_e770 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e770>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e770;
    }
    rt::operator_new(size) as *mut __hash_node_e770
}

#[inline]
pub unsafe fn __libcpp_allocate_c6ad(__n: __element_count, __align: usize) -> *mut __hash_node_f2c3 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f2c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_f2c3;
    }
    rt::operator_new(size) as *mut __hash_node_f2c3
}

#[inline]
pub unsafe fn __libcpp_allocate_a586(__n: __element_count, __align: usize) -> *mut __hash_node_a2cf {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a2cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_a2cf;
    }
    rt::operator_new(size) as *mut __hash_node_a2cf
}

#[inline]
pub unsafe fn __libcpp_allocate_6b8b(__n: __element_count, __align: usize) -> *mut __hash_node_6f99 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6f99>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_6f99;
    }
    rt::operator_new(size) as *mut __hash_node_6f99
}

#[inline]
pub unsafe fn __libcpp_allocate_5e2e(__n: __element_count, __align: usize) -> *mut __hash_node_2ed0 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2ed0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2ed0;
    }
    rt::operator_new(size) as *mut __hash_node_2ed0
}

#[inline]
pub unsafe fn __libcpp_allocate_9214(__n: __element_count, __align: usize) -> *mut __hash_node_5bed {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5bed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5bed;
    }
    rt::operator_new(size) as *mut __hash_node_5bed
}

#[inline]
pub unsafe fn __libcpp_allocate_3315(__n: __element_count, __align: usize) -> *mut __hash_node_e6e8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e6e8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e6e8;
    }
    rt::operator_new(size) as *mut __hash_node_e6e8
}

#[inline]
pub unsafe fn __libcpp_allocate_981f(__n: __element_count, __align: usize) -> *mut __hash_node_e118 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e118>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e118;
    }
    rt::operator_new(size) as *mut __hash_node_e118
}

#[inline]
pub unsafe fn __libcpp_allocate_2730(__n: __element_count, __align: usize) -> *mut __hash_node_6196 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6196>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_6196;
    }
    rt::operator_new(size) as *mut __hash_node_6196
}

#[inline]
pub unsafe fn __libcpp_allocate_a0a2(__n: __element_count, __align: usize) -> *mut __hash_node_cae0 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_cae0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_cae0;
    }
    rt::operator_new(size) as *mut __hash_node_cae0
}

#[inline]
pub unsafe fn __libcpp_allocate_8527(__n: __element_count, __align: usize) -> *mut __hash_node_3a4c {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3a4c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_3a4c;
    }
    rt::operator_new(size) as *mut __hash_node_3a4c
}

#[inline]
pub unsafe fn __libcpp_allocate_37fd(__n: __element_count, __align: usize) -> *mut __hash_node_b42f {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b42f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b42f;
    }
    rt::operator_new(size) as *mut __hash_node_b42f
}

#[inline]
pub unsafe fn __libcpp_allocate_d60f(__n: __element_count, __align: usize) -> *mut __hash_node_8ab7 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8ab7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_8ab7;
    }
    rt::operator_new(size) as *mut __hash_node_8ab7
}

#[inline]
pub unsafe fn __libcpp_allocate_2797(__n: __element_count, __align: usize) -> *mut __hash_node_0e35 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0e35>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0e35;
    }
    rt::operator_new(size) as *mut __hash_node_0e35
}

#[inline]
pub unsafe fn __libcpp_allocate_2329(__n: __element_count, __align: usize) -> *mut __hash_node_d241 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d241>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d241;
    }
    rt::operator_new(size) as *mut __hash_node_d241
}

#[inline]
pub unsafe fn __libcpp_allocate_6b1d(__n: __element_count, __align: usize) -> *mut __hash_node_82e0 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_82e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_82e0;
    }
    rt::operator_new(size) as *mut __hash_node_82e0
}

#[inline]
pub unsafe fn __libcpp_allocate_4cae(__n: __element_count, __align: usize) -> *mut __hash_node_2d00 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2d00>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2d00;
    }
    rt::operator_new(size) as *mut __hash_node_2d00
}

#[inline]
pub unsafe fn __libcpp_allocate_5b11(__n: __element_count, __align: usize) -> *mut __hash_node_5591 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5591>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5591;
    }
    rt::operator_new(size) as *mut __hash_node_5591
}

#[inline]
pub unsafe fn __libcpp_allocate_8f38(__n: __element_count, __align: usize) -> *mut __hash_node_4254 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4254>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4254;
    }
    rt::operator_new(size) as *mut __hash_node_4254
}

#[inline]
pub unsafe fn __libcpp_allocate_75a8(__n: __element_count, __align: usize) -> *mut __hash_node_62c5 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_62c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_62c5;
    }
    rt::operator_new(size) as *mut __hash_node_62c5
}

#[inline]
pub unsafe fn __libcpp_allocate_4004(__n: __element_count, __align: usize) -> *mut __hash_node_7495 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7495>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7495;
    }
    rt::operator_new(size) as *mut __hash_node_7495
}

#[inline]
pub unsafe fn __libcpp_allocate_1d2a(__n: __element_count, __align: usize) -> *mut __hash_node_203f {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_203f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_203f;
    }
    rt::operator_new(size) as *mut __hash_node_203f
}

#[inline]
pub unsafe fn __libcpp_allocate_c0e0(__n: __element_count, __align: usize) -> *mut __hash_node_5a41 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5a41>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5a41;
    }
    rt::operator_new(size) as *mut __hash_node_5a41
}

#[inline]
pub unsafe fn __libcpp_allocate_16a3(__n: __element_count, __align: usize) -> *mut __hash_node_2a22 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2a22>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2a22;
    }
    rt::operator_new(size) as *mut __hash_node_2a22
}

#[inline]
pub unsafe fn __libcpp_allocate_1cbb(__n: __element_count, __align: usize) -> *mut __hash_node_7615 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7615>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7615;
    }
    rt::operator_new(size) as *mut __hash_node_7615
}

#[inline]
pub unsafe fn __libcpp_allocate_ad6e(__n: __element_count, __align: usize) -> *mut __hash_node_6bfd {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6bfd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_6bfd;
    }
    rt::operator_new(size) as *mut __hash_node_6bfd
}

#[inline]
pub unsafe fn __libcpp_allocate_ea27(__n: __element_count, __align: usize) -> *mut __hash_node_4e92 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4e92>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4e92;
    }
    rt::operator_new(size) as *mut __hash_node_4e92
}

#[inline]
pub unsafe fn __libcpp_allocate_d3ae(__n: __element_count, __align: usize) -> *mut __hash_node_18d6 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_18d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_18d6;
    }
    rt::operator_new(size) as *mut __hash_node_18d6
}

#[inline]
pub unsafe fn __libcpp_allocate_64c0(__n: __element_count, __align: usize) -> *mut __hash_node_54bb {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_54bb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_54bb;
    }
    rt::operator_new(size) as *mut __hash_node_54bb
}

#[inline]
pub unsafe fn __libcpp_allocate_aaa3(__n: __element_count, __align: usize) -> *mut __hash_node_d494 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d494>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d494;
    }
    rt::operator_new(size) as *mut __hash_node_d494
}

#[inline]
pub unsafe fn __libcpp_allocate_ef69(__n: __element_count, __align: usize) -> *mut __hash_node_5cec {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5cec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5cec;
    }
    rt::operator_new(size) as *mut __hash_node_5cec
}

#[inline]
pub unsafe fn __libcpp_allocate_ef11(__n: __element_count, __align: usize) -> *mut __hash_node_d669 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d669>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d669;
    }
    rt::operator_new(size) as *mut __hash_node_d669
}

#[inline]
pub unsafe fn __libcpp_allocate_a4ce(__n: __element_count, __align: usize) -> *mut __hash_node_08ec {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_08ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_08ec;
    }
    rt::operator_new(size) as *mut __hash_node_08ec
}

#[inline]
pub unsafe fn __libcpp_allocate_358e(__n: __element_count, __align: usize) -> *mut __hash_node_7511 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7511>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7511;
    }
    rt::operator_new(size) as *mut __hash_node_7511
}

#[inline]
pub unsafe fn __libcpp_allocate_a63a(__n: __element_count, __align: usize) -> *mut __hash_node_c1bf {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c1bf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_c1bf;
    }
    rt::operator_new(size) as *mut __hash_node_c1bf
}

#[inline]
pub unsafe fn __libcpp_allocate_afe1(__n: __element_count, __align: usize) -> *mut __hash_node_26d2 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_26d2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_26d2;
    }
    rt::operator_new(size) as *mut __hash_node_26d2
}

#[inline]
pub unsafe fn __libcpp_allocate_aea1(__n: __element_count, __align: usize) -> *mut __hash_node_c0d8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c0d8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_c0d8;
    }
    rt::operator_new(size) as *mut __hash_node_c0d8
}

#[inline]
pub unsafe fn __libcpp_allocate_92b1(__n: __element_count, __align: usize) -> *mut __hash_node_6213 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6213>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_6213;
    }
    rt::operator_new(size) as *mut __hash_node_6213
}

#[inline]
pub unsafe fn __libcpp_allocate_fc97(__n: __element_count, __align: usize) -> *mut __hash_node_98e3 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_98e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_98e3;
    }
    rt::operator_new(size) as *mut __hash_node_98e3
}

#[inline]
pub unsafe fn __libcpp_allocate_8000(__n: __element_count, __align: usize) -> *mut __hash_node_2d30 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2d30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2d30;
    }
    rt::operator_new(size) as *mut __hash_node_2d30
}

#[inline]
pub unsafe fn __libcpp_allocate_ee97(__n: __element_count, __align: usize) -> *mut __hash_node_7fb2 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7fb2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7fb2;
    }
    rt::operator_new(size) as *mut __hash_node_7fb2
}

#[inline]
pub unsafe fn __libcpp_allocate_19b6(__n: __element_count, __align: usize) -> *mut __hash_node_7c4a {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7c4a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7c4a;
    }
    rt::operator_new(size) as *mut __hash_node_7c4a
}

#[inline]
pub unsafe fn __libcpp_allocate_35c3(__n: __element_count, __align: usize) -> *mut __hash_node_c54d {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c54d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_c54d;
    }
    rt::operator_new(size) as *mut __hash_node_c54d
}

#[inline]
pub unsafe fn __libcpp_allocate_aa28(__n: __element_count, __align: usize) -> *mut __hash_node_eaaf {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_eaaf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_eaaf;
    }
    rt::operator_new(size) as *mut __hash_node_eaaf
}

#[inline]
pub unsafe fn __libcpp_allocate_39ac(__n: __element_count, __align: usize) -> *mut __hash_node_301c {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_301c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_301c;
    }
    rt::operator_new(size) as *mut __hash_node_301c
}

#[inline]
pub unsafe fn __libcpp_allocate_766d(__n: __element_count, __align: usize) -> *mut __hash_node_8afb {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8afb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_8afb;
    }
    rt::operator_new(size) as *mut __hash_node_8afb
}

#[inline]
pub unsafe fn __libcpp_allocate_6115(__n: __element_count, __align: usize) -> *mut __hash_node_2e31 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2e31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2e31;
    }
    rt::operator_new(size) as *mut __hash_node_2e31
}

#[inline]
pub unsafe fn __libcpp_allocate_fb1d(__n: __element_count, __align: usize) -> *mut __hash_node_9a32 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9a32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9a32;
    }
    rt::operator_new(size) as *mut __hash_node_9a32
}

#[inline]
pub unsafe fn __libcpp_allocate_2b73(__n: __element_count, __align: usize) -> *mut __hash_node_1b5b {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1b5b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_1b5b;
    }
    rt::operator_new(size) as *mut __hash_node_1b5b
}

#[inline]
pub unsafe fn __libcpp_allocate_aa18(__n: __element_count, __align: usize) -> *mut __hash_node_55d5 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_55d5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_55d5;
    }
    rt::operator_new(size) as *mut __hash_node_55d5
}

#[inline]
pub unsafe fn __libcpp_allocate_3ddc(__n: __element_count, __align: usize) -> *mut __hash_node_d457 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d457>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d457;
    }
    rt::operator_new(size) as *mut __hash_node_d457
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_02ac___element_count_usize_35_202ac(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_3fde {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3fde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_3fde;
    }
    rt::operator_new(size) as *mut __hash_node_3fde
}

#[inline]
pub unsafe fn __libcpp_allocate_d544(__n: __element_count, __align: usize) -> *mut __hash_node_63ff {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_63ff>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_63ff;
    }
    rt::operator_new(size) as *mut __hash_node_63ff
}

#[inline]
pub unsafe fn __libcpp_allocate_fcf2(__n: __element_count, __align: usize) -> *mut __hash_node_ebb4 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ebb4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_ebb4;
    }
    rt::operator_new(size) as *mut __hash_node_ebb4
}

#[inline]
pub unsafe fn __libcpp_allocate_8957(__n: __element_count, __align: usize) -> *mut __hash_node_3bf9 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3bf9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_3bf9;
    }
    rt::operator_new(size) as *mut __hash_node_3bf9
}

#[inline]
pub unsafe fn __libcpp_allocate_4a49(__n: __element_count, __align: usize) -> *mut __hash_node_013d {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_013d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_013d;
    }
    rt::operator_new(size) as *mut __hash_node_013d
}

#[inline]
pub unsafe fn __libcpp_allocate_3145(__n: __element_count, __align: usize) -> *mut __hash_node_6e32 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6e32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_6e32;
    }
    rt::operator_new(size) as *mut __hash_node_6e32
}

#[inline]
pub unsafe fn __libcpp_allocate_6821(__n: __element_count, __align: usize) -> *mut __hash_node_0605 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0605>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0605;
    }
    rt::operator_new(size) as *mut __hash_node_0605
}

#[inline]
pub unsafe fn __libcpp_allocate_8108(__n: __element_count, __align: usize) -> *mut __hash_node_4798 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4798>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4798;
    }
    rt::operator_new(size) as *mut __hash_node_4798
}

#[inline]
pub unsafe fn __libcpp_allocate_639d(__n: __element_count, __align: usize) -> *mut __hash_node_1d02 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1d02>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_1d02;
    }
    rt::operator_new(size) as *mut __hash_node_1d02
}

#[inline]
pub unsafe fn __libcpp_allocate_9018(__n: __element_count, __align: usize) -> *mut __hash_node_105c {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_105c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_105c;
    }
    rt::operator_new(size) as *mut __hash_node_105c
}

#[inline]
pub unsafe fn __libcpp_allocate_1608(__n: __element_count, __align: usize) -> *mut __hash_node_0ddd {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0ddd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0ddd;
    }
    rt::operator_new(size) as *mut __hash_node_0ddd
}

#[inline]
pub unsafe fn __libcpp_allocate_8009(__n: __element_count, __align: usize) -> *mut __hash_node_de26 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_de26>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_de26;
    }
    rt::operator_new(size) as *mut __hash_node_de26
}

#[inline]
pub unsafe fn __libcpp_allocate_9f02(__n: __element_count, __align: usize) -> *mut __hash_node_be0e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_be0e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_be0e;
    }
    rt::operator_new(size) as *mut __hash_node_be0e
}

#[inline]
pub unsafe fn __libcpp_allocate_54c7(__n: __element_count, __align: usize) -> *mut __hash_node_031a {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_031a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_031a;
    }
    rt::operator_new(size) as *mut __hash_node_031a
}

#[inline]
pub unsafe fn __libcpp_allocate_8742(__n: __element_count, __align: usize) -> *mut __hash_node_bd3e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bd3e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_bd3e;
    }
    rt::operator_new(size) as *mut __hash_node_bd3e
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_02ac___element_count_usize_35_802ac(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_057e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_057e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_057e;
    }
    rt::operator_new(size) as *mut __hash_node_057e
}

#[inline]
pub unsafe fn __libcpp_allocate_c0b6(__n: __element_count, __align: usize) -> *mut __hash_node_5af7 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5af7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5af7;
    }
    rt::operator_new(size) as *mut __hash_node_5af7
}

#[inline]
pub unsafe fn __libcpp_allocate_a9b1(__n: __element_count, __align: usize) -> *mut __hash_node_2387 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2387>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2387;
    }
    rt::operator_new(size) as *mut __hash_node_2387
}

#[inline]
pub unsafe fn __libcpp_allocate_ba3f(__n: __element_count, __align: usize) -> *mut __hash_node_c5af {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c5af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_c5af;
    }
    rt::operator_new(size) as *mut __hash_node_c5af
}

#[inline]
pub unsafe fn __libcpp_allocate_bf77(__n: __element_count, __align: usize) -> *mut __hash_node_9a30 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9a30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9a30;
    }
    rt::operator_new(size) as *mut __hash_node_9a30
}

#[inline]
pub unsafe fn __libcpp_allocate_4368(__n: __element_count, __align: usize) -> *mut __hash_node_65cb {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_65cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_65cb;
    }
    rt::operator_new(size) as *mut __hash_node_65cb
}

#[inline]
pub unsafe fn __libcpp_allocate_1454(__n: __element_count, __align: usize) -> *mut __hash_node_911d {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_911d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_911d;
    }
    rt::operator_new(size) as *mut __hash_node_911d
}

#[inline]
pub unsafe fn __libcpp_allocate_5a81(__n: __element_count, __align: usize) -> *mut __hash_node_4b0f {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4b0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4b0f;
    }
    rt::operator_new(size) as *mut __hash_node_4b0f
}

#[inline]
pub unsafe fn __libcpp_allocate_6813(__n: __element_count, __align: usize) -> *mut __hash_node_af08 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_af08>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_af08;
    }
    rt::operator_new(size) as *mut __hash_node_af08
}

#[inline]
pub unsafe fn __libcpp_allocate_9316(__n: __element_count, __align: usize) -> *mut __hash_node_1443 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1443>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_1443;
    }
    rt::operator_new(size) as *mut __hash_node_1443
}

#[inline]
pub unsafe fn __libcpp_allocate_d37a(__n: __element_count, __align: usize) -> *mut __hash_node_f2e5 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f2e5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_f2e5;
    }
    rt::operator_new(size) as *mut __hash_node_f2e5
}

#[inline]
pub unsafe fn __libcpp_allocate_b2bc(__n: __element_count, __align: usize) -> *mut __hash_node_67c9 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_67c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_67c9;
    }
    rt::operator_new(size) as *mut __hash_node_67c9
}

#[inline]
pub unsafe fn __libcpp_allocate_c644(__n: __element_count, __align: usize) -> *mut __hash_node_9117 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9117>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9117;
    }
    rt::operator_new(size) as *mut __hash_node_9117
}

#[inline]
pub unsafe fn __libcpp_allocate_e5fb(__n: __element_count, __align: usize) -> *mut __hash_node_7c43 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7c43>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_7c43;
    }
    rt::operator_new(size) as *mut __hash_node_7c43
}

#[inline]
pub unsafe fn __libcpp_allocate_4447(__n: __element_count, __align: usize) -> *mut __hash_node_4a94 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4a94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4a94;
    }
    rt::operator_new(size) as *mut __hash_node_4a94
}

#[inline]
pub unsafe fn __libcpp_allocate_2c35(__n: __element_count, __align: usize) -> *mut __hash_node_f523 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f523>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_f523;
    }
    rt::operator_new(size) as *mut __hash_node_f523
}

#[inline]
pub unsafe fn __libcpp_allocate_f02c(__n: __element_count, __align: usize) -> *mut __hash_node_92b2 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_92b2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_92b2;
    }
    rt::operator_new(size) as *mut __hash_node_92b2
}

#[inline]
pub unsafe fn __libcpp_allocate_2d4c(__n: __element_count, __align: usize) -> *mut __hash_node_d9d0 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d9d0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d9d0;
    }
    rt::operator_new(size) as *mut __hash_node_d9d0
}

#[inline]
pub unsafe fn __libcpp_allocate_0709(__n: __element_count, __align: usize) -> *mut __hash_node_51ec {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_51ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_51ec;
    }
    rt::operator_new(size) as *mut __hash_node_51ec
}

#[inline]
pub unsafe fn __libcpp_allocate_17e0(__n: __element_count, __align: usize) -> *mut __hash_node_d24d {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d24d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d24d;
    }
    rt::operator_new(size) as *mut __hash_node_d24d
}

#[inline]
pub unsafe fn __libcpp_allocate_dcb7(__n: __element_count, __align: usize) -> *mut __hash_node_b5c9 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b5c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b5c9;
    }
    rt::operator_new(size) as *mut __hash_node_b5c9
}

#[inline]
pub unsafe fn __libcpp_allocate_f9bb(__n: __element_count, __align: usize) -> *mut __hash_node_4213 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4213>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_4213;
    }
    rt::operator_new(size) as *mut __hash_node_4213
}

#[inline]
pub unsafe fn __libcpp_allocate_0c09(__n: __element_count, __align: usize) -> *mut __hash_node_29fa {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_29fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_29fa;
    }
    rt::operator_new(size) as *mut __hash_node_29fa
}

#[inline]
pub unsafe fn __libcpp_allocate_d951(__n: __element_count, __align: usize) -> *mut __hash_node_ab28 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ab28>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_ab28;
    }
    rt::operator_new(size) as *mut __hash_node_ab28
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_string_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_string_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_u32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_u32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_u32_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_u32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_a20e(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_TraceStateObserver_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_TraceStateObserver_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_TraceStateObserver_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_TraceStateObserver_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_17ec(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_AllocationObserver_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_AllocationObserver_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_AllocationObserver_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_AllocationObserver_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_Builtin_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Builtin_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Builtin_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Builtin_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Builtin_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_b448(__n: __element_count, __align: usize) -> *mut __hash_node_CodeEntry_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CodeEntry_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_CodeEntry_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_CodeEntry_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_4bbd(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Handle_HeapObject_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Handle_HeapObject_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Handle_HeapObject_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Handle_HeapObject_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_Isolate_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Isolate_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Isolate_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Isolate_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Isolate_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_0175(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Tagged_HeapObject_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Tagged_HeapObject_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Tagged_HeapObject_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Tagged_HeapObject_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_fb7b(__n: __element_count, __align: usize) -> *mut __hash_node_Tagged_Object_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Tagged_Object_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Tagged_Object_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Tagged_Object_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_Node_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Node_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Node_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Node_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_61f5(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_NativeModule_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_NativeModule_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_NativeModule_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_NativeModule_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_8793(__n: __element_count, __align: usize) -> *mut __hash_node_CanonicalGroup_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalGroup_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_CanonicalGroup_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_CanonicalGroup_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_7be6(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_CanonicalSingletonGroup_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalSingletonGroup_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_CanonicalSingletonGroup_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_CanonicalSingletonGroup_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_3ee0(__n: __element_count, __align: usize) -> *mut __hash_node_WasmCode_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_WasmCode_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_WasmCode_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_WasmCode_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_WeakPtr_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_WeakPtr_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_WeakPtr_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_WeakPtr_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_WeakPtr_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_String16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_String16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_String16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_String16_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_String16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_void_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_void_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_void_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_void_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_void_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_f751(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_3f41 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f41>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_3f41;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_3f41
}

#[inline]
pub unsafe fn __libcpp_allocate_bbe8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e0f6 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e0f6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e0f6;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e0f6
}

#[inline]
pub unsafe fn __libcpp_allocate_f134(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_949c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_949c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_949c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_949c
}

#[inline]
pub unsafe fn __libcpp_allocate_96d3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_86ab {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_86ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_86ab;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_86ab
}

#[inline]
pub unsafe fn __libcpp_allocate_28a1(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ab82 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ab82>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ab82;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ab82
}

#[inline]
pub unsafe fn __libcpp_allocate_4cf9(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_5ad8(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_i32_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_a01d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_72bd {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_72bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_72bd;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_72bd
}

#[inline]
pub unsafe fn __libcpp_allocate_a3dd(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_afbc {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_afbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_afbc;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_afbc
}

#[inline]
pub unsafe fn __libcpp_allocate_f5a9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_736b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_736b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_736b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_736b
}

#[inline]
pub unsafe fn __libcpp_allocate_8974(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_621a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_621a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_621a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_621a
}

#[inline]
pub unsafe fn __libcpp_allocate_7d33(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4a4c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4a4c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4a4c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4a4c
}

#[inline]
pub unsafe fn __libcpp_allocate_46bb(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_274b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_274b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_274b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_274b
}

#[inline]
pub unsafe fn __libcpp_allocate_930d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_2d7e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_2d7e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_2d7e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_2d7e
}

#[inline]
pub unsafe fn __libcpp_allocate_e1cd(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_347d {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_347d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_347d;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_347d
}

#[inline]
pub unsafe fn __libcpp_allocate_0e87(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ce3c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ce3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ce3c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ce3c
}

#[inline]
pub unsafe fn __libcpp_allocate_673c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_39ca {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_39ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_39ca;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_39ca
}

#[inline]
pub unsafe fn __libcpp_allocate_87eb(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d7aa {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d7aa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d7aa;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d7aa
}

#[inline]
pub unsafe fn __libcpp_allocate_f063(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_49ad {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_49ad>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_49ad;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_49ad
}

#[inline]
pub unsafe fn __libcpp_allocate_8ef4(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1f8b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1f8b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1f8b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1f8b
}

#[inline]
pub unsafe fn __libcpp_allocate_4e62(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c2fb {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c2fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c2fb;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c2fb
}

#[inline]
pub unsafe fn __libcpp_allocate_35d3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8a6b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8a6b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8a6b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8a6b
}

#[inline]
pub unsafe fn __libcpp_allocate_19e5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4466 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4466>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4466;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4466
}

#[inline]
pub unsafe fn __libcpp_allocate_a224(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_576a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_576a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_576a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_576a
}

#[inline]
pub unsafe fn __libcpp_allocate_bb8d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_edbe {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_edbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_edbe;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_edbe
}

#[inline]
pub unsafe fn __libcpp_allocate_45e7(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_3395 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3395>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_3395;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_3395
}

#[inline]
pub unsafe fn __libcpp_allocate_4823(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e8f9 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e8f9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e8f9;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e8f9
}

#[inline]
pub unsafe fn __libcpp_allocate_5773(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4b55 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4b55>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4b55;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4b55
}

#[inline]
pub unsafe fn __libcpp_allocate_f30a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8ca3 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8ca3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8ca3;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8ca3
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_700d___element_count_usize_35_2700d(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base_197b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_197b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_197b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_197b
}

#[inline]
pub unsafe fn __libcpp_allocate_1c3e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8610 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8610>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8610;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8610
}

#[inline]
pub unsafe fn __libcpp_allocate_b98e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7ca1 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7ca1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7ca1;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7ca1
}

#[inline]
pub unsafe fn __libcpp_allocate_fcca(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a64b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a64b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a64b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a64b
}

#[inline]
pub unsafe fn __libcpp_allocate_4f9e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d668 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d668>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d668;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d668
}

#[inline]
pub unsafe fn __libcpp_allocate_2ef2(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b968 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b968>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b968;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b968
}

#[inline]
pub unsafe fn __libcpp_allocate_b9a8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c47a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c47a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c47a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c47a
}

#[inline]
pub unsafe fn __libcpp_allocate_5460(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_90ec {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_90ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_90ec;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_90ec
}

#[inline]
pub unsafe fn __libcpp_allocate_86e3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4850 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4850>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4850;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4850
}

#[inline]
pub unsafe fn __libcpp_allocate_b149(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7ba7 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7ba7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7ba7;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7ba7
}

#[inline]
pub unsafe fn __libcpp_allocate_13ed(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e959 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e959>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e959;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e959
}

#[inline]
pub unsafe fn __libcpp_allocate_6872(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d268 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d268>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d268;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d268
}

#[inline]
pub unsafe fn __libcpp_allocate_44bd(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7968 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7968>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7968;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7968
}

#[inline]
pub unsafe fn __libcpp_allocate_b8df(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_fafc {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fafc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_fafc;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_fafc
}

#[inline]
pub unsafe fn __libcpp_allocate_e2ad(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_075a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_075a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_075a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_075a
}

#[inline]
pub unsafe fn __libcpp_allocate_e284(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0a34 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0a34>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0a34;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0a34
}

#[inline]
pub unsafe fn __libcpp_allocate_6be8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ecac {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ecac>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ecac;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ecac
}

#[inline]
pub unsafe fn __libcpp_allocate_dd0f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c8c2 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c8c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c8c2;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c8c2
}

#[inline]
pub unsafe fn __libcpp_allocate_77fb(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_3bbe {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3bbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_3bbe;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_3bbe
}

#[inline]
pub unsafe fn __libcpp_allocate_345b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_fc49 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fc49>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_fc49;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_fc49
}

#[inline]
pub unsafe fn __libcpp_allocate_ef60(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9739 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9739>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9739;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9739
}

#[inline]
pub unsafe fn __libcpp_allocate_2eee(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1586 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1586>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1586;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1586
}

#[inline]
pub unsafe fn __libcpp_allocate_e09c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_6f96 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6f96>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_6f96;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_6f96
}

#[inline]
pub unsafe fn __libcpp_allocate_a6db(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0370 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0370>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0370;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0370
}

#[inline]
pub unsafe fn __libcpp_allocate_2630(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_bd74 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bd74>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_bd74;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_bd74
}

#[inline]
pub unsafe fn __libcpp_allocate_bba9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5e1b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e1b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5e1b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5e1b
}

#[inline]
pub unsafe fn __libcpp_allocate_e6be(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4bd9 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4bd9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4bd9;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4bd9
}

#[inline]
pub unsafe fn __libcpp_allocate_139d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e528 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e528>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e528;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e528
}

#[inline]
pub unsafe fn __libcpp_allocate_1261(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8385 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8385>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8385;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8385
}

#[inline]
pub unsafe fn __libcpp_allocate_4c7b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7b51 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7b51>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7b51;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7b51
}

#[inline]
pub unsafe fn __libcpp_allocate_2b24(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c782 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c782>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c782;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c782
}

#[inline]
pub unsafe fn __libcpp_allocate_8565(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0df2 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0df2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0df2;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0df2
}

#[inline]
pub unsafe fn __libcpp_allocate_b611(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b21d {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b21d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b21d;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b21d
}

#[inline]
pub unsafe fn __libcpp_allocate_aeef(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_3f67 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f67>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_3f67;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_3f67
}

#[inline]
pub unsafe fn __libcpp_allocate_fe3e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a917 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a917>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a917;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a917
}

#[inline]
pub unsafe fn __libcpp_allocate_3969(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1928 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1928>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1928;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1928
}

#[inline]
pub unsafe fn __libcpp_allocate_ac7a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_566a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_566a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_566a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_566a
}

#[inline]
pub unsafe fn __libcpp_allocate_66f5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_187c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_187c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_187c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_187c
}

#[inline]
pub unsafe fn __libcpp_allocate_7f2d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_cd1f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_cd1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_cd1f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_cd1f
}

#[inline]
pub unsafe fn __libcpp_allocate_a465(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e199 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e199>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e199;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e199
}

#[inline]
pub unsafe fn __libcpp_allocate_945b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9d25 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9d25>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9d25;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9d25
}

#[inline]
pub unsafe fn __libcpp_allocate_4153(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_575d {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_575d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_575d;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_575d
}

#[inline]
pub unsafe fn __libcpp_allocate_e5e6(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_fade {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fade>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_fade;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_fade
}

#[inline]
pub unsafe fn __libcpp_allocate_ec71(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a3bc {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a3bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a3bc;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a3bc
}

#[inline]
pub unsafe fn __libcpp_allocate_67a6(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4fd1 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4fd1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4fd1;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4fd1
}

#[inline]
pub unsafe fn __libcpp_allocate_cec6(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9e93 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9e93>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9e93;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9e93
}

#[inline]
pub unsafe fn __libcpp_allocate_095a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e1ce {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e1ce>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e1ce;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e1ce
}

#[inline]
pub unsafe fn __libcpp_allocate_1de9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8a54 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8a54>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8a54;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8a54
}

#[inline]
pub unsafe fn __libcpp_allocate_c4fd(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_f02a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f02a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_f02a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_f02a
}

#[inline]
pub unsafe fn __libcpp_allocate_afef(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ef42 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ef42>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ef42;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ef42
}

#[inline]
pub unsafe fn __libcpp_allocate_5a3f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b5af {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b5af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b5af;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b5af
}

#[inline]
pub unsafe fn __libcpp_allocate_f0e1(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_812e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_812e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_812e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_812e
}

#[inline]
pub unsafe fn __libcpp_allocate_dfe5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_751e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_751e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_751e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_751e
}

#[inline]
pub unsafe fn __libcpp_allocate_4fdb(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_12ee {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_12ee>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_12ee;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_12ee
}

#[inline]
pub unsafe fn __libcpp_allocate_63ff(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9eba {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9eba>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9eba;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9eba
}

#[inline]
pub unsafe fn __libcpp_allocate_a530(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d106 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d106>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d106;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d106
}

#[inline]
pub unsafe fn __libcpp_allocate_6d10(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9697 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9697>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9697;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9697
}

#[inline]
pub unsafe fn __libcpp_allocate_6b88(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ddde {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ddde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ddde;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ddde
}

#[inline]
pub unsafe fn __libcpp_allocate_cef5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b089 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b089>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b089;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b089
}

#[inline]
pub unsafe fn __libcpp_allocate_24e3(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __Cr___hash_node_base_a514_5a514 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr___hash_node_base_a514_5a514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __Cr___hash_node_base_a514_5a514;
    }
    rt::operator_new(size) as *mut *mut __Cr___hash_node_base_a514_5a514
}

#[inline]
pub unsafe fn __libcpp_allocate_cb49(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ed8e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ed8e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ed8e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ed8e
}

#[inline]
pub unsafe fn __libcpp_allocate_ab41(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7111 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7111>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7111;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7111
}

#[inline]
pub unsafe fn __libcpp_allocate_b5eb(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_be2e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_be2e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_be2e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_be2e
}

#[inline]
pub unsafe fn __libcpp_allocate_6c50(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d2f5 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d2f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d2f5;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d2f5
}

#[inline]
pub unsafe fn __libcpp_allocate_03ae(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_215a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_215a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_215a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_215a
}

#[inline]
pub unsafe fn __libcpp_allocate_ed98(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0443 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0443>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0443;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0443
}

#[inline]
pub unsafe fn __libcpp_allocate_750d(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4fdb {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4fdb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4fdb;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4fdb
}

#[inline]
pub unsafe fn __libcpp_allocate_3307(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_eb0c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_eb0c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_eb0c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_eb0c
}

#[inline]
pub unsafe fn __libcpp_allocate_d9a7(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ad8e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ad8e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ad8e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ad8e
}

#[inline]
pub unsafe fn __libcpp_allocate_3224(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_6428 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6428>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_6428;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_6428
}

#[inline]
pub unsafe fn __libcpp_allocate_3378(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5c7a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5c7a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5c7a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5c7a
}

#[inline]
pub unsafe fn __libcpp_allocate_0e35(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e612 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e612>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e612;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e612
}

#[inline]
pub unsafe fn __libcpp_allocate_c646(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_44e6 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_44e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_44e6;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_44e6
}

#[inline]
pub unsafe fn __libcpp_allocate_2f76(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_46a5 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_46a5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_46a5;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_46a5
}

#[inline]
pub unsafe fn __libcpp_allocate_ed77(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e37f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e37f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e37f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e37f
}

#[inline]
pub unsafe fn __libcpp_allocate_739b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_bc70 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bc70>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_bc70;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_bc70
}

#[inline]
pub unsafe fn __libcpp_allocate_aea4(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a2c4 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a2c4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a2c4;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a2c4
}

#[inline]
pub unsafe fn __libcpp_allocate_d8f3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_279e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_279e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_279e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_279e
}

#[inline]
pub unsafe fn __libcpp_allocate_049a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_fb85 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fb85>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_fb85;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_fb85
}

#[inline]
pub unsafe fn __libcpp_allocate_cf78(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __Cr___hash_node_base_a514_fa514 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr___hash_node_base_a514_fa514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __Cr___hash_node_base_a514_fa514;
    }
    rt::operator_new(size) as *mut *mut __Cr___hash_node_base_a514_fa514
}

#[inline]
pub unsafe fn __libcpp_allocate_863c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_03cf {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_03cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_03cf;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_03cf
}

#[inline]
pub unsafe fn __libcpp_allocate_c68e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a809 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a809>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a809;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a809
}

#[inline]
pub unsafe fn __libcpp_allocate_bf2c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_de23 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_de23>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_de23;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_de23
}

#[inline]
pub unsafe fn __libcpp_allocate_5d9e(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_b1e0(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_u32_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_97c3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_f4a0 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f4a0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_f4a0;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_f4a0
}

#[inline]
pub unsafe fn __libcpp_allocate_9f36(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b790 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b790>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b790;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b790
}

#[inline]
pub unsafe fn __libcpp_allocate_b2ea(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_Builtin_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_f6bd(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_336e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_336e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_336e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_336e
}

#[inline]
pub unsafe fn __libcpp_allocate_5f64(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_28e0 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_28e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_28e0;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_28e0
}

#[inline]
pub unsafe fn __libcpp_allocate_392c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_bf86 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bf86>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_bf86;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_bf86
}

#[inline]
pub unsafe fn __libcpp_allocate_ff80(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4a58 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4a58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4a58;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4a58
}

#[inline]
pub unsafe fn __libcpp_allocate_eb47(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_222c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_222c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_222c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_222c
}

#[inline]
pub unsafe fn __libcpp_allocate_518b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4974 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4974>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4974;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4974
}

#[inline]
pub unsafe fn __libcpp_allocate_ba29(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_91b8 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_91b8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_91b8;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_91b8
}

#[inline]
pub unsafe fn __libcpp_allocate_a0c9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_50f7 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_50f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_50f7;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_50f7
}

#[inline]
pub unsafe fn __libcpp_allocate_efe9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ce89 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ce89>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ce89;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ce89
}

#[inline]
pub unsafe fn __libcpp_allocate_48ff(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c0bd {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c0bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c0bd;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c0bd
}

#[inline]
pub unsafe fn __libcpp_allocate_6148(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4589 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4589>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4589;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4589
}

#[inline]
pub unsafe fn __libcpp_allocate_c520(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c07d {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c07d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c07d;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c07d
}

#[inline]
pub unsafe fn __libcpp_allocate_f56f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5dc5 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5dc5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5dc5;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5dc5
}

#[inline]
pub unsafe fn __libcpp_allocate_3334(__n: __element_count, __align: usize) -> *mut __list_node_d1f4 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_d1f4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_d1f4;
    }
    rt::operator_new(size) as *mut __list_node_d1f4
}

#[inline]
pub unsafe fn __libcpp_allocate_ef24(__n: __element_count, __align: usize) -> *mut __list_node_2e71 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_2e71>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_2e71;
    }
    rt::operator_new(size) as *mut __list_node_2e71
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_Request_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_Request_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_Request_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_Request_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_Request_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_5220(__n: __element_count, __align: usize) -> *mut __list_node_EntryBuilder_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_EntryBuilder_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_EntryBuilder_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_EntryBuilder_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_d297(__n: __element_count, __align: usize) -> *mut __map_const_iterator_c9b9 {
    let size: usize = __n.wrapping_mul(size_of::<__map_const_iterator_c9b9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __map_const_iterator_c9b9;
    }
    rt::operator_new(size) as *mut __map_const_iterator_c9b9
}

#[inline]
pub unsafe fn __libcpp_allocate_1576(__n: __element_count, __align: usize) -> *mut __map_const_iterator_2e1c {
    let size: usize = __n.wrapping_mul(size_of::<__map_const_iterator_2e1c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __map_const_iterator_2e1c;
    }
    rt::operator_new(size) as *mut __map_const_iterator_2e1c
}

#[inline]
pub unsafe fn __libcpp_allocate_2b3a(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_bool_allocator_bool {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_bool_allocator_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_bool_allocator_bool;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_bool_allocator_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_c594(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_dbc6 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_dbc6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_dbc6;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_dbc6
}

#[inline]
pub unsafe fn __libcpp_allocate_2c97(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_d581 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_d581>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_d581;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_d581
}

#[inline]
pub unsafe fn __libcpp_allocate_b959(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_string_allocator_string {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_string_allocator_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_string_allocator_string;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_string_allocator_string
}

#[inline]
pub unsafe fn __libcpp_allocate_b87b(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_u8_allocator_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_bf44(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_ad4f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_vector_Chunk_ad4f;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_vector_Chunk_ad4f
}

#[inline]
pub unsafe fn __libcpp_allocate_92a0(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_26cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_vector_Chunk_26cb;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_vector_Chunk_26cb
}

#[inline]
pub unsafe fn __libcpp_allocate_b20c(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_fc5d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_vector_Chunk_fc5d;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_vector_Chunk_fc5d
}

#[inline]
pub unsafe fn __libcpp_allocate_aa5a(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_bdc7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_vector_Chunk_bdc7;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_vector_Chunk_bdc7
}

#[inline]
pub unsafe fn __libcpp_allocate_c7c5(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Global_Value_b758 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Global_Value_b758>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Global_Value_b758;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Global_Value_b758
}

#[inline]
pub unsafe fn __libcpp_allocate_dac9(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Resolver_allocator_Resolver;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Resolver_allocator_Resolver
}

#[inline]
pub unsafe fn __libcpp_allocate_6ca2(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_WasmStreaming_68c6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_WasmStreaming_68c6;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_WasmStreaming_68c6
}

#[inline]
pub unsafe fn __libcpp_allocate_0ed3(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_19cc {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_19cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_19cc;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_19cc
}

#[inline]
pub unsafe fn __libcpp_allocate_5646(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_8159 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8159>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_8159;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_8159
}

#[inline]
pub unsafe fn __libcpp_allocate_07dc(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_c0e1 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_c0e1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_c0e1;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_c0e1
}

#[inline]
pub unsafe fn __libcpp_allocate_a205(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_35ca {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_35ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_35ca;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_35ca
}

#[inline]
pub unsafe fn __libcpp_allocate_2a26(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_8f17 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8f17>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_8f17;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_8f17
}

#[inline]
pub unsafe fn __libcpp_allocate_ac91(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_00d4 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_00d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_00d4;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_00d4
}

#[inline]
pub unsafe fn __libcpp_allocate_9381(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Counters_allocator_Counters>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Counters_allocator_Counters;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Counters_allocator_Counters
}

#[inline]
pub unsafe fn __libcpp_allocate_7f4b(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_05e3 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_05e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_05e3;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_05e3
}

#[inline]
pub unsafe fn __libcpp_allocate_336d(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_0df9 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_0df9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_0df9;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_0df9
}

#[inline]
pub unsafe fn __libcpp_allocate_745e(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_52b4 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_52b4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_52b4;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_52b4
}

#[inline]
pub unsafe fn __libcpp_allocate_5b3d(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_3dd8 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_3dd8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_3dd8;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_3dd8
}

#[inline]
pub unsafe fn __libcpp_allocate_8db8(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper
}

#[inline]
pub unsafe fn __libcpp_allocate_0b30(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Recorder_allocator_Recorder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Recorder_allocator_Recorder;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Recorder_allocator_Recorder
}

#[inline]
pub unsafe fn __libcpp_allocate_58e5(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_3784 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_3784>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_3784;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_3784
}

#[inline]
pub unsafe fn __libcpp_allocate_7610(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_SectionBuffer_f433>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_SectionBuffer_f433;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_SectionBuffer_f433
}

#[inline]
pub unsafe fn __libcpp_allocate_14a3(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_WasmModule_allocator_WasmModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule
}

#[inline]
pub unsafe fn __libcpp_allocate_b4bf(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_65ea {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_65ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_65ea;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_65ea
}

#[inline]
pub unsafe fn __libcpp_allocate_f916(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_9d0a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9d0a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_9d0a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_9d0a
}

#[inline]
pub unsafe fn __libcpp_allocate_c71f(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_ecb4 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ecb4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_ecb4;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_ecb4
}

#[inline]
pub unsafe fn __libcpp_allocate_4c3f(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DefaultJobState_f6ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_DefaultJobState_f6ca;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_DefaultJobState_f6ca
}

#[inline]
pub unsafe fn __libcpp_allocate_7e56(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_2614 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_2614>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_2614;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_2614
}

#[inline]
pub unsafe fn __libcpp_allocate_c31e(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_InjectedScript_02af {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_InjectedScript_02af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_InjectedScript_02af;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_InjectedScript_02af
}

#[inline]
pub unsafe fn __libcpp_allocate_c0f3(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_StackFrame_allocator_StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame
}

#[inline]
pub unsafe fn __libcpp_allocate_e61e(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_6989 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_6989>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_6989;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_6989
}

#[inline]
pub unsafe fn __libcpp_allocate_aef0(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_AsyncCallbacks_4194>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_AsyncCallbacks_4194;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_AsyncCallbacks_4194
}

#[inline]
pub unsafe fn __libcpp_allocate___state_i8_ptr(__n: __element_count, __align: usize) -> *mut *mut __state_i8 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __state_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __state_i8;
    }
    rt::operator_new(size) as *mut *mut __state_i8
}

#[inline]
pub unsafe fn __libcpp_allocate___state_i8(__n: __element_count, __align: usize) -> *mut __state_i8 {
    let size: usize = __n.wrapping_mul(size_of::<__state_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __state_i8;
    }
    rt::operator_new(size) as *mut __state_i8
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_u16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_u16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_u16_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_u16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e85f(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_MemoryChunk_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_const_MemoryChunk_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_const_MemoryChunk_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_c2c9(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_HeapObjectHeader_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_HeapObjectHeader_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_HeapObjectHeader_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_5378(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_WeakCallbackItem_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_WeakCallbackItem_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_WeakCallbackItem_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_WeakCallbackItem_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_i32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_0328(__n: __element_count, __align: usize) -> *mut __tree_node_1f21 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1f21>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1f21;
    }
    rt::operator_new(size) as *mut __tree_node_1f21
}

#[inline]
pub unsafe fn __libcpp_allocate_cde1(__n: __element_count, __align: usize) -> *mut __tree_node_8e2d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8e2d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8e2d;
    }
    rt::operator_new(size) as *mut __tree_node_8e2d
}

#[inline]
pub unsafe fn __libcpp_allocate_51cf(__n: __element_count, __align: usize) -> *mut __tree_node_b1f7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b1f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b1f7;
    }
    rt::operator_new(size) as *mut __tree_node_b1f7
}

#[inline]
pub unsafe fn __libcpp_allocate_664a(__n: __element_count, __align: usize) -> *mut __tree_node_a66a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a66a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_a66a;
    }
    rt::operator_new(size) as *mut __tree_node_a66a
}

#[inline]
pub unsafe fn __libcpp_allocate_f235(__n: __element_count, __align: usize) -> *mut __tree_node_d3eb {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d3eb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d3eb;
    }
    rt::operator_new(size) as *mut __tree_node_d3eb
}

#[inline]
pub unsafe fn __libcpp_allocate_ca55(__n: __element_count, __align: usize) -> *mut __tree_node_cc8f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_cc8f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_cc8f;
    }
    rt::operator_new(size) as *mut __tree_node_cc8f
}

#[inline]
pub unsafe fn __libcpp_allocate_4d5e(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_i32_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_i32_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_3e5e(__n: __element_count, __align: usize) -> *mut __tree_node_84b9 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_84b9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_84b9;
    }
    rt::operator_new(size) as *mut __tree_node_84b9
}

#[inline]
pub unsafe fn __libcpp_allocate_99cb(__n: __element_count, __align: usize) -> *mut __tree_node_11e7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_11e7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_11e7;
    }
    rt::operator_new(size) as *mut __tree_node_11e7
}

#[inline]
pub unsafe fn __libcpp_allocate_261d(__n: __element_count, __align: usize) -> *mut __tree_node_6134 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6134>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6134;
    }
    rt::operator_new(size) as *mut __tree_node_6134
}

#[inline]
pub unsafe fn __libcpp_allocate_0187(__n: __element_count, __align: usize) -> *mut __tree_node_f713 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f713>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f713;
    }
    rt::operator_new(size) as *mut __tree_node_f713
}

#[inline]
pub unsafe fn __libcpp_allocate_bbfa(__n: __element_count, __align: usize) -> *mut __tree_node_1ad7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1ad7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1ad7;
    }
    rt::operator_new(size) as *mut __tree_node_1ad7
}

#[inline]
pub unsafe fn __libcpp_allocate_6c68(__n: __element_count, __align: usize) -> *mut __tree_node_9c0f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9c0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_9c0f;
    }
    rt::operator_new(size) as *mut __tree_node_9c0f
}

#[inline]
pub unsafe fn __libcpp_allocate_c341(__n: __element_count, __align: usize) -> *mut __tree_node_05fb {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_05fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_05fb;
    }
    rt::operator_new(size) as *mut __tree_node_05fb
}

#[inline]
pub unsafe fn __libcpp_allocate_2923(__n: __element_count, __align: usize) -> *mut __tree_node_b17c {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b17c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b17c;
    }
    rt::operator_new(size) as *mut __tree_node_b17c
}

#[inline]
pub unsafe fn __libcpp_allocate_d232(__n: __element_count, __align: usize) -> *mut __tree_node_7b5e {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7b5e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_7b5e;
    }
    rt::operator_new(size) as *mut __tree_node_7b5e
}

#[inline]
pub unsafe fn __libcpp_allocate_6ade(__n: __element_count, __align: usize) -> *mut __tree_node_8aee {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8aee>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8aee;
    }
    rt::operator_new(size) as *mut __tree_node_8aee
}

#[inline]
pub unsafe fn __libcpp_allocate_bc16(__n: __element_count, __align: usize) -> *mut __tree_node_3008 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3008>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3008;
    }
    rt::operator_new(size) as *mut __tree_node_3008
}

#[inline]
pub unsafe fn __libcpp_allocate_d886(__n: __element_count, __align: usize) -> *mut __tree_node_b63b {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b63b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b63b;
    }
    rt::operator_new(size) as *mut __tree_node_b63b
}

#[inline]
pub unsafe fn __libcpp_allocate_52eb(__n: __element_count, __align: usize) -> *mut __tree_node_7f6d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7f6d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_7f6d;
    }
    rt::operator_new(size) as *mut __tree_node_7f6d
}

#[inline]
pub unsafe fn __libcpp_allocate_698a(__n: __element_count, __align: usize) -> *mut __tree_node_dafc {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dafc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_dafc;
    }
    rt::operator_new(size) as *mut __tree_node_dafc
}

#[inline]
pub unsafe fn __libcpp_allocate_4f5d(__n: __element_count, __align: usize) -> *mut __tree_node_efc7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_efc7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_efc7;
    }
    rt::operator_new(size) as *mut __tree_node_efc7
}

#[inline]
pub unsafe fn __libcpp_allocate_0957(__n: __element_count, __align: usize) -> *mut __tree_node_8f77 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8f77>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8f77;
    }
    rt::operator_new(size) as *mut __tree_node_8f77
}

#[inline]
pub unsafe fn __libcpp_allocate_0cae(__n: __element_count, __align: usize) -> *mut __tree_node_2ade {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2ade>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2ade;
    }
    rt::operator_new(size) as *mut __tree_node_2ade
}

#[inline]
pub unsafe fn __libcpp_allocate_4809(__n: __element_count, __align: usize) -> *mut __tree_node_8b9f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8b9f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8b9f;
    }
    rt::operator_new(size) as *mut __tree_node_8b9f
}

#[inline]
pub unsafe fn __libcpp_allocate_f72c(__n: __element_count, __align: usize) -> *mut __tree_node_a0cb {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a0cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_a0cb;
    }
    rt::operator_new(size) as *mut __tree_node_a0cb
}

#[inline]
pub unsafe fn __libcpp_allocate_070a(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u8_u8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_u8_u8_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_u8_u8_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e2ba(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_u32_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_u32_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e9b5(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_u32_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_u32_string_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_u32_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_de19(__n: __element_count, __align: usize) -> *mut __tree_node_0184 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0184>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0184;
    }
    rt::operator_new(size) as *mut __tree_node_0184
}

#[inline]
pub unsafe fn __libcpp_allocate_790a(__n: __element_count, __align: usize) -> *mut __tree_node_9f1a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9f1a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_9f1a;
    }
    rt::operator_new(size) as *mut __tree_node_9f1a
}

#[inline]
pub unsafe fn __libcpp_allocate_76bf(__n: __element_count, __align: usize) -> *mut __tree_node_0f1e {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0f1e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0f1e;
    }
    rt::operator_new(size) as *mut __tree_node_0f1e
}

#[inline]
pub unsafe fn __libcpp_allocate_7352(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_u32_u32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_u32_u32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_1822(__n: __element_count, __align: usize) -> *mut __tree_node_6a12 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6a12>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6a12;
    }
    rt::operator_new(size) as *mut __tree_node_6a12
}

#[inline]
pub unsafe fn __libcpp_allocate_0467(__n: __element_count, __align: usize) -> *mut __tree_node_fa79 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_fa79>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_fa79;
    }
    rt::operator_new(size) as *mut __tree_node_fa79
}

#[inline]
pub unsafe fn __libcpp_allocate_89c2(__n: __element_count, __align: usize) -> *mut __tree_node_e1ab {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e1ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e1ab;
    }
    rt::operator_new(size) as *mut __tree_node_e1ab
}

#[inline]
pub unsafe fn __libcpp_allocate_a58d(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_usize_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_usize_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_53e3(__n: __element_count, __align: usize) -> *mut __tree_node_9cf2 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9cf2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_9cf2;
    }
    rt::operator_new(size) as *mut __tree_node_9cf2
}

#[inline]
pub unsafe fn __libcpp_allocate_9c72(__n: __element_count, __align: usize) -> *mut __tree_node_43a7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_43a7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_43a7;
    }
    rt::operator_new(size) as *mut __tree_node_43a7
}

#[inline]
pub unsafe fn __libcpp_allocate_058d(__n: __element_count, __align: usize) -> *mut __tree_node_f73a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f73a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f73a;
    }
    rt::operator_new(size) as *mut __tree_node_f73a
}

#[inline]
pub unsafe fn __libcpp_allocate_f596(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_usize_u32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_usize_u32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_usize_u32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e650(__n: __element_count, __align: usize) -> *mut __tree_node_5714 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5714>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_5714;
    }
    rt::operator_new(size) as *mut __tree_node_5714
}

#[inline]
pub unsafe fn __libcpp_allocate_296d(__n: __element_count, __align: usize) -> *mut __tree_node_66eb {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_66eb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_66eb;
    }
    rt::operator_new(size) as *mut __tree_node_66eb
}

#[inline]
pub unsafe fn __libcpp_allocate_ef4b(__n: __element_count, __align: usize) -> *mut __tree_node_b2bc {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b2bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b2bc;
    }
    rt::operator_new(size) as *mut __tree_node_b2bc
}

#[inline]
pub unsafe fn __libcpp_allocate_4498(__n: __element_count, __align: usize) -> *mut __tree_node_c255 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c255>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c255;
    }
    rt::operator_new(size) as *mut __tree_node_c255
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_90d6___element_count_usize_35_290d6(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_77c2 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_77c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_77c2;
    }
    rt::operator_new(size) as *mut __tree_node_77c2
}

#[inline]
pub unsafe fn __libcpp_allocate_94f3(__n: __element_count, __align: usize) -> *mut __tree_node_81d7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_81d7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_81d7;
    }
    rt::operator_new(size) as *mut __tree_node_81d7
}

#[inline]
pub unsafe fn __libcpp_allocate_e92b(__n: __element_count, __align: usize) -> *mut __tree_node_adf4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_adf4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_adf4;
    }
    rt::operator_new(size) as *mut __tree_node_adf4
}

#[inline]
pub unsafe fn __libcpp_allocate_b8fd(__n: __element_count, __align: usize) -> *mut __tree_node_eb0c {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_eb0c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_eb0c;
    }
    rt::operator_new(size) as *mut __tree_node_eb0c
}

#[inline]
pub unsafe fn __libcpp_allocate_bee7(__n: __element_count, __align: usize) -> *mut __tree_node_651f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_651f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_651f;
    }
    rt::operator_new(size) as *mut __tree_node_651f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_700d___element_count_usize_35_5700d(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_73f1 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_73f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_73f1;
    }
    rt::operator_new(size) as *mut __tree_node_73f1
}

#[inline]
pub unsafe fn __libcpp_allocate_34d3(__n: __element_count, __align: usize) -> *mut __tree_node_3428 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3428>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3428;
    }
    rt::operator_new(size) as *mut __tree_node_3428
}

#[inline]
pub unsafe fn __libcpp_allocate_cf5c(__n: __element_count, __align: usize) -> *mut __tree_node_bd7b {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_bd7b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_bd7b;
    }
    rt::operator_new(size) as *mut __tree_node_bd7b
}

#[inline]
pub unsafe fn __libcpp_allocate_e3ea(__n: __element_count, __align: usize) -> *mut __tree_node_97bc {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_97bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_97bc;
    }
    rt::operator_new(size) as *mut __tree_node_97bc
}

#[inline]
pub unsafe fn __libcpp_allocate_40a9(__n: __element_count, __align: usize) -> *mut __tree_node_bc6c {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_bc6c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_bc6c;
    }
    rt::operator_new(size) as *mut __tree_node_bc6c
}

#[inline]
pub unsafe fn __libcpp_allocate_882e(__n: __element_count, __align: usize) -> *mut __tree_node_d314 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d314>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d314;
    }
    rt::operator_new(size) as *mut __tree_node_d314
}

#[inline]
pub unsafe fn __libcpp_allocate_4081(__n: __element_count, __align: usize) -> *mut __tree_node_e851 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e851>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e851;
    }
    rt::operator_new(size) as *mut __tree_node_e851
}

#[inline]
pub unsafe fn __libcpp_allocate_b48d(__n: __element_count, __align: usize) -> *mut __tree_node_b6a4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b6a4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b6a4;
    }
    rt::operator_new(size) as *mut __tree_node_b6a4
}

#[inline]
pub unsafe fn __libcpp_allocate_7a8f(__n: __element_count, __align: usize) -> *mut __tree_node_2b94 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2b94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2b94;
    }
    rt::operator_new(size) as *mut __tree_node_2b94
}

#[inline]
pub unsafe fn __libcpp_allocate_3e5d(__n: __element_count, __align: usize) -> *mut __tree_node_3e1f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3e1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3e1f;
    }
    rt::operator_new(size) as *mut __tree_node_3e1f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_90d6___element_count_usize_35_390d6(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_020e {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_020e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_020e;
    }
    rt::operator_new(size) as *mut __tree_node_020e
}

#[inline]
pub unsafe fn __libcpp_allocate_1ae9(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_shared_ptr_NativeModule_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_shared_ptr_NativeModule_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_shared_ptr_NativeModule_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_string_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_string_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_string_view_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_string_view_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_view_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_string_view_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_string_view_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_u32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_u32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_u32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_u32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_usize_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_usize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_usize_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_usize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e96a(__n: __element_count, __align: usize) -> *mut __tree_node_AddressRegion_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_AddressRegion_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_AddressRegion_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_AddressRegion_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Builtin_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Builtin_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Builtin_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Builtin_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Builtin_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_31f9(__n: __element_count, __align: usize) -> *mut __tree_node_ElementsKind_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ElementsKind_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_ElementsKind_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_ElementsKind_void_ptr
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_3604d(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_06d8a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___tree_node_Segment_void_ptr_06d8a;
    }
    rt::operator_new(size) as *mut __Cr___tree_node_Segment_void_ptr_06d8a
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_8f748(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_b157e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___tree_node_Segment_void_ptr_b157e;
    }
    rt::operator_new(size) as *mut __Cr___tree_node_Segment_void_ptr_b157e
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_0e9cc(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_9b7e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___tree_node_Segment_void_ptr_9b7e3;
    }
    rt::operator_new(size) as *mut __Cr___tree_node_Segment_void_ptr_9b7e3
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_71511(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_0e26b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___tree_node_Segment_void_ptr_0e26b;
    }
    rt::operator_new(size) as *mut __Cr___tree_node_Segment_void_ptr_0e26b
}

#[inline]
pub unsafe fn __libcpp_allocate_b496(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Tagged_AccessorPair_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Tagged_AccessorPair_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Tagged_AccessorPair_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_6c23(__n: __element_count, __align: usize) -> *mut __tree_node_Variable_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Variable_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Variable_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Variable_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Node_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Node_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Node_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Node_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_RpoNumber_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_RpoNumber_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_RpoNumber_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_RpoNumber_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_RpoNumber_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_b60c(__n: __element_count, __align: usize) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_BasicBlock_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_BasicBlock_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_BasicBlock_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_String16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_String16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_String16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_String16_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_String16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_void_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_void_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_void_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_void_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_void_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_csub_match(__n: __element_count, __align: usize) -> *mut csub_match {
    let size: usize = __n.wrapping_mul(size_of::<csub_match>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut csub_match;
    }
    rt::operator_new(size) as *mut csub_match
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i8_i8(__n: __element_count, __align: usize) -> *mut pair_i8_i8 {
    let size: usize = __n.wrapping_mul(size_of::<pair_i8_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i8_i8;
    }
    rt::operator_new(size) as *mut pair_i8_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_const_i8_ptr_i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_const_i8_ptr_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_i8_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_const_i8_ptr_i32;
    }
    rt::operator_new(size) as *mut pair_const_i8_ptr_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_40ed(__n: __element_count, __align: usize) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_PhiOp_ptr_const_OpIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_const_PhiOp_ptr_const_OpIndex;
    }
    rt::operator_new(size) as *mut pair_const_PhiOp_ptr_const_OpIndex
}

#[inline]
pub unsafe fn __libcpp_allocate_f505(__n: __element_count, __align: usize) -> *mut pair_const_void_ptr_const_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_void_ptr_const_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_const_void_ptr_const_void_ptr;
    }
    rt::operator_new(size) as *mut pair_const_void_ptr_const_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_i32(__n: __element_count, __align: usize) -> *mut pair_i32_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_i32;
    }
    rt::operator_new(size) as *mut pair_i32_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_usize(__n: __element_count, __align: usize) -> *mut pair_i32_usize {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_usize;
    }
    rt::operator_new(size) as *mut pair_i32_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_Label_ptr(__n: __element_count, __align: usize) -> *mut pair_i32_Label_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_Label_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_Label_ptr;
    }
    rt::operator_new(size) as *mut pair_i32_Label_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_ValueNode_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_i32_ValueNode_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_ValueNode_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_ValueNode_ptr;
    }
    rt::operator_new(size) as *mut pair_i32_ValueNode_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_String16(__n: __element_count, __align: usize) -> *mut pair_i32_String16 {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_String16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_String16;
    }
    rt::operator_new(size) as *mut pair_i32_String16
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_V8StackTraceId_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut pair_i32_V8StackTraceId {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_i32_V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut pair_i32_V8StackTraceId;
    }
    rt::operator_new(size) as *mut *mut pair_i32_V8StackTraceId
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_i32_V8StackTraceId(
    __n: __element_count,
    __align: usize,
) -> *mut pair_i32_V8StackTraceId {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_i32_V8StackTraceId;
    }
    rt::operator_new(size) as *mut pair_i32_V8StackTraceId
}

#[inline]
pub unsafe fn __libcpp_allocate_42db(__n: __element_count, __align: usize) -> *mut pair_9527 {
    let size: usize = __n.wrapping_mul(size_of::<pair_9527>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_9527;
    }
    rt::operator_new(size) as *mut pair_9527
}

#[inline]
pub unsafe fn __libcpp_allocate_9bad(__n: __element_count, __align: usize) -> *mut pair_shared_ptr_NativeModule_bool {
    let size: usize = __n.wrapping_mul(size_of::<pair_shared_ptr_NativeModule_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_shared_ptr_NativeModule_bool;
    }
    rt::operator_new(size) as *mut pair_shared_ptr_NativeModule_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_span_const_u8_span_const_u8(
    __n: __element_count,
    __align: usize,
) -> *mut pair_span_const_u8_span_const_u8 {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_span_const_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_span_const_u8_span_const_u8;
    }
    rt::operator_new(size) as *mut pair_span_const_u8_span_const_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_da59(__n: __element_count, __align: usize) -> *mut pair_span_const_u8_f2cd {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_f2cd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_span_const_u8_f2cd;
    }
    rt::operator_new(size) as *mut pair_span_const_u8_f2cd
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_7652d(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_5423f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_5423f;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_5423f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_68788(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_1a949>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_1a949;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_1a949
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_1c6c1(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_f376f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_f376f;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_f376f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_2b233(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_220ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_220ec;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_220ec
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_de8fb(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_1bc98>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_1bc98;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_1bc98
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_23e9a(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_span_const_u8_member_022b3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_span_const_u8_member_022b3;
    }
    rt::operator_new(size) as *mut __Cr_pair_span_const_u8_member_022b3
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_f64(__n: __element_count, __align: usize) -> *mut pair_string_f64 {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_f64;
    }
    rt::operator_new(size) as *mut pair_string_f64
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_string(__n: __element_count, __align: usize) -> *mut pair_string_string {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_string;
    }
    rt::operator_new(size) as *mut pair_string_string
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_u8(__n: __element_count, __align: usize) -> *mut pair_u32_u8 {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_u8;
    }
    rt::operator_new(size) as *mut pair_u32_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_u32(__n: __element_count, __align: usize) -> *mut pair_u32_u32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_u32;
    }
    rt::operator_new(size) as *mut pair_u32_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_CallTargetVector(
    __n: __element_count,
    __align: usize,
) -> *mut pair_u32_CallTargetVector {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_CallTargetVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_CallTargetVector;
    }
    rt::operator_new(size) as *mut pair_u32_CallTargetVector
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_23d7c(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_u32_UnresolvedForwardRef_55b09 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_u32_UnresolvedForwardRef_55b09>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_u32_UnresolvedForwardRef_55b09;
    }
    rt::operator_new(size) as *mut __Cr_pair_u32_UnresolvedForwardRef_55b09
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_51aeb(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_u32_UnresolvedForwardRef_a616e {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_u32_UnresolvedForwardRef_a616e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_u32_UnresolvedForwardRef_a616e;
    }
    rt::operator_new(size) as *mut __Cr_pair_u32_UnresolvedForwardRef_a616e
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_WellKnownImport(
    __n: __element_count,
    __align: usize,
) -> *mut pair_u32_WellKnownImport {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_WellKnownImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_WellKnownImport;
    }
    rt::operator_new(size) as *mut pair_u32_WellKnownImport
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_491a8(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_fn_void_ptr_0232b {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_0232b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_fn_void_ptr_0232b;
    }
    rt::operator_new(size) as *mut __Cr_pair_fn_void_ptr_0232b
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_const_i8_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_usize_const_i8_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_usize_const_i8_ptr;
    }
    rt::operator_new(size) as *mut pair_usize_const_i8_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_u32(__n: __element_count, __align: usize) -> *mut pair_usize_u32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_usize_u32;
    }
    rt::operator_new(size) as *mut pair_usize_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_usize_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut pair_usize_usize {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_usize_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut pair_usize_usize;
    }
    rt::operator_new(size) as *mut *mut pair_usize_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_usize(__n: __element_count, __align: usize) -> *mut pair_usize_usize {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_usize_usize;
    }
    rt::operator_new(size) as *mut pair_usize_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_NormalPage_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_usize_NormalPage_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_NormalPage_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_usize_NormalPage_ptr;
    }
    rt::operator_new(size) as *mut pair_usize_NormalPage_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Global_Context_const_i8_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Global_Context_const_i8_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_Global_Context_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Global_Context_const_i8_ptr;
    }
    rt::operator_new(size) as *mut pair_Global_Context_const_i8_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_JSDispatchHandle_u16(
    __n: __element_count,
    __align: usize,
) -> *mut pair_JSDispatchHandle_u16 {
    let size: usize = __n.wrapping_mul(size_of::<pair_JSDispatchHandle_u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_JSDispatchHandle_u16;
    }
    rt::operator_new(size) as *mut pair_JSDispatchHandle_u16
}

#[inline]
pub unsafe fn __libcpp_allocate_6761(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Node_ptr_PendingPhantomCallback {
    let size: usize = __n.wrapping_mul(size_of::<pair_Node_ptr_PendingPhantomCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Node_ptr_PendingPhantomCallback;
    }
    rt::operator_new(size) as *mut pair_Node_ptr_PendingPhantomCallback
}

#[inline]
pub unsafe fn __libcpp_allocate_3c70(__n: __element_count, __align: usize) -> *mut pair_41d9 {
    let size: usize = __n.wrapping_mul(size_of::<pair_41d9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_41d9;
    }
    rt::operator_new(size) as *mut pair_41d9
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Handle_Object_Handle_Object(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Handle_Object_Handle_Object {
    let size: usize = __n.wrapping_mul(size_of::<pair_Handle_Object_Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Handle_Object_Handle_Object;
    }
    rt::operator_new(size) as *mut pair_Handle_Object_Handle_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_ba9d(__n: __element_count, __align: usize) -> *mut pair_a11d {
    let size: usize = __n.wrapping_mul(size_of::<pair_a11d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_a11d;
    }
    rt::operator_new(size) as *mut pair_a11d
}

#[inline]
pub unsafe fn __libcpp_allocate_a8d7(__n: __element_count, __align: usize) -> *mut pair_Handle_String__Handle_Object {
    let size: usize = __n.wrapping_mul(size_of::<pair_Handle_String__Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Handle_String__Handle_Object;
    }
    rt::operator_new(size) as *mut pair_Handle_String__Handle_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_InstanceType_MapRef(
    __n: __element_count,
    __align: usize,
) -> *mut pair_InstanceType_MapRef {
    let size: usize = __n.wrapping_mul(size_of::<pair_InstanceType_MapRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_InstanceType_MapRef;
    }
    rt::operator_new(size) as *mut pair_InstanceType_MapRef
}

#[inline]
pub unsafe fn __libcpp_allocate_f07e(__n: __element_count, __align: usize) -> *mut pair_Literal_ptr_f5fa {
    let size: usize = __n.wrapping_mul(size_of::<pair_Literal_ptr_f5fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Literal_ptr_f5fa;
    }
    rt::operator_new(size) as *mut pair_Literal_ptr_f5fa
}

#[inline]
pub unsafe fn __libcpp_allocate_631a(__n: __element_count, __align: usize) -> *mut pair_Literal_ptr_7e99 {
    let size: usize = __n.wrapping_mul(size_of::<pair_Literal_ptr_7e99>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Literal_ptr_7e99;
    }
    rt::operator_new(size) as *mut pair_Literal_ptr_7e99
}

#[inline]
pub unsafe fn __libcpp_allocate_23b0(
    __n: __element_count,
    __align: usize,
) -> *mut pair_ParallelWorkItem_MutablePage_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_ParallelWorkItem_MutablePage_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_ParallelWorkItem_MutablePage_ptr;
    }
    rt::operator_new(size) as *mut pair_ParallelWorkItem_MutablePage_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Tagged_String__i32_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut pair_Tagged_String__i32 {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_Tagged_String__i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut pair_Tagged_String__i32;
    }
    rt::operator_new(size) as *mut *mut pair_Tagged_String__i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Tagged_String__i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Tagged_String__i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_Tagged_String__i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Tagged_String__i32;
    }
    rt::operator_new(size) as *mut pair_Tagged_String__i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Variable_ptr_Variable_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Variable_ptr_Variable_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_Variable_ptr_Variable_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Variable_ptr_Variable_ptr;
    }
    rt::operator_new(size) as *mut pair_Variable_ptr_Variable_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_VariableProxy_ptr_i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_VariableProxy_ptr_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_VariableProxy_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_VariableProxy_ptr_i32;
    }
    rt::operator_new(size) as *mut pair_VariableProxy_ptr_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_744b(
    __n: __element_count,
    __align: usize,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_Nestability_unique_ptr_Task>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut pair_Nestability_unique_ptr_Task;
    }
    rt::operator_new(size) as *mut *mut pair_Nestability_unique_ptr_Task
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Nestability_unique_ptr_Task(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Nestability_unique_ptr_Task {
    let size: usize = __n.wrapping_mul(size_of::<pair_Nestability_unique_ptr_Task>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Nestability_unique_ptr_Task;
    }
    rt::operator_new(size) as *mut pair_Nestability_unique_ptr_Task
}

#[inline]
pub unsafe fn __libcpp_allocate_fe15(__n: __element_count, __align: usize) -> *mut pair_String16_5977 {
    let size: usize = __n.wrapping_mul(size_of::<pair_String16_5977>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_String16_5977;
    }
    rt::operator_new(size) as *mut pair_String16_5977
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_7de94(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_b2c61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_fn_void_ptr_b2c61;
    }
    rt::operator_new(size) as *mut __Cr_pair_fn_void_ptr_b2c61
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_fn_void_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr_pair_fn_void_ptr_77475>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __Cr_pair_fn_void_ptr_77475;
    }
    rt::operator_new(size) as *mut *mut __Cr_pair_fn_void_ptr_77475
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_85b00(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_77475>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_pair_fn_void_ptr_77475;
    }
    rt::operator_new(size) as *mut __Cr_pair_fn_void_ptr_77475
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_07912(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_BackingStore_e6e27>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_BackingStore_e6e27;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_BackingStore_e6e27
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_Global_Value(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_Global_Value {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_Global_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_Global_Value;
    }
    rt::operator_new(size) as *mut shared_ptr_Global_Value
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_d6e8d(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_BackingStore_908c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_BackingStore_908c5;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_BackingStore_908c5
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_NativeModule(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_NativeModule {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_NativeModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_NativeModule;
    }
    rt::operator_new(size) as *mut shared_ptr_NativeModule
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_SectionBuffer(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_SectionBuffer {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_SectionBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_SectionBuffer;
    }
    rt::operator_new(size) as *mut shared_ptr_SectionBuffer
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_AsyncStackTrace(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_AsyncStackTrace {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_AsyncStackTrace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_AsyncStackTrace;
    }
    rt::operator_new(size) as *mut shared_ptr_AsyncStackTrace
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_StackFrame(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_StackFrame {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_StackFrame;
    }
    rt::operator_new(size) as *mut shared_ptr_StackFrame
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_V8DebuggerScript(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_V8DebuggerScript {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_V8DebuggerScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_V8DebuggerScript;
    }
    rt::operator_new(size) as *mut shared_ptr_V8DebuggerScript
}

#[inline]
pub unsafe fn __libcpp_allocate_span_const_i8(__n: __element_count, __align: usize) -> *mut span_const_i8 {
    let size: usize = __n.wrapping_mul(size_of::<span_const_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut span_const_i8;
    }
    rt::operator_new(size) as *mut span_const_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_ssub_match(__n: __element_count, __align: usize) -> *mut ssub_match {
    let size: usize = __n.wrapping_mul(size_of::<ssub_match>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ssub_match;
    }
    rt::operator_new(size) as *mut ssub_match
}

#[inline]
pub unsafe fn __libcpp_allocate_string(__n: __element_count, __align: usize) -> *mut string {
    let size: usize = __n.wrapping_mul(size_of::<string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut string;
    }
    rt::operator_new(size) as *mut string
}

#[inline]
pub unsafe fn __libcpp_allocate_string_view(__n: __element_count, __align: usize) -> *mut string_view {
    let size: usize = __n.wrapping_mul(size_of::<string_view>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut string_view;
    }
    rt::operator_new(size) as *mut string_view
}

#[inline]
pub unsafe fn __libcpp_allocate_thread(__n: __element_count, __align: usize) -> *mut thread {
    let size: usize = __n.wrapping_mul(size_of::<thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut thread;
    }
    rt::operator_new(size) as *mut thread
}

#[inline]
pub unsafe fn __libcpp_allocate_a391(__n: __element_count, __align: usize) -> *mut tuple_const_i8_ptr_601b {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_601b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_const_i8_ptr_601b;
    }
    rt::operator_new(size) as *mut tuple_const_i8_ptr_601b
}

#[inline]
pub unsafe fn __libcpp_allocate_801e(__n: __element_count, __align: usize) -> *mut tuple_const_i8_ptr_0dbc {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_0dbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_const_i8_ptr_0dbc;
    }
    rt::operator_new(size) as *mut tuple_const_i8_ptr_0dbc
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_u32_u32_u32(__n: __element_count, __align: usize) -> *mut tuple_u32_u32_u32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u32_u32_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_u32_u32_u32;
    }
    rt::operator_new(size) as *mut tuple_u32_u32_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_Flag_ptr_Flag_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_Flag_ptr_Flag_ptr {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Flag_ptr_Flag_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_Flag_ptr_Flag_ptr;
    }
    rt::operator_new(size) as *mut tuple_Flag_ptr_Flag_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_fe65(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Tagged_HeapObject_SlotType_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_Tagged_HeapObject_SlotType_usize;
    }
    rt::operator_new(size) as *mut tuple_Tagged_HeapObject_SlotType_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_i8_array(__n: __element_count, __align: usize) -> *mut unique_ptr_i8_array {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_i8_array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_i8_array;
    }
    rt::operator_new(size) as *mut unique_ptr_i8_array
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_BaseSpace(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_BaseSpace {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BaseSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_BaseSpace;
    }
    rt::operator_new(size) as *mut unique_ptr_BaseSpace
}

#[inline]
pub unsafe fn __libcpp_allocate_a6f8(__n: __element_count, __align: usize) -> *mut unique_ptr_array_PersistentNode_256 {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_array_PersistentNode_256>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_array_PersistentNode_256;
    }
    rt::operator_new(size) as *mut unique_ptr_array_PersistentNode_256
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Node(__n: __element_count, __align: usize) -> *mut unique_ptr_Node {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Node;
    }
    rt::operator_new(size) as *mut unique_ptr_Node
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_IdleTask_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut unique_ptr_IdleTask {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_IdleTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut unique_ptr_IdleTask;
    }
    rt::operator_new(size) as *mut *mut unique_ptr_IdleTask
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_IdleTask(__n: __element_count, __align: usize) -> *mut unique_ptr_IdleTask {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IdleTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_IdleTask;
    }
    rt::operator_new(size) as *mut unique_ptr_IdleTask
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Task_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr_unique_ptr_Task_abff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __Cr_unique_ptr_Task_abff1;
    }
    rt::operator_new(size) as *mut *mut __Cr_unique_ptr_Task_abff1
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Task(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Task_abff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_Task_abff1;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_Task_abff1
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ParallelItem(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ParallelItem {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ParallelItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ParallelItem;
    }
    rt::operator_new(size) as *mut unique_ptr_ParallelItem
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_TaskState(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_TaskState {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TaskState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_TaskState;
    }
    rt::operator_new(size) as *mut unique_ptr_TaskState
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CpuProfile(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CpuProfile {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CpuProfile>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CpuProfile;
    }
    rt::operator_new(size) as *mut unique_ptr_CpuProfile
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Evacuator(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Evacuator {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Evacuator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Evacuator;
    }
    rt::operator_new(size) as *mut unique_ptr_Evacuator
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_HeapSnapshot(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_HeapSnapshot {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_HeapSnapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_HeapSnapshot;
    }
    rt::operator_new(size) as *mut unique_ptr_HeapSnapshot
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Scavenger(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Scavenger {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Scavenger>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Scavenger;
    }
    rt::operator_new(size) as *mut unique_ptr_Scavenger
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_BlockVector(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_BlockVector {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BlockVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_BlockVector;
    }
    rt::operator_new(size) as *mut unique_ptr_BlockVector
}

#[inline]
pub unsafe fn __libcpp_allocate_3b0e(
    __n: __element_count,
    __align: usize,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut unique_ptr_TurbofanCompilationJob;
    }
    rt::operator_new(size) as *mut *mut unique_ptr_TurbofanCompilationJob
}

#[inline]
pub unsafe fn __libcpp_allocate_4975(__n: __element_count, __align: usize) -> *mut unique_ptr_TurbofanCompilationJob {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_TurbofanCompilationJob;
    }
    rt::operator_new(size) as *mut unique_ptr_TurbofanCompilationJob
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_UpdatingItem(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_UpdatingItem {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_UpdatingItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_UpdatingItem;
    }
    rt::operator_new(size) as *mut unique_ptr_UpdatingItem
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_DelayedEventBase_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut unique_ptr_DelayedEventBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_DelayedEventBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut unique_ptr_DelayedEventBase;
    }
    rt::operator_new(size) as *mut *mut unique_ptr_DelayedEventBase
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_DelayedEventBase(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_DelayedEventBase {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DelayedEventBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_DelayedEventBase;
    }
    rt::operator_new(size) as *mut unique_ptr_DelayedEventBase
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_QueueImpl(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_QueueImpl {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_QueueImpl>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_QueueImpl;
    }
    rt::operator_new(size) as *mut unique_ptr_QueueImpl
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_AsyncCompileJob(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_AsyncCompileJob {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AsyncCompileJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_AsyncCompileJob;
    }
    rt::operator_new(size) as *mut unique_ptr_AsyncCompileJob
}

#[inline]
pub unsafe fn __libcpp_allocate_aa04(__n: __element_count, __align: usize) -> *mut unique_ptr_CompilationEventCallback {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CompilationEventCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CompilationEventCallback;
    }
    rt::operator_new(size) as *mut unique_ptr_CompilationEventCallback
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_StackMemory(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_StackMemory {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_StackMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_StackMemory;
    }
    rt::operator_new(size) as *mut unique_ptr_StackMemory
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_WasmCode(__n: __element_count, __align: usize) -> *mut unique_ptr_WasmCode {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_WasmCode;
    }
    rt::operator_new(size) as *mut unique_ptr_WasmCode
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_WorkerThread(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_WorkerThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WorkerThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_WorkerThread;
    }
    rt::operator_new(size) as *mut unique_ptr_WorkerThread
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_TraceBufferChunk(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_TraceBufferChunk {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TraceBufferChunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_TraceBufferChunk;
    }
    rt::operator_new(size) as *mut unique_ptr_TraceBufferChunk
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_V8ConsoleMessage_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_V8ConsoleMessage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut unique_ptr_V8ConsoleMessage;
    }
    rt::operator_new(size) as *mut *mut unique_ptr_V8ConsoleMessage
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_V8ConsoleMessage(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_V8ConsoleMessage {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_V8ConsoleMessage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_V8ConsoleMessage;
    }
    rt::operator_new(size) as *mut unique_ptr_V8ConsoleMessage
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_V8DebuggerScript(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_V8DebuggerScript {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_V8DebuggerScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_V8DebuggerScript;
    }
    rt::operator_new(size) as *mut unique_ptr_V8DebuggerScript
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Inspectable(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Inspectable {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Inspectable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Inspectable;
    }
    rt::operator_new(size) as *mut unique_ptr_Inspectable
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_75ed4(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_SearchMatch_25ae3 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_SearchMatch_25ae3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_SearchMatch_25ae3;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_SearchMatch_25ae3
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_BreakLocation(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_BreakLocation {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_BreakLocation;
    }
    rt::operator_new(size) as *mut unique_ptr_BreakLocation
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_e4880(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_CallFrame_bd9ae {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_CallFrame_bd9ae>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_CallFrame_bd9ae;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_CallFrame_bd9ae
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_DebugSymbols(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_DebugSymbols {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DebugSymbols>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_DebugSymbols;
    }
    rt::operator_new(size) as *mut unique_ptr_DebugSymbols
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Location(__n: __element_count, __align: usize) -> *mut unique_ptr_Location {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Location>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Location;
    }
    rt::operator_new(size) as *mut unique_ptr_Location
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_LocationRange(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_LocationRange {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_LocationRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_LocationRange;
    }
    rt::operator_new(size) as *mut unique_ptr_LocationRange
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ResolvedBreakpoint(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ResolvedBreakpoint {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ResolvedBreakpoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ResolvedBreakpoint;
    }
    rt::operator_new(size) as *mut unique_ptr_ResolvedBreakpoint
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Scope(__n: __element_count, __align: usize) -> *mut unique_ptr_Scope {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Scope;
    }
    rt::operator_new(size) as *mut unique_ptr_Scope
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ScriptPosition(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ScriptPosition {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ScriptPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ScriptPosition;
    }
    rt::operator_new(size) as *mut unique_ptr_ScriptPosition
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_0c0f8(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_SearchMatch_f5056 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_SearchMatch_f5056>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_SearchMatch_f5056;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_SearchMatch_f5056
}

#[inline]
pub unsafe fn __libcpp_allocate_ba1e(__n: __element_count, __align: usize) -> *mut unique_ptr_CollectGarbageCallback {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CollectGarbageCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CollectGarbageCallback;
    }
    rt::operator_new(size) as *mut unique_ptr_CollectGarbageCallback
}

#[inline]
pub unsafe fn __libcpp_allocate_ab9e(__n: __element_count, __align: usize) -> *mut unique_ptr_SamplingHeapProfileNode {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SamplingHeapProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SamplingHeapProfileNode;
    }
    rt::operator_new(size) as *mut unique_ptr_SamplingHeapProfileNode
}

#[inline]
pub unsafe fn __libcpp_allocate_b11a(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SamplingHeapProfileSample {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SamplingHeapProfileSample>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SamplingHeapProfileSample;
    }
    rt::operator_new(size) as *mut unique_ptr_SamplingHeapProfileSample
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CoverageRange(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CoverageRange {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CoverageRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CoverageRange;
    }
    rt::operator_new(size) as *mut unique_ptr_CoverageRange
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_FunctionCoverage(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_FunctionCoverage {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_FunctionCoverage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_FunctionCoverage;
    }
    rt::operator_new(size) as *mut unique_ptr_FunctionCoverage
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_PositionTickInfo(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_PositionTickInfo {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PositionTickInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_PositionTickInfo;
    }
    rt::operator_new(size) as *mut unique_ptr_PositionTickInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ProfileNode(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ProfileNode {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ProfileNode;
    }
    rt::operator_new(size) as *mut unique_ptr_ProfileNode
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ScriptCoverage(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ScriptCoverage {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ScriptCoverage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ScriptCoverage;
    }
    rt::operator_new(size) as *mut unique_ptr_ScriptCoverage
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CallArgument(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CallArgument {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CallArgument>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CallArgument;
    }
    rt::operator_new(size) as *mut unique_ptr_CallArgument
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_74951(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_CallFrame_2b440 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_CallFrame_2b440>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_CallFrame_2b440;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_CallFrame_2b440
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_EntryPreview(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_EntryPreview {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_EntryPreview>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_EntryPreview;
    }
    rt::operator_new(size) as *mut unique_ptr_EntryPreview
}

#[inline]
pub unsafe fn __libcpp_allocate_cb7e(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_InternalPropertyDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InternalPropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_InternalPropertyDescriptor;
    }
    rt::operator_new(size) as *mut unique_ptr_InternalPropertyDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_329d(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_PrivatePropertyDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PrivatePropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_PrivatePropertyDescriptor;
    }
    rt::operator_new(size) as *mut unique_ptr_PrivatePropertyDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_PropertyDescriptor(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_PropertyDescriptor_dfb65 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_PropertyDescriptor_dfb65>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_PropertyDescriptor_dfb65;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_PropertyDescriptor_dfb65
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_PropertyPreview(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_PropertyPreview {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PropertyPreview>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_PropertyPreview;
    }
    rt::operator_new(size) as *mut unique_ptr_PropertyPreview
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_RemoteObject(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_RemoteObject_46b3c {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_RemoteObject_46b3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_RemoteObject_46b3c;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_RemoteObject_46b3c
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_79449(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_Domain_c2cac {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Domain_c2cac>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_Domain_c2cac;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_Domain_c2cac
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_57c55(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_unique_ptr_Domain_886c1 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Domain_886c1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_unique_ptr_Domain_886c1;
    }
    rt::operator_new(size) as *mut __Cr_unique_ptr_Domain_886c1
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Value(__n: __element_count, __align: usize) -> *mut unique_ptr_Value {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Value;
    }
    rt::operator_new(size) as *mut unique_ptr_Value
}

#[inline]
pub unsafe fn __libcpp_allocate_dc44(__n: __element_count, __align: usize) -> *mut unordered_map_9342 {
    let size: usize = __n.wrapping_mul(size_of::<unordered_map_9342>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unordered_map_9342;
    }
    rt::operator_new(size) as *mut unordered_map_9342
}

#[inline]
pub unsafe fn __libcpp_allocate_aaef(__n: __element_count, __align: usize) -> *mut variant_HistogramUpdate_4b84 {
    let size: usize = __n.wrapping_mul(size_of::<variant_HistogramUpdate_4b84>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_HistogramUpdate_4b84;
    }
    rt::operator_new(size) as *mut variant_HistogramUpdate_4b84
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_u8(__n: __element_count, __align: usize) -> *mut vector_u8 {
    let size: usize = __n.wrapping_mul(size_of::<vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_u8;
    }
    rt::operator_new(size) as *mut vector_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_u16(__n: __element_count, __align: usize) -> *mut __Cr_vector_u16_afb8d {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_vector_u16_afb8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_vector_u16_afb8d;
    }
    rt::operator_new(size) as *mut __Cr_vector_u16_afb8d
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Part(__n: __element_count, __align: usize) -> *mut vector_Part {
    let size: usize = __n.wrapping_mul(size_of::<vector_Part>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_Part;
    }
    rt::operator_new(size) as *mut vector_Part
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Node_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_vector_Node_ptr_6063a {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_vector_Node_ptr_6063a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_vector_Node_ptr_6063a;
    }
    rt::operator_new(size) as *mut __Cr_vector_Node_ptr_6063a
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_DeserializationUnit_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut vector_DeserializationUnit {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut vector_DeserializationUnit;
    }
    rt::operator_new(size) as *mut *mut vector_DeserializationUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_DeserializationUnit(
    __n: __element_count,
    __align: usize,
) -> *mut vector_DeserializationUnit {
    let size: usize = __n.wrapping_mul(size_of::<vector_DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_DeserializationUnit;
    }
    rt::operator_new(size) as *mut vector_DeserializationUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_ValueType(__n: __element_count, __align: usize) -> *mut vector_ValueType {
    let size: usize = __n.wrapping_mul(size_of::<vector_ValueType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_ValueType;
    }
    rt::operator_new(size) as *mut vector_ValueType
}

#[inline]
pub unsafe fn __libcpp_allocate_weak_ptr_NativeModule(
    __n: __element_count,
    __align: usize,
) -> *mut weak_ptr_NativeModule {
    let size: usize = __n.wrapping_mul(size_of::<weak_ptr_NativeModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut weak_ptr_NativeModule;
    }
    rt::operator_new(size) as *mut weak_ptr_NativeModule
}

#[inline]
pub unsafe fn __libcpp_allocate_u8(__n: __element_count, __align: usize) -> *mut u8 {
    let size: usize = __n.wrapping_mul(size_of::<u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut u8;
    }
    rt::operator_new(size) as *mut u8
}

#[inline]
pub unsafe fn __libcpp_allocate_u32(__n: __element_count, __align: usize) -> *mut u32 {
    let size: usize = __n.wrapping_mul(size_of::<u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut u32;
    }
    rt::operator_new(size) as *mut u32
}

#[inline]
pub unsafe fn __libcpp_allocate_usize_ptr(__n: __element_count, __align: usize) -> *mut *mut usize {
    let size: usize = __n.wrapping_mul(size_of::<*mut usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut usize;
    }
    rt::operator_new(size) as *mut *mut usize
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_u16___element_count_usize_35_9e94e(
    __n: __element_count,
    __align: usize,
) -> *mut u16 {
    let size: usize = __n.wrapping_mul(size_of::<u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut u16;
    }
    rt::operator_new(size) as *mut u16
}

#[inline]
pub unsafe fn __libcpp_allocate_Allocation(__n: __element_count, __align: usize) -> *mut AllocationProfile_Allocation {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Allocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AllocationProfile_Allocation;
    }
    rt::operator_new(size) as *mut AllocationProfile_Allocation
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_b96f5(
    __n: __element_count,
    __align: usize,
) -> *mut *mut AllocationProfile_Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationProfile_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut AllocationProfile_Node;
    }
    rt::operator_new(size) as *mut *mut AllocationProfile_Node
}

#[inline]
pub unsafe fn __libcpp_allocate_Node(__n: __element_count, __align: usize) -> *mut AllocationProfile_Node {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AllocationProfile_Node;
    }
    rt::operator_new(size) as *mut AllocationProfile_Node
}

#[inline]
pub unsafe fn __libcpp_allocate_Sample(__n: __element_count, __align: usize) -> *mut AllocationProfile_Sample {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Sample>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AllocationProfile_Sample;
    }
    rt::operator_new(size) as *mut AllocationProfile_Sample
}

#[inline]
pub unsafe fn __libcpp_allocate_CompiledWasmModule(__n: __element_count, __align: usize) -> *mut CompiledWasmModule {
    let size: usize = __n.wrapping_mul(size_of::<CompiledWasmModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CompiledWasmModule;
    }
    rt::operator_new(size) as *mut CompiledWasmModule
}

#[inline]
pub unsafe fn __libcpp_allocate_CpuProfileDeoptFrame(
    __n: __element_count,
    __align: usize,
) -> *mut CpuProfileDeoptFrame {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileDeoptFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CpuProfileDeoptFrame;
    }
    rt::operator_new(size) as *mut CpuProfileDeoptFrame
}

#[inline]
pub unsafe fn __libcpp_allocate_CpuProfileDeoptInfo(__n: __element_count, __align: usize) -> *mut CpuProfileDeoptInfo {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CpuProfileDeoptInfo;
    }
    rt::operator_new(size) as *mut CpuProfileDeoptInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_LineTick(__n: __element_count, __align: usize) -> *mut CpuProfileNode_LineTick {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileNode_LineTick>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CpuProfileNode_LineTick;
    }
    rt::operator_new(size) as *mut CpuProfileNode_LineTick
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_ArrayBuffer(__n: __element_count, __align: usize) -> *mut Global_ArrayBuffer {
    let size: usize = __n.wrapping_mul(size_of::<Global_ArrayBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_ArrayBuffer;
    }
    rt::operator_new(size) as *mut Global_ArrayBuffer
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_Object(__n: __element_count, __align: usize) -> *mut Global_Object {
    let size: usize = __n.wrapping_mul(size_of::<Global_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_Object;
    }
    rt::operator_new(size) as *mut Global_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_String_(__n: __element_count, __align: usize) -> *mut Global_String_ {
    let size: usize = __n.wrapping_mul(size_of::<Global_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_String_;
    }
    rt::operator_new(size) as *mut Global_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_Script(__n: __element_count, __align: usize) -> *mut v8_Global_Script_12db9 {
    let size: usize = __n.wrapping_mul(size_of::<v8_Global_Script_12db9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut v8_Global_Script_12db9;
    }
    rt::operator_new(size) as *mut v8_Global_Script_12db9
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapStatsUpdate(__n: __element_count, __align: usize) -> *mut HeapStatsUpdate {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatsUpdate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapStatsUpdate;
    }
    rt::operator_new(size) as *mut HeapStatsUpdate
}

#[inline]
pub unsafe fn __libcpp_allocate_UseCounterFeature(
    __n: __element_count,
    __align: usize,
) -> *mut Isolate_UseCounterFeature {
    let size: usize = __n.wrapping_mul(size_of::<Isolate_UseCounterFeature>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Isolate_UseCounterFeature;
    }
    rt::operator_new(size) as *mut Isolate_UseCounterFeature
}

#[inline]
pub unsafe fn __libcpp_allocate_line_info_t(__n: __element_count, __align: usize) -> *mut JitCodeEvent_line_info_t {
    let size: usize = __n.wrapping_mul(size_of::<JitCodeEvent_line_info_t>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JitCodeEvent_line_info_t;
    }
    rt::operator_new(size) as *mut JitCodeEvent_line_info_t
}

#[inline]
pub unsafe fn __libcpp_allocate_Local_Value(__n: __element_count, __align: usize) -> *mut Local_Value {
    let size: usize = __n.wrapping_mul(size_of::<Local_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Local_Value;
    }
    rt::operator_new(size) as *mut Local_Value
}

#[inline]
pub unsafe fn __libcpp_allocate_MemoryRange(__n: __element_count, __align: usize) -> *mut MemoryRange {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryRange;
    }
    rt::operator_new(size) as *mut MemoryRange
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_58d7a(
    __n: __element_count,
    __align: usize,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk;
    }
    rt::operator_new(size) as *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk
}

#[inline]
pub unsafe fn __libcpp_allocate_StartupData(__n: __element_count, __align: usize) -> *mut StartupData {
    let size: usize = __n.wrapping_mul(size_of::<StartupData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StartupData;
    }
    rt::operator_new(size) as *mut StartupData
}

#[inline]
pub unsafe fn __libcpp_allocate_AddressRegion(__n: __element_count, __align: usize) -> *mut AddressRegion {
    let size: usize = __n.wrapping_mul(size_of::<AddressRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AddressRegion;
    }
    rt::operator_new(size) as *mut AddressRegion
}

#[inline]
pub unsafe fn __libcpp_allocate_dcf9(__n: __element_count, __align: usize) -> *mut DiscriminatedUnion_f0d8 {
    let size: usize = __n.wrapping_mul(size_of::<DiscriminatedUnion_f0d8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DiscriminatedUnion_f0d8;
    }
    rt::operator_new(size) as *mut DiscriminatedUnion_f0d8
}

#[inline]
pub unsafe fn __libcpp_allocate_SmallVector_OpIndex_2(
    __n: __element_count,
    __align: usize,
) -> *mut SmallVector_OpIndex_2 {
    let size: usize = __n.wrapping_mul(size_of::<SmallVector_OpIndex_2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SmallVector_OpIndex_2;
    }
    rt::operator_new(size) as *mut SmallVector_OpIndex_2
}

#[inline]
pub unsafe fn __libcpp_allocate_JSDispatchHandle(__n: __element_count, __align: usize) -> *mut JSDispatchHandle {
    let size: usize = __n.wrapping_mul(size_of::<JSDispatchHandle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JSDispatchHandle;
    }
    rt::operator_new(size) as *mut JSDispatchHandle
}

#[inline]
pub unsafe fn __libcpp_allocate_UniqueArray_i8(__n: __element_count, __align: usize) -> *mut UniqueArray_i8 {
    let size: usize = __n.wrapping_mul(size_of::<UniqueArray_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut UniqueArray_i8;
    }
    rt::operator_new(size) as *mut UniqueArray_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_Vector_const_i8(__n: __element_count, __align: usize) -> *mut Vector_const_i8 {
    let size: usize = __n.wrapping_mul(size_of::<Vector_const_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Vector_const_i8;
    }
    rt::operator_new(size) as *mut Vector_const_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_Vector_const_u8(__n: __element_count, __align: usize) -> *mut Vector_const_u8 {
    let size: usize = __n.wrapping_mul(size_of::<Vector_const_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Vector_const_u8;
    }
    rt::operator_new(size) as *mut Vector_const_u8
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_7423d(
    __n: __element_count,
    __align: usize,
) -> *mut BreakLocation {
    let size: usize = __n.wrapping_mul(size_of::<BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BreakLocation;
    }
    rt::operator_new(size) as *mut BreakLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_DebugSymbols(__n: __element_count, __align: usize) -> *mut WasmScript_DebugSymbols {
    let size: usize = __n.wrapping_mul(size_of::<WasmScript_DebugSymbols>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmScript_DebugSymbols;
    }
    rt::operator_new(size) as *mut WasmScript_DebugSymbols
}

#[inline]
pub unsafe fn __libcpp_allocate_ParallelItem_ptr(__n: __element_count, __align: usize) -> *mut *mut ParallelItem {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParallelItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ParallelItem;
    }
    rt::operator_new(size) as *mut *mut ParallelItem
}

#[inline]
pub unsafe fn __libcpp_allocate_Part(__n: __element_count, __align: usize) -> *mut Part {
    let size: usize = __n.wrapping_mul(size_of::<Part>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Part;
    }
    rt::operator_new(size) as *mut Part
}

#[inline]
pub unsafe fn __libcpp_allocate_PatternData(__n: __element_count, __align: usize) -> *mut PatternData {
    let size: usize = __n.wrapping_mul(size_of::<PatternData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PatternData;
    }
    rt::operator_new(size) as *mut PatternData
}

#[inline]
pub unsafe fn __libcpp_allocate_PatternItem(__n: __element_count, __align: usize) -> *mut PatternItem {
    let size: usize = __n.wrapping_mul(size_of::<PatternItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PatternItem;
    }
    rt::operator_new(size) as *mut PatternItem
}

#[inline]
pub unsafe fn __libcpp_allocate_PatternMap(__n: __element_count, __align: usize) -> *mut PatternMap {
    let size: usize = __n.wrapping_mul(size_of::<PatternMap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PatternMap;
    }
    rt::operator_new(size) as *mut PatternMap
}

#[inline]
pub unsafe fn __libcpp_allocate_SharedFunctionInfoAndCount(
    __n: __element_count,
    __align: usize,
) -> *mut SharedFunctionInfoAndCount {
    let size: usize = __n.wrapping_mul(size_of::<SharedFunctionInfoAndCount>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SharedFunctionInfoAndCount;
    }
    rt::operator_new(size) as *mut SharedFunctionInfoAndCount
}

#[inline]
pub unsafe fn __libcpp_allocate_AllocationObserverCounter(
    __n: __element_count,
    __align: usize,
) -> *mut AllocationCounter_AllocationObserverCounter {
    let size: usize = __n.wrapping_mul(size_of::<AllocationCounter_AllocationObserverCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AllocationCounter_AllocationObserverCounter;
    }
    rt::operator_new(size) as *mut AllocationCounter_AllocationObserverCounter
}

#[inline]
pub unsafe fn __libcpp_allocate_AllocationTraceNode_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut AllocationTraceNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationTraceNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut AllocationTraceNode;
    }
    rt::operator_new(size) as *mut *mut AllocationTraceNode
}

#[inline]
pub unsafe fn __libcpp_allocate_FunctionInfo_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut AllocationTracker_FunctionInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationTracker_FunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut AllocationTracker_FunctionInfo;
    }
    rt::operator_new(size) as *mut *mut AllocationTracker_FunctionInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_NewCompiledDataForCachedSfi(
    __n: __element_count,
    __align: usize,
) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
    let size: usize = __n.wrapping_mul(size_of::<BackgroundMergeTask_NewCompiledDataForCachedSfi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BackgroundMergeTask_NewCompiledDataForCachedSfi;
    }
    rt::operator_new(size) as *mut BackgroundMergeTask_NewCompiledDataForCachedSfi
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_4a49c(
    __n: __element_count,
    __align: usize,
) -> *mut crate::src::debug::debug::BreakLocation {
    let size: usize = __n.wrapping_mul(size_of::<crate::src::debug::debug::BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut crate::src::debug::debug::BreakLocation;
    }
    rt::operator_new(size) as *mut crate::src::debug::debug::BreakLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_Builtin(__n: __element_count, __align: usize) -> *mut Builtin {
    let size: usize = __n.wrapping_mul(size_of::<Builtin>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Builtin;
    }
    rt::operator_new(size) as *mut Builtin
}

#[inline]
pub unsafe fn __libcpp_allocate_BuiltinDensitySlot(
    __n: __element_count,
    __align: usize,
) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinsSorter_BuiltinDensitySlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BuiltinsSorter_BuiltinDensitySlot;
    }
    rt::operator_new(size) as *mut BuiltinsSorter_BuiltinDensitySlot
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_f5a49(
    __n: __element_count,
    __align: usize,
) -> *mut ChunkedStream_u8_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<ChunkedStream_u8_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ChunkedStream_u8_Chunk;
    }
    rt::operator_new(size) as *mut ChunkedStream_u8_Chunk
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_9c471(
    __n: __element_count,
    __align: usize,
) -> *mut ChunkedStream_u16_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<ChunkedStream_u16_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ChunkedStream_u16_Chunk;
    }
    rt::operator_new(size) as *mut ChunkedStream_u16_Chunk
}

#[inline]
pub unsafe fn __libcpp_allocate_Cluster_ptr(__n: __element_count, __align: usize) -> *mut *mut Cluster {
    let size: usize = __n.wrapping_mul(size_of::<*mut Cluster>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Cluster;
    }
    rt::operator_new(size) as *mut *mut Cluster
}

#[inline]
pub unsafe fn __libcpp_allocate_CodeCommentEntry(__n: __element_count, __align: usize) -> *mut CodeCommentEntry {
    let size: usize = __n.wrapping_mul(size_of::<CodeCommentEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CodeCommentEntry;
    }
    rt::operator_new(size) as *mut CodeCommentEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_CodeEntry_ptr(__n: __element_count, __align: usize) -> *mut *mut CodeEntry {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut CodeEntry;
    }
    rt::operator_new(size) as *mut *mut CodeEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_CodeEntryAndPosition(
    __n: __element_count,
    __align: usize,
) -> *mut CodeEntryAndPosition {
    let size: usize = __n.wrapping_mul(size_of::<CodeEntryAndPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CodeEntryAndPosition;
    }
    rt::operator_new(size) as *mut CodeEntryAndPosition
}

#[inline]
pub unsafe fn __libcpp_allocate_ReplacementPart(
    __n: __element_count,
    __align: usize,
) -> *mut CompiledReplacement_ReplacementPart {
    let size: usize = __n.wrapping_mul(size_of::<CompiledReplacement_ReplacementPart>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CompiledReplacement_ReplacementPart;
    }
    rt::operator_new(size) as *mut CompiledReplacement_ReplacementPart
}

#[inline]
pub unsafe fn __libcpp_allocate_ContextWorklistPair(__n: __element_count, __align: usize) -> *mut ContextWorklistPair {
    let size: usize = __n.wrapping_mul(size_of::<ContextWorklistPair>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ContextWorklistPair;
    }
    rt::operator_new(size) as *mut ContextWorklistPair
}

#[inline]
pub unsafe fn __libcpp_allocate_ContinuationRecord(__n: __element_count, __align: usize) -> *mut ContinuationRecord {
    let size: usize = __n.wrapping_mul(size_of::<ContinuationRecord>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ContinuationRecord;
    }
    rt::operator_new(size) as *mut ContinuationRecord
}

#[inline]
pub unsafe fn __libcpp_allocate_CoverageBlock(__n: __element_count, __align: usize) -> *mut CoverageBlock {
    let size: usize = __n.wrapping_mul(size_of::<CoverageBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CoverageBlock;
    }
    rt::operator_new(size) as *mut CoverageBlock
}

#[inline]
pub unsafe fn __libcpp_allocate_CoverageFunction(__n: __element_count, __align: usize) -> *mut CoverageFunction {
    let size: usize = __n.wrapping_mul(size_of::<CoverageFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CoverageFunction;
    }
    rt::operator_new(size) as *mut CoverageFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_CoverageScript(__n: __element_count, __align: usize) -> *mut CoverageScript {
    let size: usize = __n.wrapping_mul(size_of::<CoverageScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CoverageScript;
    }
    rt::operator_new(size) as *mut CoverageScript
}

#[inline]
pub unsafe fn __libcpp_allocate_SampleInfo_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut CpuProfile_SampleInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut CpuProfile_SampleInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut CpuProfile_SampleInfo;
    }
    rt::operator_new(size) as *mut *mut CpuProfile_SampleInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_SampleInfo(__n: __element_count, __align: usize) -> *mut CpuProfile_SampleInfo {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfile_SampleInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CpuProfile_SampleInfo;
    }
    rt::operator_new(size) as *mut CpuProfile_SampleInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_ContextChainElement(
    __n: __element_count,
    __align: usize,
) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
    let size: usize = __n.wrapping_mul(size_of::<DebugEvaluate_ContextBuilder_ContextChainElement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugEvaluate_ContextBuilder_ContextChainElement;
    }
    rt::operator_new(size) as *mut DebugEvaluate_ContextBuilder_ContextChainElement
}

#[inline]
pub unsafe fn __libcpp_allocate_DeferredFinalizationJobData(
    __n: __element_count,
    __align: usize,
) -> *mut DeferredFinalizationJobData {
    let size: usize = __n.wrapping_mul(size_of::<DeferredFinalizationJobData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DeferredFinalizationJobData;
    }
    rt::operator_new(size) as *mut DeferredFinalizationJobData
}

#[inline]
pub unsafe fn __libcpp_allocate_DeoptimizationLiteral(
    __n: __element_count,
    __align: usize,
) -> *mut DeoptimizationLiteral {
    let size: usize = __n.wrapping_mul(size_of::<DeoptimizationLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DeoptimizationLiteral;
    }
    rt::operator_new(size) as *mut DeoptimizationLiteral
}

#[inline]
pub unsafe fn __libcpp_allocate_ValueToMaterialize(
    __n: __element_count,
    __align: usize,
) -> *mut Deoptimizer_ValueToMaterialize {
    let size: usize = __n.wrapping_mul(size_of::<Deoptimizer_ValueToMaterialize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Deoptimizer_ValueToMaterialize;
    }
    rt::operator_new(size) as *mut Deoptimizer_ValueToMaterialize
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_d9d35(
    __n: __element_count,
    __align: usize,
) -> *mut Deserializer_Isolate_UnresolvedForwardRef {
    let size: usize = __n.wrapping_mul(size_of::<Deserializer_Isolate_UnresolvedForwardRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Deserializer_Isolate_UnresolvedForwardRef;
    }
    rt::operator_new(size) as *mut Deserializer_Isolate_UnresolvedForwardRef
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_66a27(
    __n: __element_count,
    __align: usize,
) -> *mut Deserializer_LocalIsolate_UnresolvedForwardRef {
    let size: usize = __n.wrapping_mul(size_of::<Deserializer_LocalIsolate_UnresolvedForwardRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Deserializer_LocalIsolate_UnresolvedForwardRef;
    }
    rt::operator_new(size) as *mut Deserializer_LocalIsolate_UnresolvedForwardRef
}

#[inline]
pub unsafe fn __libcpp_allocate_b89c(__n: __element_count, __align: usize) -> *mut DirectHandleUnchecked_AccessorInfo {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_AccessorInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_AccessorInfo;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_AccessorInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_95e4(__n: __element_count, __align: usize) -> *mut DirectHandleUnchecked_AccessorPair {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_AccessorPair>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_AccessorPair;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_AccessorPair
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_BigInt(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_BigInt {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_BigInt>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_BigInt;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_BigInt
}

#[inline]
pub unsafe fn __libcpp_allocate_af39(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_ExposedTrustedObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_ExposedTrustedObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_ExposedTrustedObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_ExposedTrustedObject
}

#[inline]
pub unsafe fn __libcpp_allocate_ef0d(__n: __element_count, __align: usize) -> *mut DirectHandleUnchecked_FeedbackCell {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FeedbackCell>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_FeedbackCell;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_FeedbackCell
}

#[inline]
pub unsafe fn __libcpp_allocate_a704(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_FeedbackVector {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FeedbackVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_FeedbackVector;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_FeedbackVector
}

#[inline]
pub unsafe fn __libcpp_allocate_59f9(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_FunctionTemplateInfo {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FunctionTemplateInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_FunctionTemplateInfo;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_FunctionTemplateInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_HeapObject(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_HeapObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_HeapObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_HeapObject
}

#[inline]
pub unsafe fn __libcpp_allocate_c301(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_InstructionStream {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InstructionStream>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_InstructionStream;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_InstructionStream
}

#[inline]
pub unsafe fn __libcpp_allocate_6467(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_InterceptorInfo {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InterceptorInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_InterceptorInfo;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_InterceptorInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_5808(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_InternalizedString {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InternalizedString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_InternalizedString;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_InternalizedString
}

#[inline]
pub unsafe fn __libcpp_allocate_dc5d(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSGeneratorObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSGeneratorObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSGeneratorObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSGeneratorObject
}

#[inline]
pub unsafe fn __libcpp_allocate_1986(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSMessageObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSMessageObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSMessageObject
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_JSPromise(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSPromise {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSPromise>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSPromise;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSPromise
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_JSReceiver(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSReceiver {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSReceiver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSReceiver;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSReceiver
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_Map(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_Map {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_Map;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_Map
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_Object(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_Object {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_Object;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_Script(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_Script {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Script>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_Script;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_Script
}

#[inline]
pub unsafe fn __libcpp_allocate_8538(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_SourceTextModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_SourceTextModule;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_SourceTextModule
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_String_(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_String_ {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_String_;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_JSAny(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSAny {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSAny;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSAny
}

#[inline]
pub unsafe fn __libcpp_allocate_10a5(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_WasmModuleObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_WasmModuleObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_WasmModuleObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_WasmModuleObject
}

#[inline]
pub unsafe fn __libcpp_allocate_d782(__n: __element_count, __align: usize) -> *mut DirectHandleUnchecked_WasmTagObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_WasmTagObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_WasmTagObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_WasmTagObject
}

#[inline]
pub unsafe fn __libcpp_allocate_ElementsKind(__n: __element_count, __align: usize) -> *mut ElementsKind {
    let size: usize = __n.wrapping_mul(size_of::<ElementsKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ElementsKind;
    }
    rt::operator_new(size) as *mut ElementsKind
}

#[inline]
pub unsafe fn __libcpp_allocate_BuiltinLookupEntry(
    __n: __element_count,
    __align: usize,
) -> *mut EmbeddedData_BuiltinLookupEntry {
    let size: usize = __n.wrapping_mul(size_of::<EmbeddedData_BuiltinLookupEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EmbeddedData_BuiltinLookupEntry;
    }
    rt::operator_new(size) as *mut EmbeddedData_BuiltinLookupEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_LayoutDescription(
    __n: __element_count,
    __align: usize,
) -> *mut EmbeddedData_LayoutDescription {
    let size: usize = __n.wrapping_mul(size_of::<EmbeddedData_LayoutDescription>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EmbeddedData_LayoutDescription;
    }
    rt::operator_new(size) as *mut EmbeddedData_LayoutDescription
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Edge___element_count_usize_35_a0bf0(
    __n: __element_count,
    __align: usize,
) -> *mut EmbedderGraphImpl_Edge {
    let size: usize = __n.wrapping_mul(size_of::<EmbedderGraphImpl_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EmbedderGraphImpl_Edge;
    }
    rt::operator_new(size) as *mut EmbedderGraphImpl_Edge
}

#[inline]
pub unsafe fn __libcpp_allocate_EntrySourceLocation(__n: __element_count, __align: usize) -> *mut EntrySourceLocation {
    let size: usize = __n.wrapping_mul(size_of::<EntrySourceLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EntrySourceLocation;
    }
    rt::operator_new(size) as *mut EntrySourceLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_ExternalPointerSlot(__n: __element_count, __align: usize) -> *mut ExternalPointerSlot {
    let size: usize = __n.wrapping_mul(size_of::<ExternalPointerSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExternalPointerSlot;
    }
    rt::operator_new(size) as *mut ExternalPointerSlot
}

#[inline]
pub unsafe fn __libcpp_allocate_e2b7(__n: __element_count, __align: usize) -> *mut FinalizeUnoptimizedCompilationData {
    let size: usize = __n.wrapping_mul(size_of::<FinalizeUnoptimizedCompilationData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FinalizeUnoptimizedCompilationData;
    }
    rt::operator_new(size) as *mut FinalizeUnoptimizedCompilationData
}

#[inline]
pub unsafe fn __libcpp_allocate_Flag_ptr(__n: __element_count, __align: usize) -> *mut *mut Flag {
    let size: usize = __n.wrapping_mul(size_of::<*mut Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Flag;
    }
    rt::operator_new(size) as *mut *mut Flag
}

#[inline]
pub unsafe fn __libcpp_allocate_Flag(__n: __element_count, __align: usize) -> *mut Flag {
    let size: usize = __n.wrapping_mul(size_of::<Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Flag;
    }
    rt::operator_new(size) as *mut Flag
}

#[inline]
pub unsafe fn __libcpp_allocate_FrameSummary(__n: __element_count, __align: usize) -> *mut FrameSummary {
    let size: usize = __n.wrapping_mul(size_of::<FrameSummary>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FrameSummary;
    }
    rt::operator_new(size) as *mut FrameSummary
}

#[inline]
pub unsafe fn __libcpp_allocate_Name(__n: __element_count, __align: usize) -> *mut FuncNameInferrer_Name {
    let size: usize = __n.wrapping_mul(size_of::<FuncNameInferrer_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FuncNameInferrer_Name;
    }
    rt::operator_new(size) as *mut FuncNameInferrer_Name
}

#[inline]
pub unsafe fn __libcpp_allocate_FunctionLiteral_ptr(__n: __element_count, __align: usize) -> *mut *mut FunctionLiteral {
    let size: usize = __n.wrapping_mul(size_of::<*mut FunctionLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut FunctionLiteral;
    }
    rt::operator_new(size) as *mut *mut FunctionLiteral
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_CallbackData___element_count_usize_35_c8ae0(
    __n: __element_count,
    __align: usize,
) -> *mut GCCallbacks_CallbackData {
    let size: usize = __n.wrapping_mul(size_of::<GCCallbacks_CallbackData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GCCallbacks_CallbackData;
    }
    rt::operator_new(size) as *mut GCCallbacks_CallbackData
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_CallbackData___element_count_usize_35_382f4(
    __n: __element_count,
    __align: usize,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    let size: usize = __n.wrapping_mul(size_of::<GCCallbacksInSafepoint_CallbackData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GCCallbacksInSafepoint_CallbackData;
    }
    rt::operator_new(size) as *mut GCCallbacksInSafepoint_CallbackData
}

#[inline]
pub unsafe fn __libcpp_allocate_GCRootsProvider_ptr(__n: __element_count, __align: usize) -> *mut *mut GCRootsProvider {
    let size: usize = __n.wrapping_mul(size_of::<*mut GCRootsProvider>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut GCRootsProvider;
    }
    rt::operator_new(size) as *mut *mut GCRootsProvider
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_c9b4f(
    __n: __element_count,
    __align: usize,
) -> *mut *mut GlobalHandles_Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut GlobalHandles_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut GlobalHandles_Node;
    }
    rt::operator_new(size) as *mut *mut GlobalHandles_Node
}

#[inline]
pub unsafe fn __libcpp_allocate_PendingPhantomCallback(
    __n: __element_count,
    __align: usize,
) -> *mut GlobalHandles_PendingPhantomCallback {
    let size: usize = __n.wrapping_mul(size_of::<GlobalHandles_PendingPhantomCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GlobalHandles_PendingPhantomCallback;
    }
    rt::operator_new(size) as *mut GlobalHandles_PendingPhantomCallback
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_BytecodeArray(
    __n: __element_count,
    __align: usize,
) -> *mut Handle_BytecodeArray {
    let size: usize = __n.wrapping_mul(size_of::<Handle_BytecodeArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_BytecodeArray;
    }
    rt::operator_new(size) as *mut Handle_BytecodeArray
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_Code(__n: __element_count, __align: usize) -> *mut Handle_Code {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Code>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_Code;
    }
    rt::operator_new(size) as *mut Handle_Code
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_HeapObject(__n: __element_count, __align: usize) -> *mut Handle_HeapObject {
    let size: usize = __n.wrapping_mul(size_of::<Handle_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_HeapObject;
    }
    rt::operator_new(size) as *mut Handle_HeapObject
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_JSFunction(__n: __element_count, __align: usize) -> *mut Handle_JSFunction {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_JSFunction;
    }
    rt::operator_new(size) as *mut Handle_JSFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_JSObject(__n: __element_count, __align: usize) -> *mut Handle_JSObject {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_JSObject;
    }
    rt::operator_new(size) as *mut Handle_JSObject
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_JSTypedArray(__n: __element_count, __align: usize) -> *mut Handle_JSTypedArray {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSTypedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_JSTypedArray;
    }
    rt::operator_new(size) as *mut Handle_JSTypedArray
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_Map(__n: __element_count, __align: usize) -> *mut Handle_Map {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_Map;
    }
    rt::operator_new(size) as *mut Handle_Map
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_NativeContext(
    __n: __element_count,
    __align: usize,
) -> *mut Handle_NativeContext {
    let size: usize = __n.wrapping_mul(size_of::<Handle_NativeContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_NativeContext;
    }
    rt::operator_new(size) as *mut Handle_NativeContext
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_Object(__n: __element_count, __align: usize) -> *mut Handle_Object {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_Object;
    }
    rt::operator_new(size) as *mut Handle_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_PrototypeInfo(
    __n: __element_count,
    __align: usize,
) -> *mut Handle_PrototypeInfo {
    let size: usize = __n.wrapping_mul(size_of::<Handle_PrototypeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_PrototypeInfo;
    }
    rt::operator_new(size) as *mut Handle_PrototypeInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_ScopeInfo(__n: __element_count, __align: usize) -> *mut Handle_ScopeInfo {
    let size: usize = __n.wrapping_mul(size_of::<Handle_ScopeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_ScopeInfo;
    }
    rt::operator_new(size) as *mut Handle_ScopeInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_Script(__n: __element_count, __align: usize) -> *mut Handle_Script {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Script>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_Script;
    }
    rt::operator_new(size) as *mut Handle_Script
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_SharedFunctionInfo(
    __n: __element_count,
    __align: usize,
) -> *mut Handle_SharedFunctionInfo {
    let size: usize = __n.wrapping_mul(size_of::<Handle_SharedFunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_SharedFunctionInfo;
    }
    rt::operator_new(size) as *mut Handle_SharedFunctionInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_a0da(__n: __element_count, __align: usize) -> *mut Handle_3ca6 {
    let size: usize = __n.wrapping_mul(size_of::<Handle_3ca6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_3ca6;
    }
    rt::operator_new(size) as *mut Handle_3ca6
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapEntry_ptr(__n: __element_count, __align: usize) -> *mut *mut HeapEntry {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut HeapEntry;
    }
    rt::operator_new(size) as *mut *mut HeapEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapEntry(__n: __element_count, __align: usize) -> *mut HeapEntry {
    let size: usize = __n.wrapping_mul(size_of::<HeapEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapEntry;
    }
    rt::operator_new(size) as *mut HeapEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapGraphEdge_ptr(__n: __element_count, __align: usize) -> *mut *mut HeapGraphEdge {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut HeapGraphEdge;
    }
    rt::operator_new(size) as *mut *mut HeapGraphEdge
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapGraphEdge(__n: __element_count, __align: usize) -> *mut HeapGraphEdge {
    let size: usize = __n.wrapping_mul(size_of::<HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapGraphEdge;
    }
    rt::operator_new(size) as *mut HeapGraphEdge
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapObjectAllocationTracker_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut HeapObjectAllocationTracker {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapObjectAllocationTracker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut HeapObjectAllocationTracker;
    }
    rt::operator_new(size) as *mut *mut HeapObjectAllocationTracker
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapObjectReferenceType(
    __n: __element_count,
    __align: usize,
) -> *mut HeapObjectReferenceType {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectReferenceType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapObjectReferenceType;
    }
    rt::operator_new(size) as *mut HeapObjectReferenceType
}

#[inline]
pub unsafe fn __libcpp_allocate_EntryInfo(__n: __element_count, __align: usize) -> *mut HeapObjectsMap_EntryInfo {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectsMap_EntryInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapObjectsMap_EntryInfo;
    }
    rt::operator_new(size) as *mut HeapObjectsMap_EntryInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_TimeInterval(__n: __element_count, __align: usize) -> *mut HeapObjectsMap_TimeInterval {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectsMap_TimeInterval>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HeapObjectsMap_TimeInterval;
    }
    rt::operator_new(size) as *mut HeapObjectsMap_TimeInterval
}

#[inline]
pub unsafe fn __libcpp_allocate_ICInfo(__n: __element_count, __align: usize) -> *mut ICInfo {
    let size: usize = __n.wrapping_mul(size_of::<ICInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ICInfo;
    }
    rt::operator_new(size) as *mut ICInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_IsCompiledScope(__n: __element_count, __align: usize) -> *mut IsCompiledScope {
    let size: usize = __n.wrapping_mul(size_of::<IsCompiledScope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut IsCompiledScope;
    }
    rt::operator_new(size) as *mut IsCompiledScope
}

#[inline]
pub unsafe fn __libcpp_allocate_Isolate_ptr(__n: __element_count, __align: usize) -> *mut *mut Isolate {
    let size: usize = __n.wrapping_mul(size_of::<*mut Isolate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Isolate;
    }
    rt::operator_new(size) as *mut *mut Isolate
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_23289(
    __n: __element_count,
    __align: usize,
) -> *mut JsonParser_u8_JsonContinuation {
    let size: usize = __n.wrapping_mul(size_of::<JsonParser_u8_JsonContinuation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsonParser_u8_JsonContinuation;
    }
    rt::operator_new(size) as *mut JsonParser_u8_JsonContinuation
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_9ff1e(
    __n: __element_count,
    __align: usize,
) -> *mut JsonParser_u16_JsonContinuation {
    let size: usize = __n.wrapping_mul(size_of::<JsonParser_u16_JsonContinuation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsonParser_u16_JsonContinuation;
    }
    rt::operator_new(size) as *mut JsonParser_u16_JsonContinuation
}

#[inline]
pub unsafe fn __libcpp_allocate_JsonProperty(__n: __element_count, __align: usize) -> *mut JsonProperty {
    let size: usize = __n.wrapping_mul(size_of::<JsonProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsonProperty;
    }
    rt::operator_new(size) as *mut JsonProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_JumpInfo(__n: __element_count, __align: usize) -> *mut JumpOptimizationInfo_JumpInfo {
    let size: usize = __n.wrapping_mul(size_of::<JumpOptimizationInfo_JumpInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JumpOptimizationInfo_JumpInfo;
    }
    rt::operator_new(size) as *mut JumpOptimizationInfo_JumpInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_JumpTableInfoEntry(__n: __element_count, __align: usize) -> *mut JumpTableInfoEntry {
    let size: usize = __n.wrapping_mul(size_of::<JumpTableInfoEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JumpTableInfoEntry;
    }
    rt::operator_new(size) as *mut JumpTableInfoEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_Label_ptr(__n: __element_count, __align: usize) -> *mut *mut Label {
    let size: usize = __n.wrapping_mul(size_of::<*mut Label>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Label;
    }
    rt::operator_new(size) as *mut *mut Label
}

#[inline]
pub unsafe fn __libcpp_allocate_LargePage_ptr(__n: __element_count, __align: usize) -> *mut *mut LargePage {
    let size: usize = __n.wrapping_mul(size_of::<*mut LargePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut LargePage;
    }
    rt::operator_new(size) as *mut *mut LargePage
}

#[inline]
pub unsafe fn __libcpp_allocate_Job_ptr(__n: __element_count, __align: usize) -> *mut *mut LazyCompileDispatcher_Job {
    let size: usize = __n.wrapping_mul(size_of::<*mut LazyCompileDispatcher_Job>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut LazyCompileDispatcher_Job;
    }
    rt::operator_new(size) as *mut *mut LazyCompileDispatcher_Job
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalHeap_ptr(__n: __element_count, __align: usize) -> *mut *mut LocalHeap {
    let size: usize = __n.wrapping_mul(size_of::<*mut LocalHeap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut LocalHeap;
    }
    rt::operator_new(size) as *mut *mut LocalHeap
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Array(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Array {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Array;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Array
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Context(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Context {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Context;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Context
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Message(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Message {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Message>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Message;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Message
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Module(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Module {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Module;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Module
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Name(__n: __element_count, __align: usize) -> *mut LocalUnchecked_Name {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Name;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Name
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Value(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Value {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Value;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Value
}

#[inline]
pub unsafe fn __libcpp_allocate_LogEventListener_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut LogEventListener {
    let size: usize = __n.wrapping_mul(size_of::<*mut LogEventListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut LogEventListener;
    }
    rt::operator_new(size) as *mut *mut LogEventListener
}

#[inline]
pub unsafe fn __libcpp_allocate_MachineRepresentation(
    __n: __element_count,
    __align: usize,
) -> *mut MachineRepresentation {
    let size: usize = __n.wrapping_mul(size_of::<MachineRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MachineRepresentation;
    }
    rt::operator_new(size) as *mut MachineRepresentation
}

#[inline]
pub unsafe fn __libcpp_allocate_MachineType(__n: __element_count, __align: usize) -> *mut MachineType {
    let size: usize = __n.wrapping_mul(size_of::<MachineType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MachineType;
    }
    rt::operator_new(size) as *mut MachineType
}

#[inline]
pub unsafe fn __libcpp_allocate_PooledVirtualMemory(
    __n: __element_count,
    __align: usize,
) -> *mut MemoryPool_PooledVirtualMemory {
    let size: usize = __n.wrapping_mul(size_of::<MemoryPool_PooledVirtualMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryPool_PooledVirtualMemory;
    }
    rt::operator_new(size) as *mut MemoryPool_PooledVirtualMemory
}

#[inline]
pub unsafe fn __libcpp_allocate_MigrationObserver_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut MigrationObserver {
    let size: usize = __n.wrapping_mul(size_of::<*mut MigrationObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut MigrationObserver;
    }
    rt::operator_new(size) as *mut *mut MigrationObserver
}

#[inline]
pub unsafe fn __libcpp_allocate_MutablePage_ptr(__n: __element_count, __align: usize) -> *mut *mut MutablePage {
    let size: usize = __n.wrapping_mul(size_of::<*mut MutablePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut MutablePage;
    }
    rt::operator_new(size) as *mut *mut MutablePage
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_df2fb(
    __n: __element_count,
    __align: usize,
) -> *mut *mut crate::src::heap::normal_page::NormalPage {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::heap::normal_page::NormalPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut crate::src::heap::normal_page::NormalPage;
    }
    rt::operator_new(size) as *mut *mut crate::src::heap::normal_page::NormalPage
}

#[inline]
pub unsafe fn __libcpp_allocate_NumberFormatSpan(__n: __element_count, __align: usize) -> *mut NumberFormatSpan {
    let size: usize = __n.wrapping_mul(size_of::<NumberFormatSpan>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NumberFormatSpan;
    }
    rt::operator_new(size) as *mut NumberFormatSpan
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectData(__n: __element_count, __align: usize) -> *mut ObjectStats_ObjectData {
    let size: usize = __n.wrapping_mul(size_of::<ObjectStats_ObjectData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ObjectStats_ObjectData;
    }
    rt::operator_new(size) as *mut ObjectStats_ObjectData
}

#[inline]
pub unsafe fn __libcpp_allocate_InlinedFunctionHolder(
    __n: __element_count,
    __align: usize,
) -> *mut OptimizedCompilationInfo_InlinedFunctionHolder {
    let size: usize = __n.wrapping_mul(size_of::<OptimizedCompilationInfo_InlinedFunctionHolder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OptimizedCompilationInfo_InlinedFunctionHolder;
    }
    rt::operator_new(size) as *mut OptimizedCompilationInfo_InlinedFunctionHolder
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Declaration___element_count_usize_35_e253b(
    __n: __element_count,
    __align: usize,
) -> *mut ParserBase_Parser_DeclarationParsingResult_Declaration {
    let size: usize = __n.wrapping_mul(size_of::<ParserBase_Parser_DeclarationParsingResult_Declaration>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParserBase_Parser_DeclarationParsingResult_Declaration;
    }
    rt::operator_new(size) as *mut ParserBase_Parser_DeclarationParsingResult_Declaration
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Declaration___element_count_usize_35_73ec9(
    __n: __element_count,
    __align: usize,
) -> *mut ParserBase_PreParser_DeclarationParsingResult_Declaration {
    let size: usize = __n.wrapping_mul(size_of::<ParserBase_PreParser_DeclarationParsingResult_Declaration>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParserBase_PreParser_DeclarationParsingResult_Declaration;
    }
    rt::operator_new(size) as *mut ParserBase_PreParser_DeclarationParsingResult_Declaration
}

#[inline]
pub unsafe fn __libcpp_allocate_PerClientSafepointData(
    __n: __element_count,
    __align: usize,
) -> *mut PerClientSafepointData {
    let size: usize = __n.wrapping_mul(size_of::<PerClientSafepointData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PerClientSafepointData;
    }
    rt::operator_new(size) as *mut PerClientSafepointData
}

#[inline]
pub unsafe fn __libcpp_allocate_PinnedObjectEntry(__n: __element_count, __align: usize) -> *mut PinnedObjectEntry {
    let size: usize = __n.wrapping_mul(size_of::<PinnedObjectEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PinnedObjectEntry;
    }
    rt::operator_new(size) as *mut PinnedObjectEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_PooledPage(__n: __element_count, __align: usize) -> *mut PooledPage {
    let size: usize = __n.wrapping_mul(size_of::<PooledPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PooledPage;
    }
    rt::operator_new(size) as *mut PooledPage
}

#[inline]
pub unsafe fn __libcpp_allocate_Position(__n: __element_count, __align: usize) -> *mut Position {
    let size: usize = __n.wrapping_mul(size_of::<Position>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Position;
    }
    rt::operator_new(size) as *mut Position
}

#[inline]
pub unsafe fn __libcpp_allocate_PrivateMember(__n: __element_count, __align: usize) -> *mut PrivateMember {
    let size: usize = __n.wrapping_mul(size_of::<PrivateMember>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PrivateMember;
    }
    rt::operator_new(size) as *mut PrivateMember
}

#[inline]
pub unsafe fn __libcpp_allocate_ProfileNode_ptr(__n: __element_count, __align: usize) -> *mut *mut ProfileNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ProfileNode;
    }
    rt::operator_new(size) as *mut *mut ProfileNode
}

#[inline]
pub unsafe fn __libcpp_allocate_PropertyDescriptor(__n: __element_count, __align: usize) -> *mut PropertyDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<PropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PropertyDescriptor;
    }
    rt::operator_new(size) as *mut PropertyDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_ExternalPointerRegistryEntry(
    __n: __element_count,
    __align: usize,
) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
    let size: usize = __n.wrapping_mul(size_of::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry;
    }
    rt::operator_new(size) as *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_TrustedPointerRegistryEntry(
    __n: __element_count,
    __align: usize,
) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
    let size: usize = __n.wrapping_mul(size_of::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry;
    }
    rt::operator_new(size) as *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_ReadOnlyPage_ptr(__n: __element_count, __align: usize) -> *mut *mut ReadOnlyPage {
    let size: usize = __n.wrapping_mul(size_of::<*mut ReadOnlyPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ReadOnlyPage;
    }
    rt::operator_new(size) as *mut *mut ReadOnlyPage
}

#[inline]
pub unsafe fn __libcpp_allocate_Scope_ptr(__n: __element_count, __align: usize) -> *mut *mut Scope {
    let size: usize = __n.wrapping_mul(size_of::<*mut Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Scope;
    }
    rt::operator_new(size) as *mut *mut Scope
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Segment___element_count_usize_35_30c18(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentedTable_f810_Segment {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_f810_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentedTable_f810_Segment;
    }
    rt::operator_new(size) as *mut SegmentedTable_f810_Segment
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Segment___element_count_usize_35_300b1(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentedTable_63dc_Segment {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_63dc_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentedTable_63dc_Segment;
    }
    rt::operator_new(size) as *mut SegmentedTable_63dc_Segment
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Segment___element_count_usize_35_0de79(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentedTable_JSDispatchEntry_536870912_Segment {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_JSDispatchEntry_536870912_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentedTable_JSDispatchEntry_536870912_Segment;
    }
    rt::operator_new(size) as *mut SegmentedTable_JSDispatchEntry_536870912_Segment
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Segment___element_count_usize_35_1e8f2(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentedTable_6649_Segment {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_6649_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentedTable_6649_Segment;
    }
    rt::operator_new(size) as *mut SegmentedTable_6649_Segment
}

#[inline]
pub unsafe fn __libcpp_allocate_Stream(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
    let size: usize = __n.wrapping_mul(size_of::<SegmentsIterator_Segment_CompactionResult_Stream>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentsIterator_Segment_CompactionResult_Stream;
    }
    rt::operator_new(size) as *mut SegmentsIterator_Segment_CompactionResult_Stream
}

#[inline]
pub unsafe fn __libcpp_allocate_SerializeEmbedderFieldsCallback(
    __n: __element_count,
    __align: usize,
) -> *mut SerializeEmbedderFieldsCallback {
    let size: usize = __n.wrapping_mul(size_of::<SerializeEmbedderFieldsCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SerializeEmbedderFieldsCallback;
    }
    rt::operator_new(size) as *mut SerializeEmbedderFieldsCallback
}

#[inline]
pub unsafe fn __libcpp_allocate_BackrefLocation(
    __n: __element_count,
    __align: usize,
) -> *mut Serializer_BackrefLocation {
    let size: usize = __n.wrapping_mul(size_of::<Serializer_BackrefLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Serializer_BackrefLocation;
    }
    rt::operator_new(size) as *mut Serializer_BackrefLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_SerializableContext(
    __n: __element_count,
    __align: usize,
) -> *mut SnapshotCreatorImpl_SerializableContext {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotCreatorImpl_SerializableContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SnapshotCreatorImpl_SerializableContext;
    }
    rt::operator_new(size) as *mut SnapshotCreatorImpl_SerializableContext
}

#[inline]
pub unsafe fn __libcpp_allocate_SnapshotData_ptr(__n: __element_count, __align: usize) -> *mut *mut SnapshotData {
    let size: usize = __n.wrapping_mul(size_of::<*mut SnapshotData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut SnapshotData;
    }
    rt::operator_new(size) as *mut *mut SnapshotData
}

#[inline]
pub unsafe fn __libcpp_allocate_SourcePositionInfo(__n: __element_count, __align: usize) -> *mut SourcePositionInfo {
    let size: usize = __n.wrapping_mul(size_of::<SourcePositionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourcePositionInfo;
    }
    rt::operator_new(size) as *mut SourcePositionInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_SourcePositionTuple(
    __n: __element_count,
    __align: usize,
) -> *mut SourcePositionTable_SourcePositionTuple {
    let size: usize = __n.wrapping_mul(size_of::<SourcePositionTable_SourcePositionTuple>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourcePositionTable_SourcePositionTuple;
    }
    rt::operator_new(size) as *mut SourcePositionTable_SourcePositionTuple
}

#[inline]
pub unsafe fn __libcpp_allocate_SourceScopeInfo(__n: __element_count, __align: usize) -> *mut SourceScopeInfo {
    let size: usize = __n.wrapping_mul(size_of::<SourceScopeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourceScopeInfo;
    }
    rt::operator_new(size) as *mut SourceScopeInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_SourceScopeUse(__n: __element_count, __align: usize) -> *mut SourceScopeUse {
    let size: usize = __n.wrapping_mul(size_of::<SourceScopeUse>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourceScopeUse;
    }
    rt::operator_new(size) as *mut SourceScopeUse
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_d094e(
    __n: __element_count,
    __align: usize,
) -> *mut *mut StringForwardingTable_Block {
    let size: usize = __n.wrapping_mul(size_of::<*mut StringForwardingTable_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut StringForwardingTable_Block;
    }
    rt::operator_new(size) as *mut *mut StringForwardingTable_Block
}

#[inline]
pub unsafe fn __libcpp_allocate_ConcurrentMajorSweeper(
    __n: __element_count,
    __align: usize,
) -> *mut Sweeper_ConcurrentMajorSweeper {
    let size: usize = __n.wrapping_mul(size_of::<Sweeper_ConcurrentMajorSweeper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Sweeper_ConcurrentMajorSweeper;
    }
    rt::operator_new(size) as *mut Sweeper_ConcurrentMajorSweeper
}

#[inline]
pub unsafe fn __libcpp_allocate_ConcurrentMinorSweeper(
    __n: __element_count,
    __align: usize,
) -> *mut Sweeper_ConcurrentMinorSweeper {
    let size: usize = __n.wrapping_mul(size_of::<Sweeper_ConcurrentMinorSweeper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Sweeper_ConcurrentMinorSweeper;
    }
    rt::operator_new(size) as *mut Sweeper_ConcurrentMinorSweeper
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_Context(__n: __element_count, __align: usize) -> *mut Tagged_Context {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_Context;
    }
    rt::operator_new(size) as *mut Tagged_Context
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_HeapObject(__n: __element_count, __align: usize) -> *mut Tagged_HeapObject {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_HeapObject;
    }
    rt::operator_new(size) as *mut Tagged_HeapObject
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_Map(__n: __element_count, __align: usize) -> *mut Tagged_Map {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_Map;
    }
    rt::operator_new(size) as *mut Tagged_Map
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_Object(__n: __element_count, __align: usize) -> *mut Tagged_Object {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_Object;
    }
    rt::operator_new(size) as *mut Tagged_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_SharedFunctionInfo(
    __n: __element_count,
    __align: usize,
) -> *mut Tagged_SharedFunctionInfo {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_SharedFunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_SharedFunctionInfo;
    }
    rt::operator_new(size) as *mut Tagged_SharedFunctionInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_String_(__n: __element_count, __align: usize) -> *mut Tagged_String_ {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_String_;
    }
    rt::operator_new(size) as *mut Tagged_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_WeakArrayList(
    __n: __element_count,
    __align: usize,
) -> *mut Tagged_WeakArrayList {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_WeakArrayList>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_WeakArrayList;
    }
    rt::operator_new(size) as *mut Tagged_WeakArrayList
}

#[inline]
pub unsafe fn __libcpp_allocate_TaggedImpl_1_usize(__n: __element_count, __align: usize) -> *mut TaggedImpl_1_usize {
    let size: usize = __n.wrapping_mul(size_of::<TaggedImpl_1_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TaggedImpl_1_usize;
    }
    rt::operator_new(size) as *mut TaggedImpl_1_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_TracedNodeBlock_ptr(__n: __element_count, __align: usize) -> *mut *mut TracedNodeBlock {
    let size: usize = __n.wrapping_mul(size_of::<*mut TracedNodeBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TracedNodeBlock;
    }
    rt::operator_new(size) as *mut *mut TracedNodeBlock
}

#[inline]
pub unsafe fn __libcpp_allocate_iterator(__n: __element_count, __align: usize) -> *mut TranslatedFrame_iterator {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedFrame_iterator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TranslatedFrame_iterator;
    }
    rt::operator_new(size) as *mut TranslatedFrame_iterator
}

#[inline]
pub unsafe fn __libcpp_allocate_TranslatedFrame(__n: __element_count, __align: usize) -> *mut TranslatedFrame {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TranslatedFrame;
    }
    rt::operator_new(size) as *mut TranslatedFrame
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectPosition(
    __n: __element_count,
    __align: usize,
) -> *mut TranslatedState_ObjectPosition {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedState_ObjectPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TranslatedState_ObjectPosition;
    }
    rt::operator_new(size) as *mut TranslatedState_ObjectPosition
}

#[inline]
pub unsafe fn __libcpp_allocate_TranslatedValue(__n: __element_count, __align: usize) -> *mut TranslatedValue {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TranslatedValue;
    }
    rt::operator_new(size) as *mut TranslatedValue
}

#[inline]
pub unsafe fn __libcpp_allocate_TrustedPointerTableEntry_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut TrustedPointerTableEntry {
    let size: usize = __n.wrapping_mul(size_of::<*mut TrustedPointerTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TrustedPointerTableEntry;
    }
    rt::operator_new(size) as *mut *mut TrustedPointerTableEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_TurbofanCompilationJob_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut *mut TurbofanCompilationJob {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut TurbofanCompilationJob;
    }
    rt::operator_new(size) as *mut *mut *mut TurbofanCompilationJob
}

#[inline]
pub unsafe fn __libcpp_allocate_TurbofanCompilationJob_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut TurbofanCompilationJob {
    let size: usize = __n.wrapping_mul(size_of::<*mut TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TurbofanCompilationJob;
    }
    rt::operator_new(size) as *mut *mut TurbofanCompilationJob
}

#[inline]
pub unsafe fn __libcpp_allocate_TypedSlot(__n: __element_count, __align: usize) -> *mut TypedSlots_TypedSlot {
    let size: usize = __n.wrapping_mul(size_of::<TypedSlots_TypedSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypedSlots_TypedSlot;
    }
    rt::operator_new(size) as *mut TypedSlots_TypedSlot
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_cfcf3(
    __n: __element_count,
    __align: usize,
) -> *mut Utf8ExternalStreamingStream_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<Utf8ExternalStreamingStream_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Utf8ExternalStreamingStream_Chunk;
    }
    rt::operator_new(size) as *mut Utf8ExternalStreamingStream_Chunk
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_d69fa(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Variable {
    let size: usize = __n.wrapping_mul(size_of::<*mut Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Variable;
    }
    rt::operator_new(size) as *mut *mut Variable
}

#[inline]
pub unsafe fn __libcpp_allocate_VirtualMemory(__n: __element_count, __align: usize) -> *mut VirtualMemory {
    let size: usize = __n.wrapping_mul(size_of::<VirtualMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut VirtualMemory;
    }
    rt::operator_new(size) as *mut VirtualMemory
}

#[inline]
pub unsafe fn __libcpp_allocate_MarkingItem(
    __n: __element_count,
    __align: usize,
) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    let size: usize = __n.wrapping_mul(size_of::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem;
    }
    rt::operator_new(size) as *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem
}

#[inline]
pub unsafe fn __libcpp_allocate_Zone_ptr(__n: __element_count, __align: usize) -> *mut *mut Zone {
    let size: usize = __n.wrapping_mul(size_of::<*mut Zone>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Zone;
    }
    rt::operator_new(size) as *mut *mut Zone
}

#[inline]
pub unsafe fn __libcpp_allocate_BaselineCompilerTask(
    __n: __element_count,
    __align: usize,
) -> *mut BaselineCompilerTask {
    let size: usize = __n.wrapping_mul(size_of::<BaselineCompilerTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BaselineCompilerTask;
    }
    rt::operator_new(size) as *mut BaselineCompilerTask
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_fc06f(
    __n: __element_count,
    __align: usize,
) -> *mut WasmIntoJSInlinerImpl_Value {
    let size: usize = __n.wrapping_mul(size_of::<WasmIntoJSInlinerImpl_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmIntoJSInlinerImpl_Value;
    }
    rt::operator_new(size) as *mut WasmIntoJSInlinerImpl_Value
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_28a59(
    __n: __element_count,
    __align: usize,
) -> *mut *mut crate::src::compiler::schedule::BasicBlock {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::compiler::schedule::BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut crate::src::compiler::schedule::BasicBlock;
    }
    rt::operator_new(size) as *mut *mut crate::src::compiler::schedule::BasicBlock
}

#[inline]
pub unsafe fn __libcpp_allocate_CaseInfo(__n: __element_count, __align: usize) -> *mut CaseInfo {
    let size: usize = __n.wrapping_mul(size_of::<CaseInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CaseInfo;
    }
    rt::operator_new(size) as *mut CaseInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_e4b4(
    __n: __element_count,
    __align: usize,
) -> *mut *mut CodeAssemblerExceptionHandlerLabel {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeAssemblerExceptionHandlerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut CodeAssemblerExceptionHandlerLabel;
    }
    rt::operator_new(size) as *mut *mut CodeAssemblerExceptionHandlerLabel
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Edge___element_count_usize_35_48146(
    __n: __element_count,
    __align: usize,
) -> *mut Edge {
    let size: usize = __n.wrapping_mul(size_of::<Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Edge;
    }
    rt::operator_new(size) as *mut Edge
}

#[inline]
pub unsafe fn __libcpp_allocate_InstructionOperand(__n: __element_count, __align: usize) -> *mut InstructionOperand {
    let size: usize = __n.wrapping_mul(size_of::<InstructionOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstructionOperand;
    }
    rt::operator_new(size) as *mut InstructionOperand
}

#[inline]
pub unsafe fn __libcpp_allocate_ScheduleGraphNode_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut InstructionScheduler_ScheduleGraphNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut InstructionScheduler_ScheduleGraphNode;
    }
    rt::operator_new(size) as *mut *mut InstructionScheduler_ScheduleGraphNode
}

#[inline]
pub unsafe fn __libcpp_allocate_MapRef(__n: __element_count, __align: usize) -> *mut MapRef {
    let size: usize = __n.wrapping_mul(size_of::<MapRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MapRef;
    }
    rt::operator_new(size) as *mut MapRef
}

#[inline]
pub unsafe fn __libcpp_allocate_MoveOperands_ptr(__n: __element_count, __align: usize) -> *mut *mut MoveOperands {
    let size: usize = __n.wrapping_mul(size_of::<*mut MoveOperands>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut MoveOperands;
    }
    rt::operator_new(size) as *mut *mut MoveOperands
}

#[inline]
pub unsafe fn __libcpp_allocate_Node_ptr_ptr(__n: __element_count, __align: usize) -> *mut *mut *mut Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut Node;
    }
    rt::operator_new(size) as *mut *mut *mut Node
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_1a9dc(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Node;
    }
    rt::operator_new(size) as *mut *mut Node
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Type___element_count_usize_35_bf0f7(
    __n: __element_count,
    __align: usize,
) -> *mut Type {
    let size: usize = __n.wrapping_mul(size_of::<Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Type;
    }
    rt::operator_new(size) as *mut Type
}

#[inline]
pub unsafe fn __libcpp_allocate_StatsScope_ptr(__n: __element_count, __align: usize) -> *mut *mut ZoneStats_StatsScope {
    let size: usize = __n.wrapping_mul(size_of::<*mut ZoneStats_StatsScope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ZoneStats_StatsScope;
    }
    rt::operator_new(size) as *mut *mut ZoneStats_StatsScope
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_9610f(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Block {
    let size: usize = __n.wrapping_mul(size_of::<*mut Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Block;
    }
    rt::operator_new(size) as *mut *mut Block
}

#[inline]
pub unsafe fn __libcpp_allocate_Instr(__n: __element_count, __align: usize) -> *mut FrameStateData_Instr {
    let size: usize = __n.wrapping_mul(size_of::<FrameStateData_Instr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FrameStateData_Instr;
    }
    rt::operator_new(size) as *mut FrameStateData_Instr
}

#[inline]
pub unsafe fn __libcpp_allocate_GeneratorSplitEdge(
    __n: __element_count,
    __align: usize,
) -> *mut GraphBuildingNodeProcessor_GeneratorSplitEdge {
    let size: usize = __n.wrapping_mul(size_of::<GraphBuildingNodeProcessor_GeneratorSplitEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GraphBuildingNodeProcessor_GeneratorSplitEdge;
    }
    rt::operator_new(size) as *mut GraphBuildingNodeProcessor_GeneratorSplitEdge
}

#[inline]
pub unsafe fn __libcpp_allocate_MemoryRepresentation(
    __n: __element_count,
    __align: usize,
) -> *mut MemoryRepresentation {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryRepresentation;
    }
    rt::operator_new(size) as *mut MemoryRepresentation
}

#[inline]
pub unsafe fn __libcpp_allocate_OpIndex(__n: __element_count, __align: usize) -> *mut OpIndex {
    let size: usize = __n.wrapping_mul(size_of::<OpIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OpIndex;
    }
    rt::operator_new(size) as *mut OpIndex
}

#[inline]
pub unsafe fn __libcpp_allocate_RegisterRepresentation(
    __n: __element_count,
    __align: usize,
) -> *mut RegisterRepresentation {
    let size: usize = __n.wrapping_mul(size_of::<RegisterRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegisterRepresentation;
    }
    rt::operator_new(size) as *mut RegisterRepresentation
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Snapshot___element_count_usize_35_a6697(
    __n: __element_count,
    __align: usize,
) -> *mut FieldValuesTable_Snapshot {
    let size: usize = __n.wrapping_mul(size_of::<FieldValuesTable_Snapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FieldValuesTable_Snapshot;
    }
    rt::operator_new(size) as *mut FieldValuesTable_Snapshot
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Snapshot___element_count_usize_35_2ce3b(
    __n: __element_count,
    __align: usize,
) -> *mut SnapshotTable_ValueType_Snapshot {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotTable_ValueType_Snapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SnapshotTable_ValueType_Snapshot;
    }
    rt::operator_new(size) as *mut SnapshotTable_ValueType_Snapshot
}

#[inline]
pub unsafe fn __libcpp_allocate_Case(__n: __element_count, __align: usize) -> *mut SwitchOp_Case {
    let size: usize = __n.wrapping_mul(size_of::<SwitchOp_Case>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SwitchOp_Case;
    }
    rt::operator_new(size) as *mut SwitchOp_Case
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Type___element_count_usize_35_7e0af(
    __n: __element_count,
    __align: usize,
) -> *mut crate::src::compiler::turboshaft::types::Type {
    let size: usize = __n.wrapping_mul(size_of::<crate::src::compiler::turboshaft::types::Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut crate::src::compiler::turboshaft::types::Type;
    }
    rt::operator_new(size) as *mut crate::src::compiler::turboshaft::types::Type
}

#[inline]
pub unsafe fn __libcpp_allocate_V_BigInt(__n: __element_count, __align: usize) -> *mut V_BigInt {
    let size: usize = __n.wrapping_mul(size_of::<V_BigInt>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_BigInt;
    }
    rt::operator_new(size) as *mut V_BigInt
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Boolean(__n: __element_count, __align: usize) -> *mut V_Boolean {
    let size: usize = __n.wrapping_mul(size_of::<V_Boolean>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Boolean;
    }
    rt::operator_new(size) as *mut V_Boolean
}

#[inline]
pub unsafe fn __libcpp_allocate_V_HeapObject(__n: __element_count, __align: usize) -> *mut V_HeapObject {
    let size: usize = __n.wrapping_mul(size_of::<V_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_HeapObject;
    }
    rt::operator_new(size) as *mut V_HeapObject
}

#[inline]
pub unsafe fn __libcpp_allocate_V_InternalizedString(
    __n: __element_count,
    __align: usize,
) -> *mut V_InternalizedString {
    let size: usize = __n.wrapping_mul(size_of::<V_InternalizedString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_InternalizedString;
    }
    rt::operator_new(size) as *mut V_InternalizedString
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Map(__n: __element_count, __align: usize) -> *mut V_Map {
    let size: usize = __n.wrapping_mul(size_of::<V_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Map;
    }
    rt::operator_new(size) as *mut V_Map
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Object(__n: __element_count, __align: usize) -> *mut V_Object {
    let size: usize = __n.wrapping_mul(size_of::<V_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Object;
    }
    rt::operator_new(size) as *mut V_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Smi(__n: __element_count, __align: usize) -> *mut V_Smi {
    let size: usize = __n.wrapping_mul(size_of::<V_Smi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Smi;
    }
    rt::operator_new(size) as *mut V_Smi
}

#[inline]
pub unsafe fn __libcpp_allocate_V_String_(__n: __element_count, __align: usize) -> *mut V_String_ {
    let size: usize = __n.wrapping_mul(size_of::<V_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_String_;
    }
    rt::operator_new(size) as *mut V_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_b7bf(__n: __element_count, __align: usize) -> *mut V_4d42 {
    let size: usize = __n.wrapping_mul(size_of::<V_4d42>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_4d42;
    }
    rt::operator_new(size) as *mut V_4d42
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Union_HeapNumber_Undefined(
    __n: __element_count,
    __align: usize,
) -> *mut V_Union_HeapNumber_Undefined {
    let size: usize = __n.wrapping_mul(size_of::<V_Union_HeapNumber_Undefined>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Union_HeapNumber_Undefined;
    }
    rt::operator_new(size) as *mut V_Union_HeapNumber_Undefined
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Union_Smi_HeapNumber_Undefined(
    __n: __element_count,
    __align: usize,
) -> *mut V_Union_Smi_HeapNumber_Undefined {
    let size: usize = __n.wrapping_mul(size_of::<V_Union_Smi_HeapNumber_Undefined>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Union_Smi_HeapNumber_Undefined;
    }
    rt::operator_new(size) as *mut V_Union_Smi_HeapNumber_Undefined
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Number(__n: __element_count, __align: usize) -> *mut V_Number {
    let size: usize = __n.wrapping_mul(size_of::<V_Number>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Number;
    }
    rt::operator_new(size) as *mut V_Number
}

#[inline]
pub unsafe fn __libcpp_allocate_V_WasmFuncRef(__n: __element_count, __align: usize) -> *mut V_WasmFuncRef {
    let size: usize = __n.wrapping_mul(size_of::<V_WasmFuncRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_WasmFuncRef;
    }
    rt::operator_new(size) as *mut V_WasmFuncRef
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Any(__n: __element_count, __align: usize) -> *mut V_Any {
    let size: usize = __n.wrapping_mul(size_of::<V_Any>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Any;
    }
    rt::operator_new(size) as *mut V_Any
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Float64(__n: __element_count, __align: usize) -> *mut V_Float64 {
    let size: usize = __n.wrapping_mul(size_of::<V_Float64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Float64;
    }
    rt::operator_new(size) as *mut V_Float64
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Word32(__n: __element_count, __align: usize) -> *mut V_Word32 {
    let size: usize = __n.wrapping_mul(size_of::<V_Word32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Word32;
    }
    rt::operator_new(size) as *mut V_Word32
}

#[inline]
pub unsafe fn __libcpp_allocate_V_Word64(__n: __element_count, __align: usize) -> *mut V_Word64 {
    let size: usize = __n.wrapping_mul(size_of::<V_Word64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V_Word64;
    }
    rt::operator_new(size) as *mut V_Word64
}

#[inline]
pub unsafe fn __libcpp_allocate_DeinterleaveLoadCandidate(
    __n: __element_count,
    __align: usize,
) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_DeinterleaveLoadCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate;
    }
    rt::operator_new(size) as *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate
}

#[inline]
pub unsafe fn __libcpp_allocate_DotCandidate(
    __n: __element_count,
    __align: usize,
) -> *mut WasmShuffleAnalyzer_DotCandidate {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_DotCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmShuffleAnalyzer_DotCandidate;
    }
    rt::operator_new(size) as *mut WasmShuffleAnalyzer_DotCandidate
}

#[inline]
pub unsafe fn __libcpp_allocate_NarrowShuffleCandidate(
    __n: __element_count,
    __align: usize,
) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_NarrowShuffleCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmShuffleAnalyzer_NarrowShuffleCandidate;
    }
    rt::operator_new(size) as *mut WasmShuffleAnalyzer_NarrowShuffleCandidate
}

#[inline]
pub unsafe fn __libcpp_allocate_Move(
    __n: __element_count,
    __align: usize,
) -> *mut ExceptionHandlerTrampolineBuilder_Move {
    let size: usize = __n.wrapping_mul(size_of::<ExceptionHandlerTrampolineBuilder_Move>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExceptionHandlerTrampolineBuilder_Move;
    }
    rt::operator_new(size) as *mut ExceptionHandlerTrampolineBuilder_Move
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_8c302(
    __n: __element_count,
    __align: usize,
) -> *mut *mut BasicBlock {
    let size: usize = __n.wrapping_mul(size_of::<*mut BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut BasicBlock;
    }
    rt::operator_new(size) as *mut *mut BasicBlock
}

#[inline]
pub unsafe fn __libcpp_allocate_ControlNode_ptr(__n: __element_count, __align: usize) -> *mut *mut ControlNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut ControlNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ControlNode;
    }
    rt::operator_new(size) as *mut *mut ControlNode
}

#[inline]
pub unsafe fn __libcpp_allocate_DeferredCodeInfo_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut DeferredCodeInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut DeferredCodeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut DeferredCodeInfo;
    }
    rt::operator_new(size) as *mut *mut DeferredCodeInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_EagerDeoptInfo_ptr(__n: __element_count, __align: usize) -> *mut *mut EagerDeoptInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut EagerDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut EagerDeoptInfo;
    }
    rt::operator_new(size) as *mut *mut EagerDeoptInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_StackEntry(
    __n: __element_count,
    __align: usize,
) -> *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry {
    let size: usize = __n.wrapping_mul(size_of::<HAMT_ValueNode_ptr_Range_Iterator__StackEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry;
    }
    rt::operator_new(size) as *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_fdb9b(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_58f6_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_58f6_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_58f6_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_58f6_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f8f5e(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_58f6_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_58f6_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_58f6_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_58f6_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cf323(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_0f6e_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_0f6e_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_0f6e_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_0f6e_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_0f457(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_0f6e_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_0f6e_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_0f6e_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_6043f(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_AvailableExpression_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_u32_AvailableExpression_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_u32_AvailableExpression_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f07a1(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_AvailableExpression_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_03f05(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_PropertyKey_959f_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_PropertyKey_959f_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_PropertyKey_959f_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_44dec(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_PropertyKey_959f_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cee2c(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27f9a(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_46194(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_97c06(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase
}

#[inline]
pub unsafe fn __libcpp_allocate_LazyDeoptInfo_ptr(__n: __element_count, __align: usize) -> *mut *mut LazyDeoptInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut LazyDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut LazyDeoptInfo;
    }
    rt::operator_new(size) as *mut *mut LazyDeoptInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_LoopUsedNodes(
    __n: __element_count,
    __align: usize,
) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
    let size: usize = __n.wrapping_mul(size_of::<LiveRangeAndNextUseProcessor_LoopUsedNodes>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LiveRangeAndNextUseProcessor_LoopUsedNodes;
    }
    rt::operator_new(size) as *mut LiveRangeAndNextUseProcessor_LoopUsedNodes
}

#[inline]
pub unsafe fn __libcpp_allocate_UntaggingKind(
    __n: __element_count,
    __align: usize,
) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
    let size: usize = __n.wrapping_mul(size_of::<MaglevPhiRepresentationSelector_UntaggingKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MaglevPhiRepresentationSelector_UntaggingKind;
    }
    rt::operator_new(size) as *mut MaglevPhiRepresentationSelector_UntaggingKind
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_a0ba8(
    __n: __element_count,
    __align: usize,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::maglev::maglev_ir::Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut crate::src::maglev::maglev_ir::Node;
    }
    rt::operator_new(size) as *mut *mut crate::src::maglev::maglev_ir::Node
}

#[inline]
pub unsafe fn __libcpp_allocate_NodeBase_ptr(__n: __element_count, __align: usize) -> *mut *mut NodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut NodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut NodeBase;
    }
    rt::operator_new(size) as *mut *mut NodeBase
}

#[inline]
pub unsafe fn __libcpp_allocate_SpillSlotInfo(
    __n: __element_count,
    __align: usize,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    let size: usize = __n.wrapping_mul(size_of::<StraightForwardRegisterAllocator_SpillSlotInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StraightForwardRegisterAllocator_SpillSlotInfo;
    }
    rt::operator_new(size) as *mut StraightForwardRegisterAllocator_SpillSlotInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_004a8(
    __n: __element_count,
    __align: usize,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    let size: usize = __n.wrapping_mul(size_of::<*mut SubgraphBase_3fd1_Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut SubgraphBase_3fd1_Variable;
    }
    rt::operator_new(size) as *mut *mut SubgraphBase_3fd1_Variable
}

#[inline]
pub unsafe fn __libcpp_allocate_ValueNode_ptr(__n: __element_count, __align: usize) -> *mut *mut ValueNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut ValueNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ValueNode;
    }
    rt::operator_new(size) as *mut *mut ValueNode
}

#[inline]
pub unsafe fn __libcpp_allocate_VirtualObject_ptr(__n: __element_count, __align: usize) -> *mut *mut VirtualObject {
    let size: usize = __n.wrapping_mul(size_of::<*mut VirtualObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut VirtualObject;
    }
    rt::operator_new(size) as *mut *mut VirtualObject
}

#[inline]
pub unsafe fn __libcpp_allocate_BytecodeArgument(__n: __element_count, __align: usize) -> *mut BytecodeArgument {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgument>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BytecodeArgument;
    }
    rt::operator_new(size) as *mut BytecodeArgument
}

#[inline]
pub unsafe fn __libcpp_allocate_BytecodeArgumentCheck(
    __n: __element_count,
    __align: usize,
) -> *mut BytecodeArgumentCheck {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgumentCheck>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BytecodeArgumentCheck;
    }
    rt::operator_new(size) as *mut BytecodeArgumentCheck
}

#[inline]
pub unsafe fn __libcpp_allocate_BytecodeArgumentMapping(
    __n: __element_count,
    __align: usize,
) -> *mut BytecodeArgumentMapping {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgumentMapping>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BytecodeArgumentMapping;
    }
    rt::operator_new(size) as *mut BytecodeArgumentMapping
}

#[inline]
pub unsafe fn __libcpp_allocate_CharacterRange(__n: __element_count, __align: usize) -> *mut CharacterRange {
    let size: usize = __n.wrapping_mul(size_of::<CharacterRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CharacterRange;
    }
    rt::operator_new(size) as *mut CharacterRange
}

#[inline]
pub unsafe fn __libcpp_allocate_BigUnit(__n: __element_count, __align: usize) -> *mut CompilationUnitQueues_BigUnit {
    let size: usize = __n.wrapping_mul(size_of::<CompilationUnitQueues_BigUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CompilationUnitQueues_BigUnit;
    }
    rt::operator_new(size) as *mut CompilationUnitQueues_BigUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_NonblockingPriorityUnit(
    __n: __element_count,
    __align: usize,
) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
    let size: usize = __n.wrapping_mul(size_of::<CompilationUnitQueues_NonblockingPriorityUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CompilationUnitQueues_NonblockingPriorityUnit;
    }
    rt::operator_new(size) as *mut CompilationUnitQueues_NonblockingPriorityUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_EntryBuilder(
    __n: __element_count,
    __align: usize,
) -> *mut DebugSideTableBuilder_EntryBuilder {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTableBuilder_EntryBuilder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugSideTableBuilder_EntryBuilder;
    }
    rt::operator_new(size) as *mut DebugSideTableBuilder_EntryBuilder
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_d8919(
    __n: __element_count,
    __align: usize,
) -> *mut Value {
    let size: usize = __n.wrapping_mul(size_of::<Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Value;
    }
    rt::operator_new(size) as *mut Value
}

#[inline]
pub unsafe fn __libcpp_allocate_WeakScriptHandle(__n: __element_count, __align: usize) -> *mut WeakScriptHandle {
    let size: usize = __n.wrapping_mul(size_of::<WeakScriptHandle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WeakScriptHandle;
    }
    rt::operator_new(size) as *mut WeakScriptHandle
}

#[inline]
pub unsafe fn __libcpp_allocate_NameMap(__n: __element_count, __align: usize) -> *mut NameMap {
    let size: usize = __n.wrapping_mul(size_of::<NameMap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NameMap;
    }
    rt::operator_new(size) as *mut NameMap
}

#[inline]
pub unsafe fn __libcpp_allocate_CallTarget(__n: __element_count, __align: usize) -> *mut CallTarget {
    let size: usize = __n.wrapping_mul(size_of::<CallTarget>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CallTarget;
    }
    rt::operator_new(size) as *mut CallTarget
}

#[inline]
pub unsafe fn __libcpp_allocate_CanonicalTypeIndex(__n: __element_count, __align: usize) -> *mut CanonicalTypeIndex {
    let size: usize = __n.wrapping_mul(size_of::<CanonicalTypeIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CanonicalTypeIndex;
    }
    rt::operator_new(size) as *mut CanonicalTypeIndex
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_54585(
    __n: __element_count,
    __align: usize,
) -> *mut ConstantExpressionInterface_Value {
    let size: usize = __n.wrapping_mul(size_of::<ConstantExpressionInterface_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ConstantExpressionInterface_Value;
    }
    rt::operator_new(size) as *mut ConstantExpressionInterface_Value
}

#[inline]
pub unsafe fn __libcpp_allocate_CustomSectionOffset(__n: __element_count, __align: usize) -> *mut CustomSectionOffset {
    let size: usize = __n.wrapping_mul(size_of::<CustomSectionOffset>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CustomSectionOffset;
    }
    rt::operator_new(size) as *mut CustomSectionOffset
}

#[inline]
pub unsafe fn __libcpp_allocate_CachedDebuggingCode(
    __n: __element_count,
    __align: usize,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    let size: usize = __n.wrapping_mul(size_of::<DebugInfoImpl_CachedDebuggingCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugInfoImpl_CachedDebuggingCode;
    }
    rt::operator_new(size) as *mut DebugInfoImpl_CachedDebuggingCode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_c5b9f(
    __n: __element_count,
    __align: usize,
) -> *mut DebugSideTable_Entry_Value {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTable_Entry_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugSideTable_Entry_Value;
    }
    rt::operator_new(size) as *mut DebugSideTable_Entry_Value
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Entry___element_count_usize_35_d7eb6(
    __n: __element_count,
    __align: usize,
) -> *mut DebugSideTable_Entry {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTable_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugSideTable_Entry;
    }
    rt::operator_new(size) as *mut DebugSideTable_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_DeserializationUnit(__n: __element_count, __align: usize) -> *mut DeserializationUnit {
    let size: usize = __n.wrapping_mul(size_of::<DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DeserializationUnit;
    }
    rt::operator_new(size) as *mut DeserializationUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_GlobalTraceEntry(__n: __element_count, __align: usize) -> *mut GlobalTraceEntry {
    let size: usize = __n.wrapping_mul(size_of::<GlobalTraceEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GlobalTraceEntry;
    }
    rt::operator_new(size) as *mut GlobalTraceEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_InliningTree_ptr(__n: __element_count, __align: usize) -> *mut *mut InliningTree {
    let size: usize = __n.wrapping_mul(size_of::<*mut InliningTree>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut InliningTree;
    }
    rt::operator_new(size) as *mut *mut InliningTree
}

#[inline]
pub unsafe fn __libcpp_allocate_LabelInfo(__n: __element_count, __align: usize) -> *mut LabelInfo {
    let size: usize = __n.wrapping_mul(size_of::<LabelInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LabelInfo;
    }
    rt::operator_new(size) as *mut LabelInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_LiftoffRegister(__n: __element_count, __align: usize) -> *mut LiftoffRegister {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffRegister>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LiftoffRegister;
    }
    rt::operator_new(size) as *mut LiftoffRegister
}

#[inline]
pub unsafe fn __libcpp_allocate_Slot(__n: __element_count, __align: usize) -> *mut LiftoffStackSlots_Slot {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffStackSlots_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LiftoffStackSlots_Slot;
    }
    rt::operator_new(size) as *mut LiftoffStackSlots_Slot
}

#[inline]
pub unsafe fn __libcpp_allocate_LiftoffVarState(__n: __element_count, __align: usize) -> *mut LiftoffVarState {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffVarState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LiftoffVarState;
    }
    rt::operator_new(size) as *mut LiftoffVarState
}

#[inline]
pub unsafe fn __libcpp_allocate_MemoryTraceEntry(__n: __element_count, __align: usize) -> *mut MemoryTraceEntry {
    let size: usize = __n.wrapping_mul(size_of::<MemoryTraceEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryTraceEntry;
    }
    rt::operator_new(size) as *mut MemoryTraceEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_ModuleTypeIndex(__n: __element_count, __align: usize) -> *mut ModuleTypeIndex {
    let size: usize = __n.wrapping_mul(size_of::<ModuleTypeIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ModuleTypeIndex;
    }
    rt::operator_new(size) as *mut ModuleTypeIndex
}

#[inline]
pub unsafe fn __libcpp_allocate_Line(__n: __element_count, __align: usize) -> *mut MultiLineStringBuilder_Line {
    let size: usize = __n.wrapping_mul(size_of::<MultiLineStringBuilder_Line>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MultiLineStringBuilder_Line;
    }
    rt::operator_new(size) as *mut MultiLineStringBuilder_Line
}

#[inline]
pub unsafe fn __libcpp_allocate_CodeSpaceData(__n: __element_count, __align: usize) -> *mut NativeModule_CodeSpaceData {
    let size: usize = __n.wrapping_mul(size_of::<NativeModule_CodeSpaceData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NativeModule_CodeSpaceData;
    }
    rt::operator_new(size) as *mut NativeModule_CodeSpaceData
}

#[inline]
pub unsafe fn __libcpp_allocate_RecGroup(__n: __element_count, __align: usize) -> *mut OffsetsProvider_RecGroup {
    let size: usize = __n.wrapping_mul(size_of::<OffsetsProvider_RecGroup>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OffsetsProvider_RecGroup;
    }
    rt::operator_new(size) as *mut OffsetsProvider_RecGroup
}

#[inline]
pub unsafe fn __libcpp_allocate_RefTypeKind(__n: __element_count, __align: usize) -> *mut RefTypeKind {
    let size: usize = __n.wrapping_mul(size_of::<RefTypeKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RefTypeKind;
    }
    rt::operator_new(size) as *mut RefTypeKind
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeDefinition(__n: __element_count, __align: usize) -> *mut TypeDefinition {
    let size: usize = __n.wrapping_mul(size_of::<TypeDefinition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypeDefinition;
    }
    rt::operator_new(size) as *mut TypeDefinition
}

#[inline]
pub unsafe fn __libcpp_allocate_UnpublishedWasmCode(__n: __element_count, __align: usize) -> *mut UnpublishedWasmCode {
    let size: usize = __n.wrapping_mul(size_of::<UnpublishedWasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut UnpublishedWasmCode;
    }
    rt::operator_new(size) as *mut UnpublishedWasmCode
}

#[inline]
pub unsafe fn __libcpp_allocate_ValueType(__n: __element_count, __align: usize) -> *mut ValueType {
    let size: usize = __n.wrapping_mul(size_of::<ValueType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ValueType;
    }
    rt::operator_new(size) as *mut ValueType
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmCode_ptr(__n: __element_count, __align: usize) -> *mut *mut WasmCode {
    let size: usize = __n.wrapping_mul(size_of::<*mut WasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WasmCode;
    }
    rt::operator_new(size) as *mut *mut WasmCode
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmCompilationResult(
    __n: __element_count,
    __align: usize,
) -> *mut WasmCompilationResult {
    let size: usize = __n.wrapping_mul(size_of::<WasmCompilationResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmCompilationResult;
    }
    rt::operator_new(size) as *mut WasmCompilationResult
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmCompilationUnit(__n: __element_count, __align: usize) -> *mut WasmCompilationUnit {
    let size: usize = __n.wrapping_mul(size_of::<WasmCompilationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmCompilationUnit;
    }
    rt::operator_new(size) as *mut WasmCompilationUnit
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmDataSegment(__n: __element_count, __align: usize) -> *mut WasmDataSegment {
    let size: usize = __n.wrapping_mul(size_of::<WasmDataSegment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmDataSegment;
    }
    rt::operator_new(size) as *mut WasmDataSegment
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmElemSegment(__n: __element_count, __align: usize) -> *mut WasmElemSegment {
    let size: usize = __n.wrapping_mul(size_of::<WasmElemSegment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmElemSegment;
    }
    rt::operator_new(size) as *mut WasmElemSegment
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmExport(__n: __element_count, __align: usize) -> *mut WasmExport {
    let size: usize = __n.wrapping_mul(size_of::<WasmExport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmExport;
    }
    rt::operator_new(size) as *mut WasmExport
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmFunction(__n: __element_count, __align: usize) -> *mut WasmFunction {
    let size: usize = __n.wrapping_mul(size_of::<WasmFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmFunction;
    }
    rt::operator_new(size) as *mut WasmFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmFunctionBuilder_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut WasmFunctionBuilder {
    let size: usize = __n.wrapping_mul(size_of::<*mut WasmFunctionBuilder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WasmFunctionBuilder;
    }
    rt::operator_new(size) as *mut *mut WasmFunctionBuilder
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmGlobal(__n: __element_count, __align: usize) -> *mut WasmGlobal {
    let size: usize = __n.wrapping_mul(size_of::<WasmGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmGlobal;
    }
    rt::operator_new(size) as *mut WasmGlobal
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmImport(__n: __element_count, __align: usize) -> *mut WasmImport {
    let size: usize = __n.wrapping_mul(size_of::<WasmImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmImport;
    }
    rt::operator_new(size) as *mut WasmImport
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmInitExpr(__n: __element_count, __align: usize) -> *mut WasmInitExpr {
    let size: usize = __n.wrapping_mul(size_of::<WasmInitExpr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmInitExpr;
    }
    rt::operator_new(size) as *mut WasmInitExpr
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmMemory(__n: __element_count, __align: usize) -> *mut WasmMemory {
    let size: usize = __n.wrapping_mul(size_of::<WasmMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmMemory;
    }
    rt::operator_new(size) as *mut WasmMemory
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmStringRefLiteral(
    __n: __element_count,
    __align: usize,
) -> *mut WasmStringRefLiteral {
    let size: usize = __n.wrapping_mul(size_of::<WasmStringRefLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmStringRefLiteral;
    }
    rt::operator_new(size) as *mut WasmStringRefLiteral
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmTable(__n: __element_count, __align: usize) -> *mut WasmTable {
    let size: usize = __n.wrapping_mul(size_of::<WasmTable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmTable;
    }
    rt::operator_new(size) as *mut WasmTable
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmTag(__n: __element_count, __align: usize) -> *mut WasmTag {
    let size: usize = __n.wrapping_mul(size_of::<WasmTag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmTag;
    }
    rt::operator_new(size) as *mut WasmTag
}

#[inline]
pub unsafe fn __libcpp_allocate_WellKnownImport(__n: __element_count, __align: usize) -> *mut WellKnownImport {
    let size: usize = __n.wrapping_mul(size_of::<WellKnownImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WellKnownImport;
    }
    rt::operator_new(size) as *mut WellKnownImport
}

#[inline]
pub unsafe fn __libcpp_allocate_WireBytesRef(__n: __element_count, __align: usize) -> *mut WireBytesRef {
    let size: usize = __n.wrapping_mul(size_of::<WireBytesRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WireBytesRef;
    }
    rt::operator_new(size) as *mut WireBytesRef
}

#[inline]
pub unsafe fn __libcpp_allocate_ExportData(__n: __element_count, __align: usize) -> *mut ExportData {
    let size: usize = __n.wrapping_mul(size_of::<ExportData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExportData;
    }
    rt::operator_new(size) as *mut ExportData
}

#[inline]
pub unsafe fn __libcpp_allocate_4f26(
    __n: __element_count,
    __align: usize,
) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
    let size: usize = __n.wrapping_mul(size_of::<GarbageCollectionFullMainThreadIncrementalMark>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GarbageCollectionFullMainThreadIncrementalMark;
    }
    rt::operator_new(size) as *mut GarbageCollectionFullMainThreadIncrementalMark
}

#[inline]
pub unsafe fn __libcpp_allocate_da24(
    __n: __element_count,
    __align: usize,
) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
    let size: usize = __n.wrapping_mul(size_of::<GarbageCollectionFullMainThreadIncrementalSweep>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GarbageCollectionFullMainThreadIncrementalSweep;
    }
    rt::operator_new(size) as *mut GarbageCollectionFullMainThreadIncrementalSweep
}

#[inline]
pub unsafe fn __libcpp_allocate_DelayedEntry(
    __n: __element_count,
    __align: usize,
) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
    let size: usize = __n.wrapping_mul(size_of::<DefaultForegroundTaskRunner_DelayedEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DefaultForegroundTaskRunner_DelayedEntry;
    }
    rt::operator_new(size) as *mut DefaultForegroundTaskRunner_DelayedEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_WorkerThread_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread {
    let size: usize = __n.wrapping_mul(size_of::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread;
    }
    rt::operator_new(size) as *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread
}

#[inline]
pub unsafe fn __libcpp_allocate_Sampler_ptr(__n: __element_count, __align: usize) -> *mut *mut Sampler {
    let size: usize = __n.wrapping_mul(size_of::<*mut Sampler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Sampler;
    }
    rt::operator_new(size) as *mut *mut Sampler
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Segment___element_count_usize_35_10dc1(
    __n: __element_count,
    __align: usize,
) -> *mut ErrorSupport_Segment {
    let size: usize = __n.wrapping_mul(size_of::<ErrorSupport_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ErrorSupport_Segment;
    }
    rt::operator_new(size) as *mut ErrorSupport_Segment
}

#[inline]
pub unsafe fn __libcpp_allocate_EnvelopeEncoder(__n: __element_count, __align: usize) -> *mut EnvelopeEncoder {
    let size: usize = __n.wrapping_mul(size_of::<EnvelopeEncoder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EnvelopeEncoder;
    }
    rt::operator_new(size) as *mut EnvelopeEncoder
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_State_ptr___element_count_usize_35_9f561(
    __n: __element_count,
    __align: usize,
) -> *mut *mut State {
    let size: usize = __n.wrapping_mul(size_of::<*mut State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut State;
    }
    rt::operator_new(size) as *mut *mut State
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_State___element_count_usize_35_e7525(
    __n: __element_count,
    __align: usize,
) -> *mut State {
    let size: usize = __n.wrapping_mul(size_of::<State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut State;
    }
    rt::operator_new(size) as *mut State
}

#[inline]
pub unsafe fn __libcpp_allocate_EntryMirror(__n: __element_count, __align: usize) -> *mut EntryMirror {
    let size: usize = __n.wrapping_mul(size_of::<EntryMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EntryMirror;
    }
    rt::operator_new(size) as *mut EntryMirror
}

#[inline]
pub unsafe fn __libcpp_allocate_DisassemblyChunk(__n: __element_count, __align: usize) -> *mut DisassemblyChunk {
    let size: usize = __n.wrapping_mul(size_of::<DisassemblyChunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DisassemblyChunk;
    }
    rt::operator_new(size) as *mut DisassemblyChunk
}

#[inline]
pub unsafe fn __libcpp_allocate_InternalPropertyMirror(
    __n: __element_count,
    __align: usize,
) -> *mut InternalPropertyMirror {
    let size: usize = __n.wrapping_mul(size_of::<InternalPropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InternalPropertyMirror;
    }
    rt::operator_new(size) as *mut InternalPropertyMirror
}

#[inline]
pub unsafe fn __libcpp_allocate_PrivatePropertyMirror(
    __n: __element_count,
    __align: usize,
) -> *mut PrivatePropertyMirror {
    let size: usize = __n.wrapping_mul(size_of::<PrivatePropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PrivatePropertyMirror;
    }
    rt::operator_new(size) as *mut PrivatePropertyMirror
}

#[inline]
pub unsafe fn __libcpp_allocate_PropertyMirror(__n: __element_count, __align: usize) -> *mut PropertyMirror {
    let size: usize = __n.wrapping_mul(size_of::<PropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PropertyMirror;
    }
    rt::operator_new(size) as *mut PropertyMirror
}

#[inline]
pub unsafe fn __libcpp_allocate_String16(__n: __element_count, __align: usize) -> *mut String16 {
    let size: usize = __n.wrapping_mul(size_of::<String16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut String16;
    }
    rt::operator_new(size) as *mut String16
}

#[inline]
pub unsafe fn __libcpp_allocate_CachedScript_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    let size: usize = __n.wrapping_mul(size_of::<*mut V8DebuggerAgentImpl_CachedScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut V8DebuggerAgentImpl_CachedScript;
    }
    rt::operator_new(size) as *mut *mut V8DebuggerAgentImpl_CachedScript
}

#[inline]
pub unsafe fn __libcpp_allocate_CachedScript(
    __n: __element_count,
    __align: usize,
) -> *mut V8DebuggerAgentImpl_CachedScript {
    let size: usize = __n.wrapping_mul(size_of::<V8DebuggerAgentImpl_CachedScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V8DebuggerAgentImpl_CachedScript;
    }
    rt::operator_new(size) as *mut V8DebuggerAgentImpl_CachedScript
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapSnapshotTask_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    let size: usize = __n.wrapping_mul(size_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask;
    }
    rt::operator_new(size) as *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask
}

#[inline]
pub unsafe fn __libcpp_allocate_ProfileDescriptor(
    __n: __element_count,
    __align: usize,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<V8ProfilerAgentImpl_ProfileDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V8ProfilerAgentImpl_ProfileDescriptor;
    }
    rt::operator_new(size) as *mut V8ProfilerAgentImpl_ProfileDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_V8StackFrame(__n: __element_count, __align: usize) -> *mut V8StackFrame {
    let size: usize = __n.wrapping_mul(size_of::<V8StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V8StackFrame;
    }
    rt::operator_new(size) as *mut V8StackFrame
}

#[inline]
pub unsafe fn __libcpp_allocate_V8StackTraceId(__n: __element_count, __align: usize) -> *mut V8StackTraceId {
    let size: usize = __n.wrapping_mul(size_of::<V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V8StackTraceId;
    }
    rt::operator_new(size) as *mut V8StackTraceId
}

#[inline]
pub unsafe fn __libcpp_allocate_ContainerState(
    __n: __element_count,
    __align: usize,
) -> *mut ValueParserHandler_ContainerState {
    let size: usize = __n.wrapping_mul(size_of::<ValueParserHandler_ContainerState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ValueParserHandler_ContainerState;
    }
    rt::operator_new(size) as *mut ValueParserHandler_ContainerState
}

#[inline]
pub unsafe fn __libcpp_allocate_DictionaryValue_ptr(__n: __element_count, __align: usize) -> *mut *mut DictionaryValue {
    let size: usize = __n.wrapping_mul(size_of::<*mut DictionaryValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut DictionaryValue;
    }
    rt::operator_new(size) as *mut *mut DictionaryValue
}

#[inline]
pub unsafe fn __libcpp_allocate_fn(
    __n: __element_count,
    __align: usize,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    let size: usize = __n.wrapping_mul(size_of::<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>;
    }
    rt::operator_new(size) as *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>
}

#[inline]
pub unsafe fn __libcpp_allocate_void_ptr(__n: __element_count, __align: usize) -> *mut *mut rt::c_void {
    let size: usize = __n.wrapping_mul(size_of::<*mut rt::c_void>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut rt::c_void;
    }
    rt::operator_new(size) as *mut *mut rt::c_void
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_d1fe2(
    __ptr: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_b670e(
    __ptr: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_c6a84(
    __ptr: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SwissNameDictionary_Rehash_LocalIsolate_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_79e6e(
    __ptr: *mut FastIterateArray_Entry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FastIterateArray_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_09866(
    __ptr: *mut SwissNameDictionary_Rehash_Isolate_Entry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SwissNameDictionary_Rehash_Isolate_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LoopHeader(
    __ptr: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<RawMachineAssembler_MakeReschedulable_LoopHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ScriptData(
    __ptr: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_cd718(
    __ptr: *mut *mut Formatter_State,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Formatter_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_3c785(
    __ptr: *mut Formatter_State,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Formatter_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StackTraceDebugDetails(
    __ptr: *mut StackTraceDebugDetails,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<StackTraceDebugDetails>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AlignedType_4(__ptr: *mut AlignedType_4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FormatArgImpl(__ptr: *mut FormatArgImpl, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FormatArgImpl>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bool(__ptr: *mut bool, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i8_ptr(__ptr: *mut *mut i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_71b65(
    __ptr: *mut u16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i8(__ptr: *mut i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_i8_ptr(__ptr: *mut *const i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_HeapObjectHeader_ptr(
    __ptr: *mut *const HeapObjectHeader,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const HeapObjectHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_CpuProfileNode_ptr(
    __ptr: *mut *const CpuProfileNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const CpuProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d87b(
    __ptr: *mut *const TemplateHashMapEntry_d008,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const TemplateHashMapEntry_d008>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_ProfileNode_ptr(
    __ptr: *mut *const ProfileNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_CompilationDependency_ptr(
    __ptr: *mut *const CompilationDependency,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const CompilationDependency>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Block_ptr(__ptr: *mut *const Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_FrameStateOp_ptr(
    __ptr: *mut *const FrameStateOp,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const FrameStateOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Operation_ptr(
    __ptr: *mut *const Operation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const Operation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_BasicBlock_ptr(
    __ptr: *mut *const BasicBlock,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_NodeBase_ptr(
    __ptr: *mut *const NodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const NodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_VirtualObject_ptr(
    __ptr: *mut *const VirtualObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const VirtualObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CustomSpaceIndex(__ptr: *mut CustomSpaceIndex, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CustomSpaceIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectStatsEntry(
    __ptr: *mut HeapStatistics_ObjectStatsEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_ObjectStatsEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PageStatistics(
    __ptr: *mut HeapStatistics_PageStatistics,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_PageStatistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SpaceStatistics(
    __ptr: *mut HeapStatistics_SpaceStatistics,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatistics_SpaceStatistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SweptPageState(
    __ptr: *mut SweepingState_SweptPageState,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SweepingState_SweptPageState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SweepingState(__ptr: *mut SweepingState, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SweepingState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BasePage_ptr(__ptr: *mut *mut BasePage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut BasePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_40cf(
    __ptr: *mut BasicPersistent_MicrotaskQueue_1c92,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_MicrotaskQueue_1c92>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Block(__ptr: *mut FreeList_Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FreeList_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapBase_ptr(__ptr: *mut *mut HeapBase, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MoveListener_ptr(
    __ptr: *mut *mut MoveListener,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut MoveListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_1f088(
    __ptr: *mut *mut NormalPage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut NormalPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NormalPageSpace_ptr(
    __ptr: *mut *mut NormalPageSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut NormalPageSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PageMemoryRegion_ptr(
    __ptr: *mut *mut PageMemoryRegion,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut PageMemoryRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PreFinalizer(__ptr: *mut PreFinalizer, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PreFinalizer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AllocationObserver_ptr(
    __ptr: *mut *mut StatsCollector_AllocationObserver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut StatsCollector_AllocationObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6aa0(
    __ptr: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f64(__ptr: *mut f64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f32(__ptr: *mut f32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<f32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Local(
    __ptr: *mut Worklist_Tagged_HeapObject_64_Local,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Worklist_Tagged_HeapObject_64_Local>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Locale(__ptr: *mut Locale, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Locale>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MeasureUnit(__ptr: *mut MeasureUnit, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MeasureUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UnicodeString(__ptr: *mut UnicodeString, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<UnicodeString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i32_ptr(__ptr: *mut *mut i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i32(__ptr: *mut i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_isize_ptr(__ptr: *mut *mut isize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut isize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_isize(__ptr: *mut isize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<isize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i16(__ptr: *mut i16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8150(
    __ptr: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_const_AstRawString_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0090(
    __ptr: *mut __forward_list_node_HeapNumberRequest_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_HeapNumberRequest_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_65ba(
    __ptr: *mut __forward_list_node_MessageDetails_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__forward_list_node_MessageDetails_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b03f(
    __ptr: *mut __hash_node_const_MemoryChunk_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_MemoryChunk_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_de70(
    __ptr: *mut __hash_node_const_Zone_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Zone_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_082f(
    __ptr: *mut __hash_node_const_BasicBlock_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_BasicBlock_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b20f(
    __ptr: *mut __hash_node_const_DeoptFrame_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_DeoptFrame_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8c58(
    __ptr: *mut __hash_node_const_VirtualObject_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_VirtualObject_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_i32_ptr_void_ptr(
    __ptr: *mut __hash_node_i32_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_i32_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_i32_void_ptr(
    __ptr: *mut __hash_node_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_732d(__ptr: *mut __hash_node_a7e2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a7e2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_100b(__ptr: *mut __hash_node_a67a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a67a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_28bd(__ptr: *mut __hash_node_a7c8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a7c8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c792(__ptr: *mut __hash_node_639c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_639c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e4f5(__ptr: *mut __hash_node_ada3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ada3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_29bf(__ptr: *mut __hash_node_aab3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_aab3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ff50(__ptr: *mut __hash_node_a6ad, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a6ad>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb51(__ptr: *mut __hash_node_b8cc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b8cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cfd9(__ptr: *mut __hash_node_c957, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c957>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d39f(__ptr: *mut __hash_node_9fbc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9fbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6443(__ptr: *mut __hash_node_9648, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9648>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6886(__ptr: *mut __hash_node_df8d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_df8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_701b(__ptr: *mut __hash_node_54df, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_54df>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f624(__ptr: *mut __hash_node_5227, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5227>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5aff(__ptr: *mut __hash_node_bd3b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bd3b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_71ae(__ptr: *mut __hash_node_e770, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e770>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d10d(__ptr: *mut __hash_node_f2c3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f2c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8ff5(__ptr: *mut __hash_node_a2cf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_a2cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d9a7(__ptr: *mut __hash_node_6f99, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6f99>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0187(__ptr: *mut __hash_node_2ed0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2ed0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7422(__ptr: *mut __hash_node_5bed, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5bed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2e41(__ptr: *mut __hash_node_e6e8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e6e8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1ca2(__ptr: *mut __hash_node_e118, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e118>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8486(__ptr: *mut __hash_node_6196, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6196>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4145(__ptr: *mut __hash_node_cae0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_cae0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e821(__ptr: *mut __hash_node_3a4c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3a4c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_653d(__ptr: *mut __hash_node_b42f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b42f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c9ef(__ptr: *mut __hash_node_8ab7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8ab7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1399(__ptr: *mut __hash_node_0e35, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0e35>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6972(__ptr: *mut __hash_node_d241, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d241>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8a2c(__ptr: *mut __hash_node_82e0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_82e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ce74(__ptr: *mut __hash_node_2d00, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2d00>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ed7d(__ptr: *mut __hash_node_5591, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5591>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5297(__ptr: *mut __hash_node_4254, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4254>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8dfe(__ptr: *mut __hash_node_62c5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_62c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_999a(__ptr: *mut __hash_node_7495, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7495>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5348(__ptr: *mut __hash_node_203f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_203f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5f43(__ptr: *mut __hash_node_5a41, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5a41>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6524(__ptr: *mut __hash_node_2a22, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2a22>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0992(__ptr: *mut __hash_node_7615, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7615>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d74a(__ptr: *mut __hash_node_6bfd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6bfd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_92d8(__ptr: *mut __hash_node_4e92, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4e92>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb02(__ptr: *mut __hash_node_18d6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_18d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e115(__ptr: *mut __hash_node_54bb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_54bb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_30a1(__ptr: *mut __hash_node_d494, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d494>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3f2d(__ptr: *mut __hash_node_5cec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5cec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d654(__ptr: *mut __hash_node_d669, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d669>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0c2c(__ptr: *mut __hash_node_08ec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_08ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_95a5(__ptr: *mut __hash_node_7511, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7511>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_262f(__ptr: *mut __hash_node_c1bf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c1bf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_feb0(__ptr: *mut __hash_node_26d2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_26d2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5132(__ptr: *mut __hash_node_c0d8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c0d8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e8c5(__ptr: *mut __hash_node_6213, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6213>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_12b8(__ptr: *mut __hash_node_98e3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_98e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bec6(__ptr: *mut __hash_node_2d30, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2d30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e05f(__ptr: *mut __hash_node_7fb2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7fb2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f048(__ptr: *mut __hash_node_7c4a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7c4a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5467(__ptr: *mut __hash_node_c54d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c54d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4b53(__ptr: *mut __hash_node_eaaf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_eaaf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d7f4(__ptr: *mut __hash_node_301c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_301c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7325(__ptr: *mut __hash_node_8afb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8afb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c10a(__ptr: *mut __hash_node_2e31, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2e31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4dc3(__ptr: *mut __hash_node_9a32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9a32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_247f(__ptr: *mut __hash_node_1b5b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1b5b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d088(__ptr: *mut __hash_node_55d5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_55d5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_857a(__ptr: *mut __hash_node_d457, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d457>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca47(__ptr: *mut __hash_node_3fde, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3fde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fbf8(__ptr: *mut __hash_node_63ff, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_63ff>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3a6c(__ptr: *mut __hash_node_ebb4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ebb4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ac80(__ptr: *mut __hash_node_3bf9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3bf9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_244a(__ptr: *mut __hash_node_013d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_013d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7f55(__ptr: *mut __hash_node_6e32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_6e32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8c22(__ptr: *mut __hash_node_0605, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0605>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1454(__ptr: *mut __hash_node_4798, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4798>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4e0e(__ptr: *mut __hash_node_1d02, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1d02>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4c6c(__ptr: *mut __hash_node_105c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_105c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4f61(__ptr: *mut __hash_node_0ddd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0ddd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_26fa(__ptr: *mut __hash_node_de26, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_de26>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2744(__ptr: *mut __hash_node_be0e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_be0e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_966c(__ptr: *mut __hash_node_031a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_031a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_be6b(__ptr: *mut __hash_node_bd3e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bd3e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_115e(__ptr: *mut __hash_node_057e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_057e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_129b(__ptr: *mut __hash_node_5af7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5af7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5677(__ptr: *mut __hash_node_2387, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2387>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2822(__ptr: *mut __hash_node_c5af, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_c5af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b606(__ptr: *mut __hash_node_9a30, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9a30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dbe1(__ptr: *mut __hash_node_65cb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_65cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_524c(__ptr: *mut __hash_node_911d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_911d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ed27(__ptr: *mut __hash_node_4b0f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4b0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8e1a(__ptr: *mut __hash_node_af08, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_af08>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_72fe(__ptr: *mut __hash_node_1443, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_1443>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7cf1(__ptr: *mut __hash_node_f2e5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f2e5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c1b0(__ptr: *mut __hash_node_67c9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_67c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fe60(__ptr: *mut __hash_node_9117, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9117>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_490a(__ptr: *mut __hash_node_7c43, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_7c43>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_554f(__ptr: *mut __hash_node_4a94, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4a94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bd6d(__ptr: *mut __hash_node_f523, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f523>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f6b9(__ptr: *mut __hash_node_92b2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_92b2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d60f(__ptr: *mut __hash_node_d9d0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d9d0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fe6b(__ptr: *mut __hash_node_51ec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_51ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_76c5(__ptr: *mut __hash_node_d24d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d24d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ef02(__ptr: *mut __hash_node_b5c9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b5c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4a29(__ptr: *mut __hash_node_4213, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_4213>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6e8d(__ptr: *mut __hash_node_29fa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_29fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_19d2(__ptr: *mut __hash_node_ab28, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ab28>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_u32_void_ptr(
    __ptr: *mut __hash_node_u32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_01c2(
    __ptr: *mut __hash_node_TraceStateObserver_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_TraceStateObserver_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b90b(
    __ptr: *mut __hash_node_AllocationObserver_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_AllocationObserver_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_Builtin_void_ptr(
    __ptr: *mut __hash_node_Builtin_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Builtin_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ea13(
    __ptr: *mut __hash_node_CodeEntry_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CodeEntry_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a320(
    __ptr: *mut __hash_node_Handle_HeapObject_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Handle_HeapObject_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_Isolate_ptr_void_ptr(
    __ptr: *mut __hash_node_Isolate_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Isolate_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eadf(
    __ptr: *mut __hash_node_Tagged_HeapObject_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Tagged_HeapObject_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_62ff(
    __ptr: *mut __hash_node_Tagged_NativeContext_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Tagged_NativeContext_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_430f(
    __ptr: *mut __hash_node_Tagged_Object_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Tagged_Object_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_Node_ptr_void_ptr(
    __ptr: *mut __hash_node_Node_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9dba(
    __ptr: *mut __hash_node_NativeModule_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_NativeModule_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f7ea(
    __ptr: *mut __hash_node_CanonicalGroup_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalGroup_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8830(
    __ptr: *mut __hash_node_CanonicalSingletonGroup_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalSingletonGroup_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b23a(
    __ptr: *mut __hash_node_WasmCode_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_WasmCode_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_WeakPtr_ptr_void_ptr(
    __ptr: *mut __hash_node_WeakPtr_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_WeakPtr_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_String16_void_ptr(
    __ptr: *mut __hash_node_String16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_String16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_void_ptr_void_ptr(
    __ptr: *mut __hash_node_void_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_void_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f26f(__ptr: *mut *mut __hash_node_base_3f41, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f41>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a6f0(__ptr: *mut *mut __hash_node_base_e0f6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e0f6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_986e(__ptr: *mut *mut __hash_node_base_949c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_949c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b50c(__ptr: *mut *mut __hash_node_base_86ab, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_86ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3d39(__ptr: *mut *mut __hash_node_base_ab82, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ab82>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca5f(
    __ptr: *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_404a(
    __ptr: *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_i32_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6266(__ptr: *mut *mut __hash_node_base_72bd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_72bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ec24(__ptr: *mut *mut __hash_node_base_afbc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_afbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c2d9(__ptr: *mut *mut __hash_node_base_736b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_736b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b60d(__ptr: *mut *mut __hash_node_base_621a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_621a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2a32(__ptr: *mut *mut __hash_node_base_4a4c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4a4c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f9b8(__ptr: *mut *mut __hash_node_base_274b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_274b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_35b4(__ptr: *mut *mut __hash_node_base_2d7e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_2d7e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c9ac(__ptr: *mut *mut __hash_node_base_347d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_347d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9d37(__ptr: *mut *mut __hash_node_base_ce3c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ce3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_42e6(__ptr: *mut *mut __hash_node_base_39ca, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_39ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_201b(__ptr: *mut *mut __hash_node_base_d7aa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d7aa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c50f(__ptr: *mut *mut __hash_node_base_49ad, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_49ad>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f555(__ptr: *mut *mut __hash_node_base_1f8b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1f8b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b5c9(__ptr: *mut *mut __hash_node_base_c2fb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c2fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d25b(__ptr: *mut *mut __hash_node_base_8a6b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8a6b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_50f8(__ptr: *mut *mut __hash_node_base_4466, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4466>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb8a(__ptr: *mut *mut __hash_node_base_576a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_576a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_12ef(__ptr: *mut *mut __hash_node_base_edbe, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_edbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2466(__ptr: *mut *mut __hash_node_base_3395, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3395>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9e25(__ptr: *mut *mut __hash_node_base_e8f9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e8f9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_41e4(__ptr: *mut *mut __hash_node_base_4b55, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4b55>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8d35(__ptr: *mut *mut __hash_node_base_8ca3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8ca3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d897(__ptr: *mut *mut __hash_node_base_197b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_197b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_97ab(__ptr: *mut *mut __hash_node_base_8610, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8610>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a4b1(__ptr: *mut *mut __hash_node_base_7ca1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7ca1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a10f(__ptr: *mut *mut __hash_node_base_a64b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a64b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c7a5(__ptr: *mut *mut __hash_node_base_d668, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d668>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8ae1(__ptr: *mut *mut __hash_node_base_b968, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b968>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1598(__ptr: *mut *mut __hash_node_base_c47a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c47a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ac02(__ptr: *mut *mut __hash_node_base_90ec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_90ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a7fd(__ptr: *mut *mut __hash_node_base_4850, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4850>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fee7(__ptr: *mut *mut __hash_node_base_7ba7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7ba7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_321a(__ptr: *mut *mut __hash_node_base_e959, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e959>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4b5b(__ptr: *mut *mut __hash_node_base_d268, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d268>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8d0c(__ptr: *mut *mut __hash_node_base_7968, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7968>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a942(__ptr: *mut *mut __hash_node_base_fafc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fafc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d5b8(__ptr: *mut *mut __hash_node_base_075a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_075a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1687(__ptr: *mut *mut __hash_node_base_0a34, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0a34>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_07d5(__ptr: *mut *mut __hash_node_base_ecac, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ecac>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3f11(__ptr: *mut *mut __hash_node_base_c8c2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c8c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d5ee(__ptr: *mut *mut __hash_node_base_3bbe, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3bbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f997(__ptr: *mut *mut __hash_node_base_fc49, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fc49>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ce1d(__ptr: *mut *mut __hash_node_base_9739, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9739>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8bd3(__ptr: *mut *mut __hash_node_base_1586, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1586>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6692(__ptr: *mut *mut __hash_node_base_6f96, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6f96>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc33(__ptr: *mut *mut __hash_node_base_0370, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0370>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5741(__ptr: *mut *mut __hash_node_base_bd74, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bd74>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6e32(__ptr: *mut *mut __hash_node_base_5e1b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e1b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c27c(__ptr: *mut *mut __hash_node_base_4bd9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4bd9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e572(__ptr: *mut *mut __hash_node_base_e528, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e528>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_41d9(__ptr: *mut *mut __hash_node_base_8385, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8385>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5db4(__ptr: *mut *mut __hash_node_base_7b51, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7b51>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e024(__ptr: *mut *mut __hash_node_base_c782, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c782>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c6d0(__ptr: *mut *mut __hash_node_base_0df2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0df2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5009(__ptr: *mut *mut __hash_node_base_b21d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b21d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8aa1(__ptr: *mut *mut __hash_node_base_3f67, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f67>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_620b(__ptr: *mut *mut __hash_node_base_a917, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a917>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a2f2(__ptr: *mut *mut __hash_node_base_1928, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1928>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a20e(__ptr: *mut *mut __hash_node_base_566a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_566a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cf77(__ptr: *mut *mut __hash_node_base_187c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_187c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b8d2(__ptr: *mut *mut __hash_node_base_cd1f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_cd1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_678b(__ptr: *mut *mut __hash_node_base_e199, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e199>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4973(__ptr: *mut *mut __hash_node_base_9d25, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9d25>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_685f(__ptr: *mut *mut __hash_node_base_575d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_575d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_66cb(__ptr: *mut *mut __hash_node_base_fade, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fade>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7946(__ptr: *mut *mut __hash_node_base_a3bc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a3bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cb9d(__ptr: *mut *mut __hash_node_base_4fd1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4fd1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3f44(__ptr: *mut *mut __hash_node_base_9e93, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9e93>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d30f(__ptr: *mut *mut __hash_node_base_e1ce, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e1ce>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0d7a(__ptr: *mut *mut __hash_node_base_8a54, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8a54>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c41e(__ptr: *mut *mut __hash_node_base_f02a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f02a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_59ba(__ptr: *mut *mut __hash_node_base_ef42, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ef42>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ab6c(__ptr: *mut *mut __hash_node_base_b5af, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b5af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c7e7(__ptr: *mut *mut __hash_node_base_812e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_812e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a811(__ptr: *mut *mut __hash_node_base_751e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_751e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ba81(__ptr: *mut *mut __hash_node_base_12ee, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_12ee>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2ba2(__ptr: *mut *mut __hash_node_base_9eba, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9eba>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6616(__ptr: *mut *mut __hash_node_base_d106, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d106>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ff59(__ptr: *mut *mut __hash_node_base_9697, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9697>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7f0a(__ptr: *mut *mut __hash_node_base_ddde, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ddde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_70ee(__ptr: *mut *mut __hash_node_base_b089, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b089>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0dbb(
    __ptr: *mut *mut __Cr___hash_node_base_a514_5a514,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr___hash_node_base_a514_5a514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_916e(__ptr: *mut *mut __hash_node_base_ed8e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ed8e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_acf3(__ptr: *mut *mut __hash_node_base_7111, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7111>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3b9d(__ptr: *mut *mut __hash_node_base_be2e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_be2e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_282b(__ptr: *mut *mut __hash_node_base_d2f5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d2f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6fbd(__ptr: *mut *mut __hash_node_base_215a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_215a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_afc4(__ptr: *mut *mut __hash_node_base_0443, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0443>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bb93(__ptr: *mut *mut __hash_node_base_4fdb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4fdb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8427(__ptr: *mut *mut __hash_node_base_eb0c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_eb0c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2164(__ptr: *mut *mut __hash_node_base_ad8e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ad8e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1405(__ptr: *mut *mut __hash_node_base_6428, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6428>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b0db(__ptr: *mut *mut __hash_node_base_5c7a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5c7a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca90(__ptr: *mut *mut __hash_node_base_e612, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e612>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a9f0(__ptr: *mut *mut __hash_node_base_44e6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_44e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e31e(__ptr: *mut *mut __hash_node_base_46a5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_46a5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ca9(__ptr: *mut *mut __hash_node_base_e37f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e37f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e7f1(__ptr: *mut *mut __hash_node_base_bc70, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bc70>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_77ba(__ptr: *mut *mut __hash_node_base_a2c4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a2c4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2dd9(__ptr: *mut *mut __hash_node_base_279e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_279e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cd1c(__ptr: *mut *mut __hash_node_base_fb85, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_fb85>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dd28(
    __ptr: *mut *mut __Cr___hash_node_base_a514_fa514,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr___hash_node_base_a514_fa514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4f3f(__ptr: *mut *mut __hash_node_base_03cf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_03cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a9cb(__ptr: *mut *mut __hash_node_base_a809, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a809>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3eac(__ptr: *mut *mut __hash_node_base_de23, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_de23>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1fc7(
    __ptr: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f5a9(
    __ptr: *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_u32_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7b92(__ptr: *mut *mut __hash_node_base_f4a0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f4a0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f199(__ptr: *mut *mut __hash_node_base_b790, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b790>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_25e5(
    __ptr: *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_Builtin_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1fbe(__ptr: *mut *mut __hash_node_base_336e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_336e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7602(__ptr: *mut *mut __hash_node_base_28e0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_28e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4f4b(__ptr: *mut *mut __hash_node_base_bf86, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_bf86>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_908e(__ptr: *mut *mut __hash_node_base_4a58, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4a58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7816(__ptr: *mut *mut __hash_node_base_5474, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5474>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f67a(__ptr: *mut *mut __hash_node_base_222c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_222c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ee1(__ptr: *mut *mut __hash_node_base_4974, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4974>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0fb3(__ptr: *mut *mut __hash_node_base_91b8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_91b8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2eb6(__ptr: *mut *mut __hash_node_base_50f7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_50f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4065(__ptr: *mut *mut __hash_node_base_ce89, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ce89>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a7f0(__ptr: *mut *mut __hash_node_base_c0bd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c0bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bcc4(__ptr: *mut *mut __hash_node_base_4589, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4589>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bf2c(__ptr: *mut *mut __hash_node_base_c07d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c07d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4a3d(__ptr: *mut *mut __hash_node_base_5dc5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5dc5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9592(__ptr: *mut __list_node_d1f4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_d1f4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a766(__ptr: *mut __list_node_2e71, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_2e71>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_Request_void_ptr(
    __ptr: *mut __list_node_Request_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_Request_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b3b9(
    __ptr: *mut __list_node_EntryBuilder_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_EntryBuilder_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d696(__ptr: *mut __map_const_iterator_c9b9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__map_const_iterator_c9b9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4412(__ptr: *mut __map_const_iterator_2e1c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__map_const_iterator_2e1c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_be4b(
    __ptr: *mut __shared_ptr_emplace_bool_allocator_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_bool_allocator_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7afc(__ptr: *mut __shared_ptr_emplace_dbc6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_dbc6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7df4(__ptr: *mut __shared_ptr_emplace_d581, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_d581>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_28c3(
    __ptr: *mut __shared_ptr_emplace_string_allocator_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_string_allocator_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dfdb(
    __ptr: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_u8_allocator_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_00fc(
    __ptr: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_ad4f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_15c7(
    __ptr: *mut __shared_ptr_emplace_vector_Chunk_26cb,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_26cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2546(
    __ptr: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_fc5d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4a38(
    __ptr: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_vector_Chunk_bdc7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9f1e(
    __ptr: *mut __shared_ptr_emplace_Global_Value_b758,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Global_Value_b758>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_de80(
    __ptr: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4152(
    __ptr: *mut __shared_ptr_emplace_WasmStreaming_68c6,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_WasmStreaming_68c6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_15a3(__ptr: *mut __shared_ptr_emplace_19cc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_19cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_60f2(__ptr: *mut __shared_ptr_emplace_8159, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8159>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_31f1(__ptr: *mut __shared_ptr_emplace_c0e1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_c0e1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cd02(__ptr: *mut __shared_ptr_emplace_35ca, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_35ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b56b(__ptr: *mut __shared_ptr_emplace_8f17, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8f17>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2945(__ptr: *mut __shared_ptr_emplace_00d4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_00d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c135(
    __ptr: *mut __shared_ptr_emplace_Counters_allocator_Counters,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Counters_allocator_Counters>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e992(__ptr: *mut __shared_ptr_emplace_05e3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_05e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0121(__ptr: *mut __shared_ptr_emplace_0df9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_0df9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4d66(__ptr: *mut __shared_ptr_emplace_52b4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_52b4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8b8a(__ptr: *mut __shared_ptr_emplace_3dd8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_3dd8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3536(
    __ptr: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0329(
    __ptr: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Recorder_allocator_Recorder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_55ab(__ptr: *mut __shared_ptr_emplace_3784, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_3784>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7c45(
    __ptr: *mut __shared_ptr_emplace_SectionBuffer_f433,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_SectionBuffer_f433>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9d2e(
    __ptr: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_WasmModule_allocator_WasmModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3241(__ptr: *mut __shared_ptr_emplace_65ea, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_65ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_023d(__ptr: *mut __shared_ptr_emplace_9d0a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9d0a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5a1b(__ptr: *mut __shared_ptr_emplace_ecb4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ecb4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a884(
    __ptr: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DefaultJobState_f6ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ad9b(__ptr: *mut __shared_ptr_emplace_2614, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_2614>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_29e3(
    __ptr: *mut __shared_ptr_emplace_InjectedScript_02af,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_InjectedScript_02af>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3bee(
    __ptr: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_StackFrame_allocator_StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6176(__ptr: *mut __shared_ptr_emplace_6989, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_6989>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_706a(
    __ptr: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_AsyncCallbacks_4194>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1520(
    __ptr: *mut __shared_ptr_pointer_i8_ptr_822f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_i8_ptr_822f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_57db(__ptr: *mut __shared_ptr_pointer_62d0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_62d0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_149a(__ptr: *mut __shared_ptr_pointer_0a70, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_0a70>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_be5e(
    __ptr: *mut __shared_ptr_pointer_Collator_ptr_0828,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Collator_ptr_0828>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7d95(__ptr: *mut __shared_ptr_pointer_71ef, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_71ef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_07e9(__ptr: *mut __shared_ptr_pointer_a244, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_a244>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0e0d(
    __ptr: *mut __shared_ptr_pointer_Locale_ptr_4ded,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Locale_ptr_4ded>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3ec4(__ptr: *mut __shared_ptr_pointer_9833, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_9833>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a1bc(__ptr: *mut __shared_ptr_pointer_8991, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_8991>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b861(
    __ptr: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_vector_u8_ptr_2732>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6abc(
    __ptr: *mut __shared_ptr_pointer_Duration_ptr_5809,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Duration_ptr_5809>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_83b3(
    __ptr: *mut __shared_ptr_pointer_Instant_ptr_822d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Instant_ptr_822d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6510(
    __ptr: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7497(__ptr: *mut __shared_ptr_pointer_7b24, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_7b24>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7f4c(__ptr: *mut __shared_ptr_pointer_d801, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_d801>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_023f(
    __ptr: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_PlainTime_ptr_8013>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2721(__ptr: *mut __shared_ptr_pointer_97fc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_97fc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_717b(__ptr: *mut __shared_ptr_pointer_2e3b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_2e3b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ed89(__ptr: *mut __shared_ptr_pointer_91e1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_91e1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6a8e(__ptr: *mut __shared_ptr_pointer_3e14, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_3e14>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_29ce(
    __ptr: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_BackingStore_ptr_3c1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8f8b(__ptr: *mut __shared_ptr_pointer_099a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_099a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b840(
    __ptr: *mut __shared_ptr_pointer_Coverage_ptr_c6c3,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Coverage_ptr_c6c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c8fe(__ptr: *mut __shared_ptr_pointer_f6b5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f6b5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3bb4(__ptr: *mut __shared_ptr_pointer_ac3c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_ac3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7297(
    __ptr: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_JSHeapBroker_ptr_856b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8bb4(
    __ptr: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_FastApiData_ptr_b585>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f204(
    __ptr: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_NativeModule_ptr_a4b4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fe79(__ptr: *mut __shared_ptr_pointer_5c71, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5c71>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1b11(__ptr: *mut __shared_ptr_pointer_32eb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_32eb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cb11(__ptr: *mut __shared_ptr_pointer_3555, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_3555>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cab6(__ptr: *mut __shared_ptr_pointer_42e5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_42e5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2b0e(__ptr: *mut __shared_ptr_pointer_001c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_001c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0b5d(__ptr: *mut __shared_ptr_pointer_c37f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_c37f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_512a(__ptr: *mut __shared_ptr_pointer_ecfa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_ecfa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5690(__ptr: *mut __shared_ptr_pointer_7016, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_7016>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4d06(
    __ptr: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_CancelToken_ptr_aa3d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7806(__ptr: *mut __shared_ptr_pointer_8da1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_8da1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5e23(__ptr: *mut __shared_ptr_pointer_d3b9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_d3b9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___state_i8_ptr(__ptr: *mut *mut __state_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __state_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___state_i8(__ptr: *mut __state_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__state_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_u16_void_ptr(
    __ptr: *mut __tree_node_u16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9084(
    __ptr: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_MemoryChunk_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9b84(
    __ptr: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_HeapObjectHeader_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_05af(
    __ptr: *mut __tree_node_WeakCallbackItem_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_WeakCallbackItem_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_i32_void_ptr(
    __ptr: *mut __tree_node_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c0aa(__ptr: *mut __tree_node_1f21, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1f21>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_34bc(__ptr: *mut __tree_node_8e2d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8e2d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc67(__ptr: *mut __tree_node_b1f7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b1f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7a24(__ptr: *mut __tree_node_a66a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a66a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fd56(__ptr: *mut __tree_node_d3eb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d3eb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4688(__ptr: *mut __tree_node_cc8f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_cc8f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d2b7(
    __ptr: *mut __tree_node___value_type_i32_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f269(__ptr: *mut __tree_node_84b9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_84b9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_797b(__ptr: *mut __tree_node_11e7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_11e7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c94a(__ptr: *mut __tree_node_6134, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6134>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3dbc(__ptr: *mut __tree_node_f713, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f713>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6482(__ptr: *mut __tree_node_1ad7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1ad7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2551(__ptr: *mut __tree_node_9c0f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9c0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb61(__ptr: *mut __tree_node_05fb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_05fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0338(__ptr: *mut __tree_node_b17c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b17c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b8c5(__ptr: *mut __tree_node_7b5e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7b5e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4dcd(__ptr: *mut __tree_node_8aee, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8aee>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4bc5(__ptr: *mut __tree_node_3008, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3008>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d01c(__ptr: *mut __tree_node_b63b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b63b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e378(__ptr: *mut __tree_node_7f6d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7f6d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_63b0(__ptr: *mut __tree_node_dafc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dafc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7514(__ptr: *mut __tree_node_efc7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_efc7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ac89(__ptr: *mut __tree_node_8f77, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8f77>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9eca(__ptr: *mut __tree_node_2ade, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2ade>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0fd4(__ptr: *mut __tree_node_8b9f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8b9f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3d5d(__ptr: *mut __tree_node_a0cb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a0cb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d0c7(
    __ptr: *mut __tree_node___value_type_u8_u8_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u8_u8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fcf8(
    __ptr: *mut __tree_node___value_type_u32_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1089(
    __ptr: *mut __tree_node___value_type_u32_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b7a5(__ptr: *mut __tree_node_0184, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0184>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5e4b(__ptr: *mut __tree_node_9f1a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9f1a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c20f(__ptr: *mut __tree_node_0f1e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0f1e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2db5(
    __ptr: *mut __tree_node___value_type_u32_u32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_u32_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6505(__ptr: *mut __tree_node_6a12, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6a12>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3e52(__ptr: *mut __tree_node_fa79, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_fa79>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_98ef(__ptr: *mut __tree_node_e1ab, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e1ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6e91(
    __ptr: *mut __tree_node___value_type_usize_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3132(__ptr: *mut __tree_node_9cf2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9cf2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9cd2(__ptr: *mut __tree_node_43a7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_43a7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7b22(__ptr: *mut __tree_node_f73a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f73a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5933(
    __ptr: *mut __tree_node___value_type_usize_u32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6a00(__ptr: *mut __tree_node_5714, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5714>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1ef4(__ptr: *mut __tree_node_66eb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_66eb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ccdb(__ptr: *mut __tree_node_b2bc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b2bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0ac5(__ptr: *mut __tree_node_c255, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c255>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ed81(__ptr: *mut __tree_node_77c2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_77c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_31d3(__ptr: *mut __tree_node_81d7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_81d7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_60f1(__ptr: *mut __tree_node_adf4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_adf4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_93d4(__ptr: *mut __tree_node_eb0c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_eb0c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9c76(__ptr: *mut __tree_node_651f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_651f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b210(__ptr: *mut __tree_node_73f1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_73f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_60bd(__ptr: *mut __tree_node_3428, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3428>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f1ac(__ptr: *mut __tree_node_bd7b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_bd7b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ae39(__ptr: *mut __tree_node_97bc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_97bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_75a3(__ptr: *mut __tree_node_bc6c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_bc6c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5b81(__ptr: *mut __tree_node_d314, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d314>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fc76(__ptr: *mut __tree_node_e851, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e851>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_46f0(__ptr: *mut __tree_node_b6a4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b6a4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c906(__ptr: *mut __tree_node_2b94, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2b94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_41da(__ptr: *mut __tree_node_3e1f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3e1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dbd3(__ptr: *mut __tree_node_020e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_020e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8f7e(
    __ptr: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_shared_ptr_NativeModule_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_string_void_ptr(
    __ptr: *mut __tree_node_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_string_view_void_ptr(
    __ptr: *mut __tree_node_string_view_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_view_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_u32_void_ptr(
    __ptr: *mut __tree_node_u32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_usize_void_ptr(
    __ptr: *mut __tree_node_usize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8c63(
    __ptr: *mut __tree_node_AddressRegion_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_AddressRegion_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Builtin_void_ptr(
    __ptr: *mut __tree_node_Builtin_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Builtin_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_96ba(
    __ptr: *mut __tree_node_ElementsKind_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ElementsKind_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_6f872(
    __ptr: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_06d8a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_ae15b(
    __ptr: *mut __Cr___tree_node_Segment_void_ptr_b157e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_b157e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_751fa(
    __ptr: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_9b7e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_9c399(
    __ptr: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___tree_node_Segment_void_ptr_0e26b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a7f7(
    __ptr: *mut __tree_node_Tagged_AccessorPair_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Tagged_AccessorPair_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2d51(
    __ptr: *mut __tree_node_Variable_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Variable_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Node_ptr_void_ptr(
    __ptr: *mut __tree_node_Node_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_RpoNumber_void_ptr(
    __ptr: *mut __tree_node_RpoNumber_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_RpoNumber_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e59f(
    __ptr: *mut __tree_node_BasicBlock_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_BasicBlock_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_String16_void_ptr(
    __ptr: *mut __tree_node_String16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_String16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_void_ptr_void_ptr(
    __ptr: *mut __tree_node_void_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_void_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_csub_match(__ptr: *mut csub_match, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<csub_match>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i8_i8(__ptr: *mut pair_i8_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i8_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_const_i8_ptr_i32(
    __ptr: *mut pair_const_i8_ptr_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_i8_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2fde(
    __ptr: *mut pair_const_PhiOp_ptr_const_OpIndex,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_PhiOp_ptr_const_OpIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0f7f(
    __ptr: *mut pair_const_void_ptr_const_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_void_ptr_const_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_i32(__ptr: *mut pair_i32_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_usize(__ptr: *mut pair_i32_usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_Label_ptr(
    __ptr: *mut pair_i32_Label_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_Label_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_ValueNode_ptr(
    __ptr: *mut pair_i32_ValueNode_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_ValueNode_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_String16(
    __ptr: *mut pair_i32_String16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_String16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_V8StackTraceId_ptr(
    __ptr: *mut *mut pair_i32_V8StackTraceId,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_i32_V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_i32_V8StackTraceId(
    __ptr: *mut pair_i32_V8StackTraceId,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_i32_V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_69ea(__ptr: *mut pair_9527, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_9527>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_97a1(
    __ptr: *mut pair_shared_ptr_NativeModule_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_shared_ptr_NativeModule_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_span_const_u8_span_const_u8(
    __ptr: *mut pair_span_const_u8_span_const_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_span_const_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6af4(__ptr: *mut pair_span_const_u8_f2cd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_f2cd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_f64(__ptr: *mut pair_string_f64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_string(
    __ptr: *mut pair_string_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_u8(__ptr: *mut pair_u32_u8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_u32(__ptr: *mut pair_u32_u32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_CallTargetVector(
    __ptr: *mut pair_u32_CallTargetVector,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_CallTargetVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_7fe8e(
    __ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_u32_UnresolvedForwardRef_55b09>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_e01e7(
    __ptr: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_u32_UnresolvedForwardRef_a616e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_WellKnownImport(
    __ptr: *mut pair_u32_WellKnownImport,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_WellKnownImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_94801(
    __ptr: *mut __Cr_pair_fn_void_ptr_0232b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_0232b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_const_i8_ptr(
    __ptr: *mut pair_usize_const_i8_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_u32(__ptr: *mut pair_usize_u32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_usize_ptr(
    __ptr: *mut *mut pair_usize_usize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_usize_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_usize(__ptr: *mut pair_usize_usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_NormalPage_ptr(
    __ptr: *mut pair_usize_NormalPage_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_NormalPage_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Global_Context_const_i8_ptr(
    __ptr: *mut pair_Global_Context_const_i8_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Global_Context_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_JSDispatchHandle_u16(
    __ptr: *mut pair_JSDispatchHandle_u16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_JSDispatchHandle_u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fabb(
    __ptr: *mut pair_Node_ptr_PendingPhantomCallback,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Node_ptr_PendingPhantomCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b938(__ptr: *mut pair_41d9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_41d9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Handle_Object_Handle_Object(
    __ptr: *mut pair_Handle_Object_Handle_Object,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Handle_Object_Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_07a2(__ptr: *mut pair_a11d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_a11d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3b65(
    __ptr: *mut pair_Handle_String__Handle_Object,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Handle_String__Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_InstanceType_MapRef(
    __ptr: *mut pair_InstanceType_MapRef,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_InstanceType_MapRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a20f(__ptr: *mut pair_Literal_ptr_f5fa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Literal_ptr_f5fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_275b(__ptr: *mut pair_Literal_ptr_7e99, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Literal_ptr_7e99>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d6d0(
    __ptr: *mut pair_ParallelWorkItem_MutablePage_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_ParallelWorkItem_MutablePage_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Tagged_String__i32_ptr(
    __ptr: *mut *mut pair_Tagged_String__i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_Tagged_String__i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Tagged_String__i32(
    __ptr: *mut pair_Tagged_String__i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Tagged_String__i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Variable_ptr_Variable_ptr(
    __ptr: *mut pair_Variable_ptr_Variable_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Variable_ptr_Variable_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_VariableProxy_ptr_i32(
    __ptr: *mut pair_VariableProxy_ptr_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_VariableProxy_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7898(
    __ptr: *mut *mut pair_Nestability_unique_ptr_Task,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut pair_Nestability_unique_ptr_Task>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Nestability_unique_ptr_Task(
    __ptr: *mut pair_Nestability_unique_ptr_Task,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Nestability_unique_ptr_Task>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8d33(__ptr: *mut pair_String16_5977, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_String16_5977>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_af0e9(
    __ptr: *mut __Cr_pair_fn_void_ptr_b2c61,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_b2c61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_fn_void_ptr_ptr(
    __ptr: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr_pair_fn_void_ptr_77475>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_6ea28(
    __ptr: *mut __Cr_pair_fn_void_ptr_77475,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_pair_fn_void_ptr_77475>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_8ed84(
    __ptr: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_BackingStore_e6e27>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_Global_Value(
    __ptr: *mut shared_ptr_Global_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_Global_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_9973f(
    __ptr: *mut __Cr_shared_ptr_BackingStore_908c5,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_BackingStore_908c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_NativeModule(
    __ptr: *mut shared_ptr_NativeModule,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_NativeModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_SectionBuffer(
    __ptr: *mut shared_ptr_SectionBuffer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_SectionBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_AsyncStackTrace(
    __ptr: *mut shared_ptr_AsyncStackTrace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_AsyncStackTrace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_StackFrame(
    __ptr: *mut shared_ptr_StackFrame,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_V8DebuggerScript(
    __ptr: *mut shared_ptr_V8DebuggerScript,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_V8DebuggerScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_span_const_i8(__ptr: *mut span_const_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<span_const_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ssub_match(__ptr: *mut ssub_match, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ssub_match>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_string(__ptr: *mut string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_string_view(__ptr: *mut string_view, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<string_view>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_thread(__ptr: *mut thread, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bdc4(__ptr: *mut tuple_const_i8_ptr_601b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_601b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a9da(__ptr: *mut tuple_const_i8_ptr_0dbc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_0dbc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_u32_u32_u32(
    __ptr: *mut tuple_u32_u32_u32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u32_u32_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_Flag_ptr_Flag_ptr(
    __ptr: *mut tuple_Flag_ptr_Flag_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Flag_ptr_Flag_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_990f(
    __ptr: *mut tuple_Tagged_HeapObject_SlotType_usize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Tagged_HeapObject_SlotType_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_i8_array(
    __ptr: *mut unique_ptr_i8_array,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_i8_array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CustomSpaceBase(
    __ptr: *mut unique_ptr_CustomSpaceBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CustomSpaceBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_BaseSpace(
    __ptr: *mut unique_ptr_BaseSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BaseSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_078d(
    __ptr: *mut unique_ptr_array_PersistentNode_256,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_array_PersistentNode_256>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Node(__ptr: *mut unique_ptr_Node, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_IdleTask_ptr(
    __ptr: *mut *mut unique_ptr_IdleTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_IdleTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_IdleTask(
    __ptr: *mut unique_ptr_IdleTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IdleTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Task_ptr(
    __ptr: *mut *mut __Cr_unique_ptr_Task_abff1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __Cr_unique_ptr_Task_abff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Task(
    __ptr: *mut __Cr_unique_ptr_Task_abff1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Task_abff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ParallelItem(
    __ptr: *mut unique_ptr_ParallelItem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ParallelItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_TaskState(
    __ptr: *mut unique_ptr_TaskState,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TaskState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CpuProfile(
    __ptr: *mut unique_ptr_CpuProfile,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CpuProfile>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Evacuator(
    __ptr: *mut unique_ptr_Evacuator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Evacuator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_HeapSnapshot(
    __ptr: *mut unique_ptr_HeapSnapshot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_HeapSnapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Scavenger(
    __ptr: *mut unique_ptr_Scavenger,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Scavenger>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_BlockVector(
    __ptr: *mut unique_ptr_BlockVector,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BlockVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ad17(
    __ptr: *mut *mut unique_ptr_TurbofanCompilationJob,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0bb9(
    __ptr: *mut unique_ptr_TurbofanCompilationJob,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_UpdatingItem(
    __ptr: *mut unique_ptr_UpdatingItem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_UpdatingItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_DelayedEventBase_ptr(
    __ptr: *mut *mut unique_ptr_DelayedEventBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_DelayedEventBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_DelayedEventBase(
    __ptr: *mut unique_ptr_DelayedEventBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DelayedEventBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_QueueImpl(
    __ptr: *mut unique_ptr_QueueImpl,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_QueueImpl>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_AsyncCompileJob(
    __ptr: *mut unique_ptr_AsyncCompileJob,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AsyncCompileJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1d93(
    __ptr: *mut unique_ptr_CompilationEventCallback,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CompilationEventCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_StackMemory(
    __ptr: *mut unique_ptr_StackMemory,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_StackMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_WasmCode(
    __ptr: *mut unique_ptr_WasmCode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_WorkerThread(
    __ptr: *mut unique_ptr_WorkerThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WorkerThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_TraceBufferChunk(
    __ptr: *mut unique_ptr_TraceBufferChunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TraceBufferChunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_V8ConsoleMessage_ptr(
    __ptr: *mut *mut unique_ptr_V8ConsoleMessage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut unique_ptr_V8ConsoleMessage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_V8ConsoleMessage(
    __ptr: *mut unique_ptr_V8ConsoleMessage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_V8ConsoleMessage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_V8DebuggerScript(
    __ptr: *mut unique_ptr_V8DebuggerScript,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_V8DebuggerScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Inspectable(
    __ptr: *mut unique_ptr_Inspectable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Inspectable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_fbd36(
    __ptr: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_SearchMatch_25ae3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_BreakLocation(
    __ptr: *mut unique_ptr_BreakLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__ac730(
    __ptr: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_CallFrame_bd9ae>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_DebugSymbols(
    __ptr: *mut unique_ptr_DebugSymbols,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DebugSymbols>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Location(
    __ptr: *mut unique_ptr_Location,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Location>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_LocationRange(
    __ptr: *mut unique_ptr_LocationRange,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_LocationRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ResolvedBreakpoint(
    __ptr: *mut unique_ptr_ResolvedBreakpoint,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ResolvedBreakpoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Scope(__ptr: *mut unique_ptr_Scope, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ScriptPosition(
    __ptr: *mut unique_ptr_ScriptPosition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ScriptPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_5b65c(
    __ptr: *mut __Cr_unique_ptr_SearchMatch_f5056,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_SearchMatch_f5056>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_03bb(
    __ptr: *mut unique_ptr_CollectGarbageCallback,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CollectGarbageCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b50b(
    __ptr: *mut unique_ptr_SamplingHeapProfileNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SamplingHeapProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_597f(
    __ptr: *mut unique_ptr_SamplingHeapProfileSample,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SamplingHeapProfileSample>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CoverageRange(
    __ptr: *mut unique_ptr_CoverageRange,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CoverageRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_FunctionCoverage(
    __ptr: *mut unique_ptr_FunctionCoverage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_FunctionCoverage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_PositionTickInfo(
    __ptr: *mut unique_ptr_PositionTickInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PositionTickInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ProfileNode(
    __ptr: *mut unique_ptr_ProfileNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ScriptCoverage(
    __ptr: *mut unique_ptr_ScriptCoverage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ScriptCoverage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CallArgument(
    __ptr: *mut unique_ptr_CallArgument,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CallArgument>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__8fe6a(
    __ptr: *mut __Cr_unique_ptr_CallFrame_2b440,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_CallFrame_2b440>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_EntryPreview(
    __ptr: *mut unique_ptr_EntryPreview,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_EntryPreview>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb7a(
    __ptr: *mut unique_ptr_InternalPropertyDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InternalPropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9e6f(
    __ptr: *mut unique_ptr_PrivatePropertyDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PrivatePropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_PropertyDescriptor(
    __ptr: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_PropertyDescriptor_dfb65>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_PropertyPreview(
    __ptr: *mut unique_ptr_PropertyPreview,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_PropertyPreview>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_RemoteObject(
    __ptr: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_RemoteObject_46b3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_6d073(
    __ptr: *mut __Cr_unique_ptr_Domain_c2cac,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Domain_c2cac>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_3365a(
    __ptr: *mut __Cr_unique_ptr_Domain_886c1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_unique_ptr_Domain_886c1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Value(__ptr: *mut unique_ptr_Value, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ce71(__ptr: *mut unordered_map_9342, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unordered_map_9342>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c0ca(__ptr: *mut variant_HistogramUpdate_4b84, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_HistogramUpdate_4b84>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_u8(__ptr: *mut vector_u8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_u16(__ptr: *mut __Cr_vector_u16_afb8d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_vector_u16_afb8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Part(__ptr: *mut vector_Part, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Part>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Node_ptr(
    __ptr: *mut __Cr_vector_Node_ptr_6063a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_vector_Node_ptr_6063a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_DeserializationUnit_ptr(
    __ptr: *mut *mut vector_DeserializationUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_DeserializationUnit(
    __ptr: *mut vector_DeserializationUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_ValueType(__ptr: *mut vector_ValueType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_ValueType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_weak_ptr_NativeModule(
    __ptr: *mut weak_ptr_NativeModule,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<weak_ptr_NativeModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_u8(__ptr: *mut u8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_u32(__ptr: *mut u32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_usize_ptr(__ptr: *mut *mut usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_usize(__ptr: *mut usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_8c98f(
    __ptr: *mut u16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Allocation(
    __ptr: *mut AllocationProfile_Allocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Allocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_390d2(
    __ptr: *mut *mut AllocationProfile_Node,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationProfile_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Node(__ptr: *mut AllocationProfile_Node, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Sample(__ptr: *mut AllocationProfile_Sample, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AllocationProfile_Sample>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CompiledWasmModule(
    __ptr: *mut CompiledWasmModule,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CompiledWasmModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CpuProfileDeoptFrame(
    __ptr: *mut CpuProfileDeoptFrame,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileDeoptFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CpuProfileDeoptInfo(
    __ptr: *mut CpuProfileDeoptInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LineTick(__ptr: *mut CpuProfileNode_LineTick, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfileNode_LineTick>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_ArrayBuffer(
    __ptr: *mut Global_ArrayBuffer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Global_ArrayBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_Object(__ptr: *mut Global_Object, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Global_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_String_(__ptr: *mut Global_String_, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Global_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_Script(
    __ptr: *mut v8_Global_Script_12db9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<v8_Global_Script_12db9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapStatsUpdate(__ptr: *mut HeapStatsUpdate, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<HeapStatsUpdate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UseCounterFeature(
    __ptr: *mut Isolate_UseCounterFeature,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Isolate_UseCounterFeature>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_line_info_t(
    __ptr: *mut JitCodeEvent_line_info_t,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<JitCodeEvent_line_info_t>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Local_Value(__ptr: *mut Local_Value, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Local_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemoryRange(__ptr: *mut MemoryRange, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_12d4f(
    __ptr: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StartupData(__ptr: *mut StartupData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<StartupData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AddressRegion(__ptr: *mut AddressRegion, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AddressRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6015(__ptr: *mut DiscriminatedUnion_f0d8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DiscriminatedUnion_f0d8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SmallVector_OpIndex_2(
    __ptr: *mut SmallVector_OpIndex_2,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SmallVector_OpIndex_2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JSDispatchHandle(__ptr: *mut JSDispatchHandle, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<JSDispatchHandle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UniqueArray_i8(__ptr: *mut UniqueArray_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<UniqueArray_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Vector_const_i8(__ptr: *mut Vector_const_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Vector_const_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Vector_const_u8(__ptr: *mut Vector_const_u8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Vector_const_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_9b692(
    __ptr: *mut BreakLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DebugSymbols(
    __ptr: *mut WasmScript_DebugSymbols,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmScript_DebugSymbols>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ParallelItem_ptr(
    __ptr: *mut *mut ParallelItem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParallelItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Part(__ptr: *mut Part, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Part>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PatternData(__ptr: *mut PatternData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PatternData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PatternItem(__ptr: *mut PatternItem, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PatternItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PatternMap(__ptr: *mut PatternMap, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PatternMap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SharedFunctionInfoAndCount(
    __ptr: *mut SharedFunctionInfoAndCount,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SharedFunctionInfoAndCount>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AllocationObserverCounter(
    __ptr: *mut AllocationCounter_AllocationObserverCounter,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<AllocationCounter_AllocationObserverCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AllocationTraceNode_ptr(
    __ptr: *mut *mut AllocationTraceNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationTraceNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FunctionInfo_ptr(
    __ptr: *mut *mut AllocationTracker_FunctionInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut AllocationTracker_FunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NewCompiledDataForCachedSfi(
    __ptr: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BackgroundMergeTask_NewCompiledDataForCachedSfi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_ea08f(
    __ptr: *mut crate::src::debug::debug::BreakLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<crate::src::debug::debug::BreakLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Builtin(__ptr: *mut Builtin, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Builtin>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BuiltinDensitySlot(
    __ptr: *mut BuiltinsSorter_BuiltinDensitySlot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinsSorter_BuiltinDensitySlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_46ac9(
    __ptr: *mut ChunkedStream_u8_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ChunkedStream_u8_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_68245(
    __ptr: *mut ChunkedStream_u16_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ChunkedStream_u16_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Cluster_ptr(__ptr: *mut *mut Cluster, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Cluster>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CodeCommentEntry(__ptr: *mut CodeCommentEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CodeCommentEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CodeEntry_ptr(__ptr: *mut *mut CodeEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CodeEntryAndPosition(
    __ptr: *mut CodeEntryAndPosition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CodeEntryAndPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ReplacementPart(
    __ptr: *mut CompiledReplacement_ReplacementPart,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CompiledReplacement_ReplacementPart>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ContextWorklistPair(
    __ptr: *mut ContextWorklistPair,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ContextWorklistPair>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ContinuationRecord(
    __ptr: *mut ContinuationRecord,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ContinuationRecord>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CoverageBlock(__ptr: *mut CoverageBlock, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CoverageBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CoverageFunction(__ptr: *mut CoverageFunction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CoverageFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CoverageScript(__ptr: *mut CoverageScript, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CoverageScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SampleInfo_ptr(
    __ptr: *mut *mut CpuProfile_SampleInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut CpuProfile_SampleInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SampleInfo(__ptr: *mut CpuProfile_SampleInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CpuProfile_SampleInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ContextChainElement(
    __ptr: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugEvaluate_ContextBuilder_ContextChainElement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeferredFinalizationJobData(
    __ptr: *mut DeferredFinalizationJobData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DeferredFinalizationJobData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeoptimizationLiteral(
    __ptr: *mut DeoptimizationLiteral,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DeoptimizationLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ValueToMaterialize(
    __ptr: *mut Deoptimizer_ValueToMaterialize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Deoptimizer_ValueToMaterialize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__a41d6(
    __ptr: *mut Deserializer_Isolate_UnresolvedForwardRef,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Deserializer_Isolate_UnresolvedForwardRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__e70e5(
    __ptr: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Deserializer_LocalIsolate_UnresolvedForwardRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d822(
    __ptr: *mut DirectHandleUnchecked_AccessorInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_AccessorInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8920(
    __ptr: *mut DirectHandleUnchecked_AccessorPair,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_AccessorPair>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_BigInt(
    __ptr: *mut DirectHandleUnchecked_BigInt,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_BigInt>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1b28(
    __ptr: *mut DirectHandleUnchecked_ExposedTrustedObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_ExposedTrustedObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d288(
    __ptr: *mut DirectHandleUnchecked_FeedbackCell,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FeedbackCell>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d2f6(
    __ptr: *mut DirectHandleUnchecked_FeedbackVector,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FeedbackVector>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f0fb(
    __ptr: *mut DirectHandleUnchecked_FunctionTemplateInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FunctionTemplateInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_HeapObject(
    __ptr: *mut DirectHandleUnchecked_HeapObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b2a9(
    __ptr: *mut DirectHandleUnchecked_InstructionStream,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InstructionStream>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3bb9(
    __ptr: *mut DirectHandleUnchecked_InterceptorInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InterceptorInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6c42(
    __ptr: *mut DirectHandleUnchecked_InternalizedString,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_InternalizedString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dbef(
    __ptr: *mut DirectHandleUnchecked_JSGeneratorObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSGeneratorObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_43a8(
    __ptr: *mut DirectHandleUnchecked_JSMessageObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSMessageObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_JSPromise(
    __ptr: *mut DirectHandleUnchecked_JSPromise,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSPromise>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_JSReceiver(
    __ptr: *mut DirectHandleUnchecked_JSReceiver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSReceiver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_Map(
    __ptr: *mut DirectHandleUnchecked_Map,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_Object(
    __ptr: *mut DirectHandleUnchecked_Object,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_Script(
    __ptr: *mut DirectHandleUnchecked_Script,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_Script>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d7b8(
    __ptr: *mut DirectHandleUnchecked_SourceTextModule,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_SourceTextModule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_String_(
    __ptr: *mut DirectHandleUnchecked_String_,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_JSAny(
    __ptr: *mut DirectHandleUnchecked_JSAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_96d1(
    __ptr: *mut DirectHandleUnchecked_WasmModuleObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_WasmModuleObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_621c(
    __ptr: *mut DirectHandleUnchecked_WasmTagObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_WasmTagObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ElementsKind(__ptr: *mut ElementsKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ElementsKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BuiltinLookupEntry(
    __ptr: *mut EmbeddedData_BuiltinLookupEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EmbeddedData_BuiltinLookupEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LayoutDescription(
    __ptr: *mut EmbeddedData_LayoutDescription,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EmbeddedData_LayoutDescription>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_f9c00(
    __ptr: *mut EmbedderGraphImpl_Edge,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EmbedderGraphImpl_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EntrySourceLocation(
    __ptr: *mut EntrySourceLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EntrySourceLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExternalPointerSlot(
    __ptr: *mut ExternalPointerSlot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ExternalPointerSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_af8f(
    __ptr: *mut FinalizeUnoptimizedCompilationData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FinalizeUnoptimizedCompilationData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Flag_ptr(__ptr: *mut *mut Flag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Flag(__ptr: *mut Flag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FrameSummary(__ptr: *mut FrameSummary, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FrameSummary>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Name(__ptr: *mut FuncNameInferrer_Name, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FuncNameInferrer_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FunctionLiteral_ptr(
    __ptr: *mut *mut FunctionLiteral,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut FunctionLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_efce5(
    __ptr: *mut GCCallbacks_CallbackData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GCCallbacks_CallbackData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_56d6b(
    __ptr: *mut GCCallbacksInSafepoint_CallbackData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GCCallbacksInSafepoint_CallbackData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GCRootsProvider_ptr(
    __ptr: *mut *mut GCRootsProvider,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut GCRootsProvider>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_e7a3a(
    __ptr: *mut *mut GlobalHandles_Node,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut GlobalHandles_Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PendingPhantomCallback(
    __ptr: *mut GlobalHandles_PendingPhantomCallback,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GlobalHandles_PendingPhantomCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_BytecodeArray(
    __ptr: *mut Handle_BytecodeArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_BytecodeArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_Code(__ptr: *mut Handle_Code, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Code>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_HeapObject(
    __ptr: *mut Handle_HeapObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_JSFunction(
    __ptr: *mut Handle_JSFunction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_JSObject(__ptr: *mut Handle_JSObject, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_JSTypedArray(
    __ptr: *mut Handle_JSTypedArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSTypedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_Map(__ptr: *mut Handle_Map, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_NativeContext(
    __ptr: *mut Handle_NativeContext,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_NativeContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_Object(__ptr: *mut Handle_Object, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_PrototypeInfo(
    __ptr: *mut Handle_PrototypeInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_PrototypeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_ScopeInfo(__ptr: *mut Handle_ScopeInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_ScopeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_Script(__ptr: *mut Handle_Script, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Script>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_SharedFunctionInfo(
    __ptr: *mut Handle_SharedFunctionInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_SharedFunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9248(__ptr: *mut Handle_3ca6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_3ca6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapEntry_ptr(__ptr: *mut *mut HeapEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapEntry(__ptr: *mut HeapEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<HeapEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapGraphEdge_ptr(
    __ptr: *mut *mut HeapGraphEdge,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapGraphEdge(__ptr: *mut HeapGraphEdge, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapObjectAllocationTracker_ptr(
    __ptr: *mut *mut HeapObjectAllocationTracker,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapObjectAllocationTracker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapObjectReferenceType(
    __ptr: *mut HeapObjectReferenceType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectReferenceType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EntryInfo(
    __ptr: *mut HeapObjectsMap_EntryInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectsMap_EntryInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TimeInterval(
    __ptr: *mut HeapObjectsMap_TimeInterval,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HeapObjectsMap_TimeInterval>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_IsCompiledScope(__ptr: *mut IsCompiledScope, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<IsCompiledScope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Isolate_ptr(__ptr: *mut *mut Isolate, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Isolate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_4fd20(
    __ptr: *mut JsonParser_u8_JsonContinuation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<JsonParser_u8_JsonContinuation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_abc12(
    __ptr: *mut JsonParser_u16_JsonContinuation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<JsonParser_u16_JsonContinuation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JsonProperty(__ptr: *mut JsonProperty, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<JsonProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JumpInfo(
    __ptr: *mut JumpOptimizationInfo_JumpInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<JumpOptimizationInfo_JumpInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JumpTableInfoEntry(
    __ptr: *mut JumpTableInfoEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<JumpTableInfoEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Label_ptr(__ptr: *mut *mut Label, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Label>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LargePage_ptr(__ptr: *mut *mut LargePage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut LargePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Job_ptr(
    __ptr: *mut *mut LazyCompileDispatcher_Job,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut LazyCompileDispatcher_Job>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalHeap_ptr(__ptr: *mut *mut LocalHeap, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut LocalHeap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Array(
    __ptr: *mut LocalUnchecked_Array,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Context(
    __ptr: *mut LocalUnchecked_Context,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Message(
    __ptr: *mut LocalUnchecked_Message,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Message>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Module(
    __ptr: *mut LocalUnchecked_Module,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Name(
    __ptr: *mut LocalUnchecked_Name,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Object(
    __ptr: *mut LocalUnchecked_Object,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_Value(
    __ptr: *mut LocalUnchecked_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LogEventListener_ptr(
    __ptr: *mut *mut LogEventListener,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut LogEventListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MachineRepresentation(
    __ptr: *mut MachineRepresentation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MachineRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MachineType(__ptr: *mut MachineType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MachineType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PooledVirtualMemory(
    __ptr: *mut MemoryPool_PooledVirtualMemory,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryPool_PooledVirtualMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MigrationObserver_ptr(
    __ptr: *mut *mut MigrationObserver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut MigrationObserver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MutablePage_ptr(__ptr: *mut *mut MutablePage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut MutablePage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_3518a(
    __ptr: *mut *mut crate::src::heap::normal_page::NormalPage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::heap::normal_page::NormalPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NumberFormatSpan(__ptr: *mut NumberFormatSpan, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NumberFormatSpan>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectData(__ptr: *mut ObjectStats_ObjectData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ObjectStats_ObjectData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InlinedFunctionHolder(
    __ptr: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<OptimizedCompilationInfo_InlinedFunctionHolder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_eeac2(
    __ptr: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParserBase_Parser_DeclarationParsingResult_Declaration>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_14fd4(
    __ptr: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParserBase_PreParser_DeclarationParsingResult_Declaration>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PerClientSafepointData(
    __ptr: *mut PerClientSafepointData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PerClientSafepointData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PinnedObjectEntry(
    __ptr: *mut PinnedObjectEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PinnedObjectEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PooledPage(__ptr: *mut PooledPage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PooledPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Position(__ptr: *mut Position, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Position>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PrivateMember(__ptr: *mut PrivateMember, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PrivateMember>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ProfileNode_ptr(__ptr: *mut *mut ProfileNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ProfileNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PropertyDescriptor(
    __ptr: *mut PropertyDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PropertyDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExternalPointerRegistryEntry(
    __ptr: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TrustedPointerRegistryEntry(
    __ptr: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ReadOnlyPage_ptr(
    __ptr: *mut *mut ReadOnlyPage,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ReadOnlyPage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Scope_ptr(__ptr: *mut *mut Scope, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_e15b9(
    __ptr: *mut SegmentedTable_f810_Segment,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_f810_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_7a1a8(
    __ptr: *mut SegmentedTable_63dc_Segment,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_63dc_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_bb727(
    __ptr: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_JSDispatchEntry_536870912_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_2661e(
    __ptr: *mut SegmentedTable_6649_Segment,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTable_6649_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Stream(
    __ptr: *mut SegmentsIterator_Segment_CompactionResult_Stream,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentsIterator_Segment_CompactionResult_Stream>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SerializeEmbedderFieldsCallback(
    __ptr: *mut SerializeEmbedderFieldsCallback,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SerializeEmbedderFieldsCallback>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BackrefLocation(
    __ptr: *mut Serializer_BackrefLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Serializer_BackrefLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SerializableContext(
    __ptr: *mut SnapshotCreatorImpl_SerializableContext,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotCreatorImpl_SerializableContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SnapshotData_ptr(
    __ptr: *mut *mut SnapshotData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut SnapshotData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourcePositionInfo(
    __ptr: *mut SourcePositionInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SourcePositionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourcePositionTuple(
    __ptr: *mut SourcePositionTable_SourcePositionTuple,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SourcePositionTable_SourcePositionTuple>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourceScopeInfo(__ptr: *mut SourceScopeInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourceScopeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourceScopeUse(__ptr: *mut SourceScopeUse, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourceScopeUse>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_a98e4(
    __ptr: *mut *mut StringForwardingTable_Block,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut StringForwardingTable_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ConcurrentMajorSweeper(
    __ptr: *mut Sweeper_ConcurrentMajorSweeper,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Sweeper_ConcurrentMajorSweeper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ConcurrentMinorSweeper(
    __ptr: *mut Sweeper_ConcurrentMinorSweeper,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Sweeper_ConcurrentMinorSweeper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_Context(__ptr: *mut Tagged_Context, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_HeapObject(
    __ptr: *mut Tagged_HeapObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_Map(__ptr: *mut Tagged_Map, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_Object(__ptr: *mut Tagged_Object, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_SharedFunctionInfo(
    __ptr: *mut Tagged_SharedFunctionInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_SharedFunctionInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_String_(__ptr: *mut Tagged_String_, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_WeakArrayList(
    __ptr: *mut Tagged_WeakArrayList,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_WeakArrayList>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TaggedImpl_1_usize(
    __ptr: *mut TaggedImpl_1_usize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TaggedImpl_1_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TracedNodeBlock_ptr(
    __ptr: *mut *mut TracedNodeBlock,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TracedNodeBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_iterator(__ptr: *mut TranslatedFrame_iterator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedFrame_iterator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TranslatedFrame(__ptr: *mut TranslatedFrame, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectPosition(
    __ptr: *mut TranslatedState_ObjectPosition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedState_ObjectPosition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TranslatedValue(__ptr: *mut TranslatedValue, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TranslatedValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TrustedPointerTableEntry_ptr(
    __ptr: *mut *mut TrustedPointerTableEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TrustedPointerTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TurbofanCompilationJob_ptr_ptr(
    __ptr: *mut *mut *mut TurbofanCompilationJob,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TurbofanCompilationJob_ptr(
    __ptr: *mut *mut TurbofanCompilationJob,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TurbofanCompilationJob>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypedSlot(__ptr: *mut TypedSlots_TypedSlot, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypedSlots_TypedSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_23fe0(
    __ptr: *mut Utf8ExternalStreamingStream_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Utf8ExternalStreamingStream_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_c6b19(
    __ptr: *mut *mut Variable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_VirtualMemory(__ptr: *mut VirtualMemory, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<VirtualMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MarkingItem(
    __ptr: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Zone_ptr(__ptr: *mut *mut Zone, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Zone>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BaselineCompilerTask(
    __ptr: *mut BaselineCompilerTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BaselineCompilerTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_69d19(
    __ptr: *mut WasmIntoJSInlinerImpl_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmIntoJSInlinerImpl_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_42d2d(
    __ptr: *mut *mut crate::src::compiler::schedule::BasicBlock,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::compiler::schedule::BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CaseInfo(__ptr: *mut CaseInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CaseInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0225(
    __ptr: *mut *mut CodeAssemblerExceptionHandlerLabel,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeAssemblerExceptionHandlerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_35289(
    __ptr: *mut Edge,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InstructionOperand(
    __ptr: *mut InstructionOperand,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<InstructionOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ScheduleGraphNode_ptr(
    __ptr: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut InstructionScheduler_ScheduleGraphNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MapRef(__ptr: *mut MapRef, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MapRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MoveOperands_ptr(
    __ptr: *mut *mut MoveOperands,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut MoveOperands>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Node_ptr_ptr(__ptr: *mut *mut *mut Node, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_069de(
    __ptr: *mut *mut Node,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_1eea8(
    __ptr: *mut Type,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StatsScope_ptr(
    __ptr: *mut *mut ZoneStats_StatsScope,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ZoneStats_StatsScope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_8e043(
    __ptr: *mut *mut Block,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Instr(__ptr: *mut FrameStateData_Instr, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FrameStateData_Instr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GeneratorSplitEdge(
    __ptr: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GraphBuildingNodeProcessor_GeneratorSplitEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemoryRepresentation(
    __ptr: *mut MemoryRepresentation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OpIndex(__ptr: *mut OpIndex, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OpIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RegisterRepresentation(
    __ptr: *mut RegisterRepresentation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<RegisterRepresentation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_bb22a(
    __ptr: *mut FieldValuesTable_Snapshot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FieldValuesTable_Snapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_8d980(
    __ptr: *mut SnapshotTable_ValueType_Snapshot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotTable_ValueType_Snapshot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Case(__ptr: *mut SwitchOp_Case, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SwitchOp_Case>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_3d281(
    __ptr: *mut crate::src::compiler::turboshaft::types::Type,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<crate::src::compiler::turboshaft::types::Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_BigInt(__ptr: *mut V_BigInt, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_BigInt>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Boolean(__ptr: *mut V_Boolean, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Boolean>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_HeapObject(__ptr: *mut V_HeapObject, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_HeapObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_InternalizedString(
    __ptr: *mut V_InternalizedString,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<V_InternalizedString>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Map(__ptr: *mut V_Map, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Map>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Object(__ptr: *mut V_Object, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Smi(__ptr: *mut V_Smi, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Smi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_String_(__ptr: *mut V_String_, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2ae8(__ptr: *mut V_4d42, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_4d42>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Union_HeapNumber_Undefined(
    __ptr: *mut V_Union_HeapNumber_Undefined,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<V_Union_HeapNumber_Undefined>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Union_Smi_HeapNumber_Undefined(
    __ptr: *mut V_Union_Smi_HeapNumber_Undefined,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<V_Union_Smi_HeapNumber_Undefined>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Number(__ptr: *mut V_Number, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Number>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_WasmFuncRef(__ptr: *mut V_WasmFuncRef, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_WasmFuncRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Any(__ptr: *mut V_Any, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Any>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Float64(__ptr: *mut V_Float64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Float64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Word32(__ptr: *mut V_Word32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Word32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V_Word64(__ptr: *mut V_Word64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V_Word64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeinterleaveLoadCandidate(
    __ptr: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_DeinterleaveLoadCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DotCandidate(
    __ptr: *mut WasmShuffleAnalyzer_DotCandidate,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_DotCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NarrowShuffleCandidate(
    __ptr: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleAnalyzer_NarrowShuffleCandidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeinterleaveLoad(
    __ptr: *mut WasmShuffleReducer_c6d1_DeinterleaveLoad,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleReducer_c6d1_DeinterleaveLoad>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeinterleaveLoadShuffle(
    __ptr: *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Move(
    __ptr: *mut ExceptionHandlerTrampolineBuilder_Move,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ExceptionHandlerTrampolineBuilder_Move>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_a5567(
    __ptr: *mut *mut BasicBlock,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut BasicBlock>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ControlNode_ptr(__ptr: *mut *mut ControlNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ControlNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeferredCodeInfo_ptr(
    __ptr: *mut *mut DeferredCodeInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut DeferredCodeInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EagerDeoptInfo_ptr(
    __ptr: *mut *mut EagerDeoptInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut EagerDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StackEntry(
    __ptr: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HAMT_ValueNode_ptr_Range_Iterator__StackEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_98421(
    __ptr: *mut *mut KnaMap_58f6_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_58f6_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_8f02a(
    __ptr: *mut *mut KnaMap_58f6_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_58f6_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_f4927(
    __ptr: *mut *mut KnaMap_0f6e_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_0f6e_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_76215(
    __ptr: *mut *mut KnaMap_0f6e_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_0f6e_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1a7de(
    __ptr: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_AvailableExpression_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_421cc(
    __ptr: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_AvailableExpression_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_20fec(
    __ptr: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_PropertyKey_959f_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_f9629(
    __ptr: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_PropertyKey_959f_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1046d(
    __ptr: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_c1cd4(
    __ptr: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_52892(
    __ptr: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_cac61(
    __ptr: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LazyDeoptInfo_ptr(
    __ptr: *mut *mut LazyDeoptInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut LazyDeoptInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LoopUsedNodes(
    __ptr: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LiveRangeAndNextUseProcessor_LoopUsedNodes>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UntaggingKind(
    __ptr: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MaglevPhiRepresentationSelector_UntaggingKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MaglevVariableInfo(
    __ptr: *mut MaglevVariableInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MaglevVariableInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_ad738(
    __ptr: *mut *mut crate::src::maglev::maglev_ir::Node,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut crate::src::maglev::maglev_ir::Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NodeBase_ptr(__ptr: *mut *mut NodeBase, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut NodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SpillSlotInfo(
    __ptr: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<StraightForwardRegisterAllocator_SpillSlotInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_2b2e3(
    __ptr: *mut *mut SubgraphBase_3fd1_Variable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut SubgraphBase_3fd1_Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ValueNode_ptr(__ptr: *mut *mut ValueNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ValueNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_VirtualObject_ptr(
    __ptr: *mut *mut VirtualObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut VirtualObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BytecodeArgument(__ptr: *mut BytecodeArgument, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgument>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BytecodeArgumentCheck(
    __ptr: *mut BytecodeArgumentCheck,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgumentCheck>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BytecodeArgumentMapping(
    __ptr: *mut BytecodeArgumentMapping,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeArgumentMapping>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CharacterRange(__ptr: *mut CharacterRange, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CharacterRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BigUnit(
    __ptr: *mut CompilationUnitQueues_BigUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CompilationUnitQueues_BigUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NonblockingPriorityUnit(
    __ptr: *mut CompilationUnitQueues_NonblockingPriorityUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CompilationUnitQueues_NonblockingPriorityUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EntryBuilder(
    __ptr: *mut DebugSideTableBuilder_EntryBuilder,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTableBuilder_EntryBuilder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_4156e(
    __ptr: *mut Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WeakScriptHandle(__ptr: *mut WeakScriptHandle, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WeakScriptHandle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NameMap(__ptr: *mut NameMap, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NameMap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CallTarget(__ptr: *mut CallTarget, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CallTarget>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CanonicalTypeIndex(
    __ptr: *mut CanonicalTypeIndex,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CanonicalTypeIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_5360a(
    __ptr: *mut ConstantExpressionInterface_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ConstantExpressionInterface_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CustomSectionOffset(
    __ptr: *mut CustomSectionOffset,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CustomSectionOffset>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CachedDebuggingCode(
    __ptr: *mut DebugInfoImpl_CachedDebuggingCode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugInfoImpl_CachedDebuggingCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_16797(
    __ptr: *mut DebugSideTable_Entry_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTable_Entry_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_29afc(
    __ptr: *mut DebugSideTable_Entry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTable_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DeserializationUnit(
    __ptr: *mut DeserializationUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DeserializationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GlobalTraceEntry(__ptr: *mut GlobalTraceEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<GlobalTraceEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InliningTree_ptr(
    __ptr: *mut *mut InliningTree,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut InliningTree>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LabelInfo(__ptr: *mut LabelInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LabelInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LiftoffRegister(__ptr: *mut LiftoffRegister, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffRegister>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Slot(__ptr: *mut LiftoffStackSlots_Slot, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffStackSlots_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LiftoffVarState(__ptr: *mut LiftoffVarState, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LiftoffVarState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemoryTraceEntry(__ptr: *mut MemoryTraceEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryTraceEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ModuleTypeIndex(__ptr: *mut ModuleTypeIndex, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ModuleTypeIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Line(__ptr: *mut MultiLineStringBuilder_Line, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MultiLineStringBuilder_Line>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CodeSpaceData(
    __ptr: *mut NativeModule_CodeSpaceData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<NativeModule_CodeSpaceData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RecGroup(__ptr: *mut OffsetsProvider_RecGroup, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OffsetsProvider_RecGroup>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RefTypeKind(__ptr: *mut RefTypeKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RefTypeKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeDefinition(__ptr: *mut TypeDefinition, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypeDefinition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UnpublishedWasmCode(
    __ptr: *mut UnpublishedWasmCode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<UnpublishedWasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ValueType(__ptr: *mut ValueType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ValueType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmCode_ptr(__ptr: *mut *mut WasmCode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WasmCode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmCompilationResult(
    __ptr: *mut WasmCompilationResult,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmCompilationResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmCompilationUnit(
    __ptr: *mut WasmCompilationUnit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmCompilationUnit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmDataSegment(__ptr: *mut WasmDataSegment, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmDataSegment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmElemSegment(__ptr: *mut WasmElemSegment, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmElemSegment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmExport(__ptr: *mut WasmExport, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmExport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmFunction(__ptr: *mut WasmFunction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmFunctionBuilder_ptr(
    __ptr: *mut *mut WasmFunctionBuilder,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WasmFunctionBuilder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmGlobal(__ptr: *mut WasmGlobal, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmImport(__ptr: *mut WasmImport, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmInitExpr(__ptr: *mut WasmInitExpr, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmInitExpr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmMemory(__ptr: *mut WasmMemory, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmMemory>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmStringRefLiteral(
    __ptr: *mut WasmStringRefLiteral,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmStringRefLiteral>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmTable(__ptr: *mut WasmTable, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmTable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmTag(__ptr: *mut WasmTag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmTag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WellKnownImport(__ptr: *mut WellKnownImport, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WellKnownImport>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WireBytesRef(__ptr: *mut WireBytesRef, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WireBytesRef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExportData(__ptr: *mut ExportData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ExportData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5ac1(
    __ptr: *mut GarbageCollectionFullMainThreadIncrementalMark,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GarbageCollectionFullMainThreadIncrementalMark>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_931f(
    __ptr: *mut GarbageCollectionFullMainThreadIncrementalSweep,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GarbageCollectionFullMainThreadIncrementalSweep>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DelayedEntry(
    __ptr: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DefaultForegroundTaskRunner_DelayedEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WorkerThread_ptr(
    __ptr: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Sampler_ptr(__ptr: *mut *mut Sampler, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Sampler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_f9fdb(
    __ptr: *mut ErrorSupport_Segment,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ErrorSupport_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EnvelopeEncoder(__ptr: *mut EnvelopeEncoder, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EnvelopeEncoder>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_f7117(
    __ptr: *mut *mut State,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_d36a9(
    __ptr: *mut State,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EntryMirror(__ptr: *mut EntryMirror, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EntryMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DisassemblyChunk(__ptr: *mut DisassemblyChunk, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DisassemblyChunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InternalPropertyMirror(
    __ptr: *mut InternalPropertyMirror,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<InternalPropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PrivatePropertyMirror(
    __ptr: *mut PrivatePropertyMirror,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PrivatePropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PropertyMirror(__ptr: *mut PropertyMirror, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PropertyMirror>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_String16(__ptr: *mut String16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<String16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CachedScript_ptr(
    __ptr: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut V8DebuggerAgentImpl_CachedScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CachedScript(
    __ptr: *mut V8DebuggerAgentImpl_CachedScript,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<V8DebuggerAgentImpl_CachedScript>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapSnapshotTask_ptr(
    __ptr: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ProfileDescriptor(
    __ptr: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<V8ProfilerAgentImpl_ProfileDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V8StackFrame(__ptr: *mut V8StackFrame, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V8StackFrame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V8StackTraceId(__ptr: *mut V8StackTraceId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V8StackTraceId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_V8URLBreakpoint(__ptr: *mut V8URLBreakpoint, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<V8URLBreakpoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ContainerState(
    __ptr: *mut ValueParserHandler_ContainerState,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ValueParserHandler_ContainerState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DictionaryValue_ptr(
    __ptr: *mut *mut DictionaryValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut DictionaryValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fn(
    __ptr: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_void_ptr(__ptr: *mut *mut rt::c_void, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut rt::c_void>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_pair_i32_Node_ptr(__ptr: *mut pair_i32_Node_ptr, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_pair_span_const_u8_span_const_u8(
    __ptr: *mut pair_span_const_u8_span_const_u8,
    __align: usize,
) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_eeb8(__ptr: *mut pair_span_const_u8_f2cd, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_CaseInfo(__ptr: *mut CaseInfo, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_Case(__ptr: *mut SwitchOp_Case, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_Tree_ptr(__ptr: *mut *mut Tree, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_WasmExport(__ptr: *mut WasmExport, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

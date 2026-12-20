// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId};
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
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
use crate::lib::__atomic::atomic::atomic_bool;
use crate::lib::__hash_table::__hash_node_base___hash_node_string_void_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr,
};
use crate::lib::__memory::pointer_traits::{
    __Cr___to_address_const_i8_i8_ptr_141_8dbbd, __to_address_usize, pointer_traits_7a08,
    pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits___tree_node_string_void_ptr_ptr, pointer_traits_caf2,
    pointer_traits_ee1e, pointer_traits_f678, pointer_traits_pair_const_string_string_ptr,
    pointer_traits_pair_const_string_usize_ptr,
};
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
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_2ade, __tree_node_7f6d, __tree_node_base_void_ptr,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{
    pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_i32_i32, pair_string_string,
    pair_usize_usize,
};
use crate::lib::forward_list::{
    __forward_begin_node_2fe8, __forward_begin_node_9703, __forward_begin_node_a489, __forward_begin_node_d2f0,
    __forward_begin_node_ffaf, __forward_list_node_399f, __forward_list_node_564b,
    __forward_list_node_HeapNumberRequest_void_ptr, __forward_list_node_MessageDetails_void_ptr,
    __forward_list_node_const_AstRawString_ptr_void_ptr,
};
use crate::lib::regex::{__state_i8, csub_match, ssub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::ast::{Expression, FunctionLiteral, ObjectLiteralProperty, Statement};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::small_vector::SmallVector_OpIndex_2;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::{Vector_InliningTree_ptr, Vector_const_i8, Vector_const_u8};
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
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::codegen::source_position::{SourcePositionInfo, WasmInliningPosition};
use crate::src::common::globals::{SpeculationMode, WasmCodePointer};
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{InstructionOperand, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{
    LiveRange, SpillRange, TopLevelLiveRange, UseInterval, UsePosition,
};
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, LoopInfo};
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::{ControlEquivalence_Bracket, ControlEquivalence_DFSStackEntry};
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
};
use crate::src::compiler::turboshaft::operations::{EffectHandler, Simd128BinopOp_Kind, Simd128UnaryOp_Kind, SwitchOp_Case};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_LogEntry, FieldValuesTable_Snapshot, FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35,
    SnapshotTableEntry_MapMaskAndOr_NoKeyData, SnapshotTableEntry_OpIndex_VariableData,
    SnapshotTableEntry_Type_NoKeyData, SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_ObjectField, SnapshotTableEntry_ValueType_NoKeyData,
    SnapshotTableEntry_bool_NoKeyData, SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_LogEntry,
    SnapshotTable_8e6a_Snapshot, SnapshotTable_8e6a_SnapshotData, SnapshotTable_MapMaskAndOr_LogEntry,
    SnapshotTable_MapMaskAndOr_Snapshot, SnapshotTable_MapMaskAndOr_SnapshotData,
    SnapshotTable_OpIndex_VariableData_LogEntry, SnapshotTable_OpIndex_VariableData_Snapshot,
    SnapshotTable_OpIndex_VariableData_SnapshotData, SnapshotTable_Type_LogEntry, SnapshotTable_Type_Snapshot,
    SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_LogEntry, SnapshotTable_ValueNode_ptr_Snapshot,
    SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_LogEntry, SnapshotTable_ValueType_Snapshot,
    SnapshotTable_ValueType_SnapshotData, SnapshotTable_bool_LogEntry, SnapshotTable_bool_Snapshot,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_LogEntry,
    SnapshotTable_const_ValueNode_ptr_Snapshot, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c, turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0cb1_Entry, ValueNumberingReducer_0d5c_Entry, ValueNumberingReducer_22df_Entry,
    ValueNumberingReducer_40e2_Entry, ValueNumberingReducer_490a_Entry, ValueNumberingReducer_5545_Entry,
    ValueNumberingReducer_584f_Entry, ValueNumberingReducer_5969_Entry, ValueNumberingReducer_5f26_Entry,
    ValueNumberingReducer_60ea_Entry, ValueNumberingReducer_6aca_Entry, ValueNumberingReducer_6f0a_Entry,
    ValueNumberingReducer_8925_Entry, ValueNumberingReducer_d082_Entry, ValueNumberingReducer_d617_Entry,
    ValueNumberingReducer_dc90_Entry, ValueNumberingReducer_ed69_Entry, ValueNumberingReducer_ee82_Entry,
    ValueNumberingReducer_eec5_Entry,
};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::Value;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
use crate::src::copies::lib::__atomic::atomic::atomic_WellKnownImport;
use crate::src::copies::lib::__hash_table::{
    __Cr___hash_node_base_a514_5a514, __Cr___hash_node_base_a514_fa514, __hash_node_057e, __hash_node_0605,
    __hash_node_099e, __hash_node_0e35, __hash_node_1443, __hash_node_1d02, __hash_node_203f, __hash_node_2387,
    __hash_node_29fa, __hash_node_2d10, __hash_node_2ed0, __hash_node_3bf9, __hash_node_4a94, __hash_node_4b0f,
    __hash_node_51ec, __hash_node_5227, __hash_node_54bb, __hash_node_5591, __hash_node_5a41, __hash_node_5af7,
    __hash_node_5bed, __hash_node_6196, __hash_node_65cb, __hash_node_67c9, __hash_node_6e32, __hash_node_6f99,
    __hash_node_7495, __hash_node_7615, __hash_node_7c43, __hash_node_7c4a, __hash_node_8ab7, __hash_node_9117,
    __hash_node_911d, __hash_node_9a30, __hash_node_String16_void_ptr, __hash_node_a2cf, __hash_node_a67a,
    __hash_node_a6ad, __hash_node_a7c8, __hash_node_ab28, __hash_node_af08, __hash_node_b42f, __hash_node_b8cc,
    __hash_node_base_00db, __hash_node_base_0370, __hash_node_base_03cf, __hash_node_base_0443, __hash_node_base_075a,
    __hash_node_base_0a34, __hash_node_base_0df2, __hash_node_base_11ab, __hash_node_base_1206, __hash_node_base_12ee,
    __hash_node_base_1402, __hash_node_base_1586, __hash_node_base_187c, __hash_node_base_1928, __hash_node_base_197b,
    __hash_node_base_1d6a, __hash_node_base_1f8b, __hash_node_base_1fcb, __hash_node_base_215a, __hash_node_base_216b,
    __hash_node_base_222c, __hash_node_base_23a4, __hash_node_base_240e, __hash_node_base_274b, __hash_node_base_279e,
    __hash_node_base_28e0, __hash_node_base_2aa0, __hash_node_base_2d7e, __hash_node_base_32de, __hash_node_base_336e,
    __hash_node_base_3395, __hash_node_base_343e, __hash_node_base_347d, __hash_node_base_39ca, __hash_node_base_3bbe,
    __hash_node_base_3cb5, __hash_node_base_3e37, __hash_node_base_3e5e, __hash_node_base_3f41, __hash_node_base_3f67,
    __hash_node_base_40d4, __hash_node_base_4107, __hash_node_base_4466, __hash_node_base_44e6, __hash_node_base_4589,
    __hash_node_base_46a5, __hash_node_base_4707, __hash_node_base_4850, __hash_node_base_48e7, __hash_node_base_4974,
    __hash_node_base_49ad, __hash_node_base_4a4c, __hash_node_base_4a58, __hash_node_base_4b55, __hash_node_base_4bd9,
    __hash_node_base_4c23, __hash_node_base_4fd1, __hash_node_base_4fdb, __hash_node_base_50f7, __hash_node_base_5474,
    __hash_node_base_566a, __hash_node_base_575d, __hash_node_base_576a, __hash_node_base_5c7a, __hash_node_base_5dc5,
    __hash_node_base_5e1b, __hash_node_base_621a, __hash_node_base_624e, __hash_node_base_6428, __hash_node_base_6dec,
    __hash_node_base_6e17, __hash_node_base_6f96, __hash_node_base_7111, __hash_node_base_72bd, __hash_node_base_736b,
    __hash_node_base_751e, __hash_node_base_7968, __hash_node_base_7b51, __hash_node_base_7ba7, __hash_node_base_7c32,
    __hash_node_base_7ca1, __hash_node_base_812e, __hash_node_base_8385, __hash_node_base_83ab, __hash_node_base_8480,
    __hash_node_base_8610, __hash_node_base_86ab, __hash_node_base_8948, __hash_node_base_8a54, __hash_node_base_8a6b,
    __hash_node_base_8ca3, __hash_node_base_8d79, __hash_node_base_90ec, __hash_node_base_91b8, __hash_node_base_920d,
    __hash_node_base_9321, __hash_node_base_949c, __hash_node_base_9697, __hash_node_base_972f, __hash_node_base_9739,
    __hash_node_base_9d25, __hash_node_base_9e93, __hash_node_base_9eba,
    __hash_node_base___hash_node_Builtin_void_ptr_ptr, __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    __hash_node_base___hash_node_i32_ptr_void_ptr_ptr, __hash_node_base___hash_node_i32_void_ptr_ptr,
    __hash_node_base___hash_node_u32_void_ptr_ptr, __hash_node_base_a2c4, __hash_node_base_a3bc, __hash_node_base_a64b,
    __hash_node_base_a809, __hash_node_base_a8e8, __hash_node_base_a917, __hash_node_base_ab82, __hash_node_base_ad8e,
    __hash_node_base_afbc, __hash_node_base_b089, __hash_node_base_b21d, __hash_node_base_b5af, __hash_node_base_b790,
    __hash_node_base_b8d3, __hash_node_base_b91b, __hash_node_base_b968, __hash_node_base_b990, __hash_node_base_bb67,
    __hash_node_base_bc70, __hash_node_base_bd74, __hash_node_base_be2e, __hash_node_base_bf86, __hash_node_base_c07d,
    __hash_node_base_c0bd, __hash_node_base_c2fb, __hash_node_base_c47a, __hash_node_base_c782, __hash_node_base_c8a3,
    __hash_node_base_c8c2, __hash_node_base_c997, __hash_node_base_c9f8, __hash_node_base_cd1f, __hash_node_base_ce3c,
    __hash_node_base_ce89, __hash_node_base_d106, __hash_node_base_d268, __hash_node_base_d2f5, __hash_node_base_d668,
    __hash_node_base_d69b, __hash_node_base_d7aa, __hash_node_base_d7d3, __hash_node_base_d89f, __hash_node_base_ddde,
    __hash_node_base_de23, __hash_node_base_e0f6, __hash_node_base_e199, __hash_node_base_e1ce, __hash_node_base_e37f,
    __hash_node_base_e528, __hash_node_base_e612, __hash_node_base_e8f9, __hash_node_base_e959, __hash_node_base_eb0c,
    __hash_node_base_ecac, __hash_node_base_ed8e, __hash_node_base_edbe, __hash_node_base_ef42, __hash_node_base_f02a,
    __hash_node_base_f4a0, __hash_node_base_f731, __hash_node_base_fade, __hash_node_base_fafc, __hash_node_base_fb85,
    __hash_node_base_fc49, __hash_node_base_fdff, __hash_node_bd3b, __hash_node_c0d8, __hash_node_c1bf,
    __hash_node_c5af, __hash_node_cae0, __hash_node_d457, __hash_node_d494, __hash_node_df8d, __hash_node_e6e8,
    __hash_node_e770, __hash_node_eaaf, __hash_node_eacd, __hash_node_ebb4, __hash_node_f2c3, __hash_node_f2e5,
    __hash_node_f523, __hash_node_f869,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_BreakLocation_ptr_0e1bb, __Cr___wrap_iter_CallbackData_ptr_855c7,
    __Cr___wrap_iter_CallbackData_ptr_f6f0e, __Cr___wrap_iter_Entry_ptr_8e023,
    __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d, __Cr___wrap_iter_const_Kind_ptr_15281,
    __Cr___wrap_iter_const_Kind_ptr_d300a, __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321, __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86, __wrap_iter_0d59, __wrap_iter_14cf, __wrap_iter_2cb0,
    __wrap_iter_2ed5, __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_9cd7,
    __wrap_iter_AddressRegion_ptr, __wrap_iter_AllocationObserverCounter_ptr, __wrap_iter_AllocationObserver_ptr_ptr,
    __wrap_iter_BasePage_ptr_ptr, __wrap_iter_BuiltinDensitySlot_ptr, __wrap_iter_CaseInfo_ptr,
    __wrap_iter_Cluster_ptr_ptr, __wrap_iter_CompilationDependency_ptr_ptr, __wrap_iter_CoverageBlock_ptr,
    __wrap_iter_HeapBase_ptr_ptr, __wrap_iter_HeapSnapshotTask_ptr_ptr, __wrap_iter_Isolate_ptr_ptr,
    __wrap_iter_Job_ptr_ptr, __wrap_iter_LargePage_ptr_ptr, __wrap_iter_LogEventListener_ptr_ptr,
    __wrap_iter_MemoryRange_ptr, __wrap_iter_MoveListener_ptr_ptr, __wrap_iter_MutablePage_ptr_ptr,
    __wrap_iter_NumberFormatSpan_ptr, __wrap_iter_ObjectData_ptr, __wrap_iter_PooledPage_ptr,
    __wrap_iter_PooledVirtualMemory_ptr, __wrap_iter_Sampler_ptr_ptr, __wrap_iter_SharedFunctionInfoAndCount_ptr,
    __wrap_iter_String16_ptr, __wrap_iter_SweepingState_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_Variable_ptr_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_WasmCompilationUnit_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_WeakScriptHandle_ptr, __wrap_iter_Zone_ptr_ptr, __wrap_iter_a013,
    __wrap_iter_const_BasePage_ptr_ptr, __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr,
    __wrap_iter_const_ExternalPointerTag_ptr, __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __wrap_iter_const_ValueNode_ptr_ptr, __wrap_iter_const_WasmMemory_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_dceb, __wrap_iter_e13a, __wrap_iter_eba5, __wrap_iter_ed40,
    __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_fn_ptr, __wrap_iter_i32_ptr,
    __wrap_iter_pair_usize_NormalPage_ptr_ptr, __wrap_iter_pair_usize_u32_ptr, __wrap_iter_pair_usize_usize_ptr,
    __wrap_iter_u32_ptr, __wrap_iter_u8_ptr, __wrap_iter_unique_ptr_CpuProfile_ptr,
    __wrap_iter_unique_ptr_HeapSnapshot_ptr, __wrap_iter_unique_ptr_WasmCode_ptr,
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
    unique_ptr_WasmFunctionCoverageData, unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::{
    __Cr___tree_node_Segment_void_ptr_06d8a, __Cr___tree_node_Segment_void_ptr_0e26b,
    __Cr___tree_node_Segment_void_ptr_9b7e3, __Cr___tree_node_Segment_void_ptr_b157e, __tree_node_00c2,
    __tree_node_0184, __tree_node_020e, __tree_node_05fb, __tree_node_084e, __tree_node_0dde, __tree_node_0f1e,
    __tree_node_117c, __tree_node_11e7, __tree_node_1ad7, __tree_node_1af7, __tree_node_1f21, __tree_node_24fd,
    __tree_node_2807, __tree_node_2b94, __tree_node_2cbb, __tree_node_3004, __tree_node_3008, __tree_node_3144,
    __tree_node_3428, __tree_node_36ca, __tree_node_384f, __tree_node_3baf, __tree_node_3bdf, __tree_node_3e1f,
    __tree_node_43a7, __tree_node_44d3, __tree_node_47d6, __tree_node_47e4, __tree_node_48d6, __tree_node_4a0d,
    __tree_node_4ae9, __tree_node_5033, __tree_node_5333, __tree_node_53ab, __tree_node_5666, __tree_node_5714,
    __tree_node_59ea, __tree_node_5e68, __tree_node_6134, __tree_node_6270, __tree_node_651f, __tree_node_66eb,
    __tree_node_685b, __tree_node_6a12, __tree_node_6ae1, __tree_node_6d9e, __tree_node_732c, __tree_node_73e4,
    __tree_node_73f1, __tree_node_77c2, __tree_node_7b5e, __tree_node_817c, __tree_node_81d7, __tree_node_8291,
    __tree_node_8293, __tree_node_84b9, __tree_node_8aee, __tree_node_8b9f, __tree_node_8be6, __tree_node_8e2d,
    __tree_node_8e5b, __tree_node_8f77, __tree_node_9127, __tree_node_93b1, __tree_node_954c, __tree_node_967c,
    __tree_node_97ae, __tree_node_97bc, __tree_node_9c0f, __tree_node_9cf2, __tree_node_9f1a,
    __tree_node_AddressRegion_void_ptr, __tree_node_BasicBlock_ptr_void_ptr, __tree_node_Builtin_void_ptr,
    __tree_node_Candidate_void_ptr, __tree_node_ElementsKind_void_ptr, __tree_node_Handle_SourceTextModule_void_ptr,
    __tree_node_HeapObjectHeader_ptr_void_ptr, __tree_node_Impl_ptr_void_ptr,
    __tree_node_InlinedAllocation_ptr_void_ptr, __tree_node_InstructionOperand_void_ptr,
    __tree_node_LiveRange_ptr_void_ptr, __tree_node_Node_ptr_void_ptr, __tree_node_OpIndex_void_ptr,
    __tree_node_PropertyKey_void_ptr, __tree_node_RpoNumber_void_ptr, __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    __tree_node_String16_void_ptr, __tree_node_Tagged_AccessorPair_void_ptr, __tree_node_ValueNode_ptr_void_ptr,
    __tree_node_Variable_ptr_void_ptr, __tree_node_WeakCallbackItem_void_ptr,
    __tree_node___value_type_f64_u32_void_ptr, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u32_bool_void_ptr, __tree_node___value_type_u32_i32_void_ptr,
    __tree_node___value_type_u32_string_void_ptr, __tree_node___value_type_u32_u32_void_ptr,
    __tree_node___value_type_u8_u8_void_ptr, __tree_node___value_type_usize_i32_void_ptr,
    __tree_node___value_type_usize_u32_void_ptr, __tree_node_a021, __tree_node_a0cb, __tree_node_a2d9,
    __tree_node_a337, __tree_node_a56f, __tree_node_a66a, __tree_node_adf4, __tree_node_ae1d, __tree_node_b09d,
    __tree_node_b17c, __tree_node_b1f7, __tree_node_b2bc, __tree_node_b63b, __tree_node_b6a4, __tree_node_b6f5,
    __tree_node_b798, __tree_node_ba8e, __tree_node_bafa, __tree_node_bb96, __tree_node_bc6c, __tree_node_bd7b,
    __tree_node_c255, __tree_node_c9a1, __tree_node_cc8f, __tree_node_const_Block_ptr_void_ptr,
    __tree_node_const_MemoryChunk_ptr_void_ptr, __tree_node_d1cc, __tree_node_d1ff, __tree_node_d314, __tree_node_d317,
    __tree_node_d3eb, __tree_node_d506, __tree_node_daaa, __tree_node_dafc, __tree_node_e1ab, __tree_node_e44b,
    __tree_node_e851, __tree_node_eb0c, __tree_node_ebeb, __tree_node_efc7, __tree_node_f220, __tree_node_f711,
    __tree_node_f713, __tree_node_f73a, __tree_node_fa79, __tree_node_i32_void_ptr,
    __tree_node_shared_ptr_NativeModule_void_ptr, __tree_node_string_view_void_ptr,
    __tree_node_tuple_ValueNode_ptr_i32_void_ptr, __tree_node_u16_void_ptr, __tree_node_u32_void_ptr,
    __tree_node_usize_void_ptr, __tree_node_void_ptr_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, __Cr_pair_const_Node_ptr_FieldInfo_d297f,
    __Cr_pair_const_OpIndex_BaseData_6c8c3, __Cr_pair_const_void_ptr_usize_3db30, __Cr_pair_const_void_ptr_usize_ee42e,
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_01e1, pair_0776,
    pair_0809, pair_08b5, pair_0cf4, pair_1640, pair_1c35, pair_1e97, pair_24f3, pair_252d, pair_265f, pair_2ce0,
    pair_303e, pair_3580, pair_3980, pair_399f, pair_3afd, pair_3fd4, pair_41d9, pair_454e, pair_4b1c, pair_4d17,
    pair_5713, pair_58c7, pair_6a94, pair_6c8f, pair_6cf0, pair_6e40, pair_70af, pair_71a7, pair_71cf, pair_7640,
    pair_7c56, pair_7cc8, pair_82de, pair_8a5b, pair_8f31, pair_90cb, pair_9265, pair_9527, pair_9d2f,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_InstanceType_MapRef, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_Nestability_unique_ptr_Task, pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr,
    pair_String16_5977, pair_Tagged_String__i32, pair_ValueNode_ptr_InputLocation, pair_VariableProxy_ptr_i32,
    pair_Variable_ptr_Variable_ptr, pair_a11d, pair_a2f2, pair_a4c2, pair_b3e6, pair_c629, pair_c714, pair_c823,
    pair_c9b4, pair_cce8, pair_cfb2, pair_const_AstRawString_ptr_Entry_ptr, pair_const_BasicBlock_ptr_Block_ptr,
    pair_const_BasicBlock_ptr_Node_ptr, pair_const_Block_ptr_IterationCount, pair_const_Block_ptr_LoopInfo,
    pair_const_Builtin_CallProbabilities, pair_const_Builtin_CallProbability, pair_const_Builtin_Cluster_ptr,
    pair_const_Builtin_c3f5, pair_const_Builtin_u32, pair_const_Bytecode_0f59, pair_const_DeoptFrame_ptr_i32,
    pair_const_Handle_HeapObject_usize, pair_const_Impl_ptr_Node_ptr, pair_const_Impl_ptr_vector_Node_ptr,
    pair_const_InstructionOperand_i32, pair_const_Isolate_ptr_HeadAndTail, pair_const_JSDispatchHandle_u32,
    pair_const_Key_5a77, pair_const_Label_ptr_vector_i32, pair_const_LoadOp_ptr_b329,
    pair_const_MapRef_ZoneVector_MapRef, pair_const_MoveKey_usize, pair_const_MutablePage_ptr_isize,
    pair_const_NodeBase_ptr_OpIndex, pair_const_Node_ptr_89b7, pair_const_Node_ptr_ba2b, pair_const_Node_ptr_bool,
    pair_const_Node_ptr_c34f, pair_const_Node_ptr_e8ba, pair_const_Node_ptr_i32, pair_const_OpIndex_99ac,
    pair_const_OpIndex_OpIndex, pair_const_OpIndex_PackNode_ptr, pair_const_OpIndex_ValueType, pair_const_OpIndex_dd4e,
    pair_const_OpIndex_de11, pair_const_OpIndex_usize, pair_const_PendingAssessment_ptr_i32,
    pair_const_RootIndex_RootConstant_ptr, pair_const_RpoNumber_2a84, pair_const_RpoNumber_2ac4,
    pair_const_RpoNumber_a982, pair_const_Scope_ptr_i32, pair_const_String16_011b, pair_const_String16_041c,
    pair_const_String16_094e, pair_const_String16_50e4, pair_const_String16_7018, pair_const_String16_BreakpointInfo,
    pair_const_String16_unique_ptr_Value, pair_const_String16_unordered_set_i32, pair_const_String16_vector_i32,
    pair_const_Tagged_Map_7408, pair_const_Tagged_Smi_u32, pair_const_ThreadId_3104,
    pair_const_TopLevelLiveRange_ptr_Vote, pair_const_TopLevelLiveRange_ptr_i32, pair_const_V8RuntimeAgentImpl_ptr_i32,
    pair_const_ValueNode_ptr_NodeUse, pair_const_ValueNode_ptr_Range, pair_const_Variable_Node_ptr,
    pair_const_Vector_const_u32_Tree_ptr, pair_const_VirtualObject_ptr_i32, pair_const_Zone_ptr_usize,
    pair_const_f64_u32, pair_const_f64_unique_ptr_Task, pair_const_i32_3936, pair_const_i32_3b35, pair_const_i32_534b,
    pair_const_i32_5ad5, pair_const_i32_5d17, pair_const_i32_6dc7, pair_const_i32_71f1, pair_const_i32_7628,
    pair_const_i32_8970, pair_const_i32_BasicBlock_ptr, pair_const_i32_CaseClause_ptr, pair_const_i32_Constant,
    pair_const_i32_ContextScopeInfo, pair_const_i32_Environment_ptr, pair_const_i32_Global_Value,
    pair_const_i32_Handle_Object, pair_const_i32_Handle_ScopeInfo, pair_const_i32_Handle_Script,
    pair_const_i32_InductionVariable_ptr, pair_const_i32_Int32Constant_ptr, pair_const_i32_JumpInfo,
    pair_const_i32_Node_ptr, pair_const_i32_OsrScopeState, pair_const_i32_PerContextData,
    pair_const_i32_PhiMapValue_ptr, pair_const_i32_ProfileStackTrace, pair_const_i32_ScheduleGraphNode_ptr,
    pair_const_i32_ScriptData, pair_const_i32_Segment, pair_const_i32_SmallVector_i32_32,
    pair_const_i32_SmiConstant_ptr, pair_const_i32_String16, pair_const_i32_Tagged_ScopeInfo,
    pair_const_i32_V8DebuggerId, pair_const_i32_Variable, pair_const_i32_cd36, pair_const_i32_cecd,
    pair_const_i32_de31, pair_const_i32_ee60, pair_const_i32_f71e, pair_const_i32_i32, pair_const_i32_set_Builtin,
    pair_const_i32_unordered_set_i32, pair_const_i32_usize, pair_const_i32_vector_Sampler_ptr,
    pair_const_i32_vector_i32, pair_const_i8_ptr_i32, pair_const_isize_649c, pair_const_isize_IntPtrConstant_ptr,
    pair_const_isize_Node_ptr, pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32,
    pair_const_pair_i32_i32_i32, pair_const_pair_i32_i8_Node_ptr, pair_const_pair_isize_i8_Node_ptr,
    pair_const_pair_isize_isize_i32, pair_const_pair_usize_usize_bool, pair_const_pair_usize_usize_u32,
    pair_const_string_Builtin, pair_const_string_InstanceType, pair_const_string_MeasureUnit,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_const_string,
    pair_const_string_d470, pair_const_string_efc8, pair_const_string_i32, pair_const_string_pair_usize_usize,
    pair_const_string_unique_ptr_Calendar, pair_const_string_vector_Flag_ptr, pair_const_u32_47c0, pair_const_u32_4915,
    pair_const_u32_6641, pair_const_u32_BranchHint, pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority,
    pair_const_u32_FunctionTypeFeedback, pair_const_u32_MovableLabel, pair_const_u32_NameMap,
    pair_const_u32_NodeObservation_ptr, pair_const_u32_State, pair_const_u32_Uint32Constant_ptr,
    pair_const_u32_VirtualObject_ptr, pair_const_u32_WireBytesRef, pair_const_u32_acfb, pair_const_u32_bool,
    pair_const_u32_e47d, pair_const_u32_string, pair_const_u32_u32, pair_const_u32_usize_ptr,
    pair_const_u32_vector_UniqueArray_i8, pair_const_u32_vector_pair_u32_u8, pair_const_u32_vector_u32,
    pair_const_u8_ptr_5332, pair_const_u8_u8, pair_const_usize_013f, pair_const_usize_0dee, pair_const_usize_418c,
    pair_const_usize_70c8, pair_const_usize_Cancelable_ptr, pair_const_usize_CodeEntryMapInfo,
    pair_const_usize_Float64Constant_ptr, pair_const_usize_Global_Context, pair_const_usize_HeapConstant_ptr,
    pair_const_usize_JitAllocation, pair_const_usize_JitPage_ptr, pair_const_usize_RangeStack,
    pair_const_usize_WasmCodePointer, pair_const_usize_WasmCode_ptr, pair_const_usize_const_u16_ptr,
    pair_const_usize_const_u8_ptr, pair_const_usize_i32, pair_const_usize_u32, pair_const_usize_unique_ptr_WasmCode,
    pair_const_usize_unique_ptr_i8_array, pair_const_usize_vector_usize, pair_const_usize_void_ptr,
    pair_const_void_ptr_43a2, pair_const_void_ptr_6be0, pair_const_void_ptr_HeadAndTail,
    pair_const_void_ptr_const_void_ptr, pair_const_void_ptr_ptr_u8_ptr, pair_const_void_ptr_void_ptr_ptr, pair_d8d8,
    pair_df50, pair_e8fa, pair_f37d, pair_f3ab, pair_f7aa, pair_fa6c, pair_i32_Label_ptr, pair_i32_Node_ptr,
    pair_i32_String16, pair_i32_V8StackTraceId, pair_i32_ValueNode_ptr, pair_i32_usize, pair_i8_i8,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_string_f64,
    pair_u32_CallTargetVector, pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8, pair_usize_NormalPage_ptr,
    pair_usize_const_i8_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, __Cr_vector_u16_afb8d, vector_DeserializationUnit, vector_Part, vector_ValueType,
    vector_u8,
};
use crate::src::copies::lib::list::{
    __list_node_2e71, __list_node_BFEntry_void_ptr, __list_node_Bracket_void_ptr, __list_node_BytecodeLabel_void_ptr,
    __list_node_EntryBuilder_void_ptr, __list_node_Lookaround_ptr_void_ptr, __list_node_Request_void_ptr,
    __list_node_base_4327, __list_node_base_75da, __list_node_base_BFEntry_void_ptr, __list_node_base_Bracket_void_ptr,
    __list_node_base_BytecodeLabel_void_ptr, __list_node_base_EntryBuilder_void_ptr,
    __list_node_base_Lookaround_ptr_void_ptr, __list_node_base_Request_void_ptr, __list_node_base_u32_void_ptr,
    __list_node_d1f4, __list_node_u32_void_ptr,
};
use crate::src::copies::lib::map::{__map_const_iterator_2e1c, __map_const_iterator_c9b9};
use crate::src::copies::lib::span::span_const_i8;
use crate::src::copies::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_ValueNode_ptr_i32, tuple_const_i8_ptr_0dbc,
    tuple_const_i8_ptr_601b, tuple_u32_u32_u32,
};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::WasmScript_DebugSymbols;
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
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
    DirectHandleUnchecked_WasmModuleObject, DirectHandleUnchecked_WasmTagObject, DirectHandle_AccessorInfo,
    DirectHandle_ExposedTrustedObject, DirectHandle_FunctionTemplateInfo, DirectHandle_InstructionStream,
    DirectHandle_InterceptorInfo, DirectHandle_InternalizedString, DirectHandle_Map, DirectHandle_Object,
    DirectHandle_Script, DirectHandle_String_, Handle_3ca6, Handle_BytecodeArray, Handle_Code, Handle_HeapObject,
    Handle_InState_SourceTextModule_5_6, Handle_JSFunction, Handle_JSObject, Handle_JSTypedArray, Handle_Map,
    Handle_NativeContext, Handle_Object, Handle_PrototypeInfo, Handle_ScopeInfo, Handle_Script,
    Handle_SharedFunctionInfo, Handle_String_, Handle_TrustedObject,
};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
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
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData, GCRootsProvider};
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
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyChunk, V8DebuggerAgentImpl_CachedScript};
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation};
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::hamt::{HAMT_ValueNode_ptr_Range, HAMT_ValueNode_ptr_Range_Iterator__StackEntry};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{ControlNode, EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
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
    Tagged_Context, Tagged_HeapObject, Tagged_NativeContext, Tagged_Object, Tagged_SharedFunctionInfo,
    Tagged_WeakArrayList,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::parsing::parser_base::{
    ParserBase_Parser_DeclarationParsingResult_Declaration, ParserBase_PreParser_DeclarationParsingResult_Declaration,
};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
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
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_LastInputIndex, NfaInterpreter_u8_LastInputIndex,
};
use crate::src::regexp::regexp_ast::{Capture, CharacterRange, Interval, Tree};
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
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::canonical_types::{
    TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup, TypeCanonicalizer_CanonicalType,
};
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    CatchCase, HandlerCase, ValueBase_FullValidationTag, ValueBase_NoValidationTag,
};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::{BodyGen_CatchCase, ExportData};
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, RefTypeKind, ValueKind, ValueType,
};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::{NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CallTarget, NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction,
    WasmGlobal, WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder_WasmDataSegment};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_u16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_u16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e326 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_97d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_73ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2710 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e074 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_98b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4002 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_af6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_2739_c2739 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_988c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_90ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u8_u8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7401 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_208d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e541 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u32_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0216 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_db77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cd44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ba1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_usize_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_usize_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e5ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8390 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0390 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_73a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c04d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_447c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_93c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2331 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dfea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ce1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6860 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c405 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a73a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6097 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b8a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_05c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_20eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_67e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d71d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_548c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_u8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_AddressRegion_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_CanonicalGroup_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b7b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c478 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8956 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_406f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3c31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c6d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a2b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b2e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a985 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4650 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ef8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_749a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_72ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0637 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3acb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e108 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2363 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6461 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2b10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ee15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_63ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5033 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f550 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9df8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_848d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2dbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4a03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_33bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0cbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6960 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9242 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_89c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0ac6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7075 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c63f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4288 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1beb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5932 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a271 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9070 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5b6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1fe6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4b5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_32df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e85d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8719 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bf13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4595 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9653 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4076 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_688f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_16f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_677f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d014 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6aaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f409 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_04cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a6e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f371 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0d31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a549 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_678e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_17e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d2a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a628 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ff8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_82b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0d3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_300f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4bf4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_07d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_060e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_029f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_48e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a737 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e7df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5b24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bc73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f9b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3bbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0683 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_727c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a016 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_855d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c019 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b6c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_76fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d8e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_50e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d70b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_38af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_27b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0cb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_db0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f933 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_23a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cb75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c0f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0c23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_650c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c8df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_af82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9f73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b68b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fcbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9a8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b22a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_705d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ea45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6c06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9c64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_64f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ad6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c17b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6636 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1b84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_134c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4631 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a34e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1b4c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9201 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2866 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9e12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2966 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e8b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9775 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4bfc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3706 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_acd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_375a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a40f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a02d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5f3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7882 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ff6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dac1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_02ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_effe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_u32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_Request_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_Bracket_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b387 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_BFEntry_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_63fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1cae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3ffd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5ed9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_60bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_219a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c7bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_35c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f42f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_384a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2fee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7eba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cf59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_453d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_df14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7085 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_85f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f077 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e37e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efa7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6a5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6052 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3f71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f358 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f78f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_edf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2708 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_39b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cfb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_6895_16895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_30de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_043f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5375 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7770 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_52a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4181 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_55b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_be8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_764a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e409 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_609c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ecfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8ce5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2bcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5db4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c489 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bfd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3365 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_14c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6ca1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6b14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_71f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2161 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ca42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2398 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_2739_52739 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d783 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1103 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d494 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6fcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2d60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_50bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0277 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_767a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f7f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_092c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u16_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_62cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0941 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8395 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9a39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_i32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6a5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_106e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d919 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_722d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_49f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8e42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cdf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_89f2_f89f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_74fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_18b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5105 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9576 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ed9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_560a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4515 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b796 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b2e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7148 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8dfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c5d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cc67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_229d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_23ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7f42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e107 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fe5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b7c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2d7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b347 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_635c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ea60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_46eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8a15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_940b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_914b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9993 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_abca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_633e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_add3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_060b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5202 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2223 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7d8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9859 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a812 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_52bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a8d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2fc8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_51a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8ebd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3bd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d403 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2c22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a8a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ab1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bcd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_66ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bd24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3071 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3220 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_26b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2e49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_70fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3eab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0af0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2bae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_937e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5da7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e1e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ad90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_869c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_6895_46895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_da47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d512 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c313 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_522b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e2ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_154b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_726a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c6ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1f3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b591 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c761 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c132 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b6f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f8f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0b75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_27bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_93e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8dd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f82d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7918 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_usize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_Builtin_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aec3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_38ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a789 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3932 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_57f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8b9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_OpIndex_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_034b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3042 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_58da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f2d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d245 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_f64_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_OsrScopeState_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Segment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b455 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_set_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f43b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5c1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c4eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9704 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d24f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_vector_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_47f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b830 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Global_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_08e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_ScriptData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Handle_Object_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9621 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Handle_Script_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_JumpInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3d4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5d69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6bb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0c45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c978 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_89f2_989f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_276b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e4ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_801a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b801 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_06f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_String16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d39c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c583 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_V8DebuggerId_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_219c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_isize_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3424 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f182 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_pair_i32_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5a01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_74da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f4aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_36c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2c7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_420f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cdf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2679 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6044 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_PhaseStats_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d263 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a694 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5918 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c60e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_vector_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0667 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_usize_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2416 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4951 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8555 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_MovableLabel_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_NameMap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7886 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_WireBytesRef_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_651d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_036e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_584f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9bdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_08fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_34ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_baae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_RangeStack_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_547c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_JitPage_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7765 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c651 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aa3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3f21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3986 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7dc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d94a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Builtin_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_39fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9e1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dcc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f002 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_923f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_792a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a3e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f71e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_21ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Tagged_Smi_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_MoveKey_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b36a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_33bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_081e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_43ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9946 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2527 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2110 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f713 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fca2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7c1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_OpIndex_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_BaseData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_ValueType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_02be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8898 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_513a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1bb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f85e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3951 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9604 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b632 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5413 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e26d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a6f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_62cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cbdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b754 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3cc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_422f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f8ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b77b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2ef7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bfa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0160 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d782 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a4c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0531 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_66c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b336 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3eda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9042 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_34e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7fdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_527a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a2d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Scope_ptr_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Zone_ptr_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cd20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_603b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a52d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Node_ptr_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Node_ptr_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_082d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_da9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a62d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_77be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_831a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2422 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_213d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b268 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a913 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fc00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a319 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4185 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_616d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_795a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ee9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3abd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_be7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0029 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_Bracket_ptr {
    pub _empty: u8,
}

impl pointer_traits_u16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut u16) -> *mut u16 { __r }
}

impl pointer_traits_const_u16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const u16) -> *const u16 { __r }
}

impl pointer_traits_const_pair_const_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_i32) -> *const pair_const_i32_i32 { __r }
}

impl pointer_traits_0256 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_set_Builtin) -> *const pair_const_i32_set_Builtin { __r }
}

impl pointer_traits_e326 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_f71e) -> *const pair_const_i32_f71e { __r }
}

impl pointer_traits_6d72 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_8970) -> *const pair_const_i32_8970 { __r }
}

impl pointer_traits_7b58 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_3b35) -> *const pair_const_i32_3b35 { __r }
}

impl pointer_traits_1227 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Global_Value) -> *const pair_const_i32_Global_Value { __r }
}

impl pointer_traits_97d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_CaseClause_ptr) -> *const pair_const_i32_CaseClause_ptr { __r }
}

impl pointer_traits_f1fb {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Handle_Script) -> *const pair_const_i32_Handle_Script { __r }
}

impl pointer_traits_65db {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Constant) -> *const pair_const_i32_Constant { __r }
}

impl pointer_traits_73ac {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_i32_InductionVariable_ptr,
    ) -> *const pair_const_i32_InductionVariable_ptr {
        __r
    }
}

impl pointer_traits_2710 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_cecd) -> *const pair_const_i32_cecd { __r }
}

impl pointer_traits_e074 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_String16) -> *const pair_const_i32_String16 { __r }
}

impl pointer_traits_98b6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_isize_649c) -> *const pair_const_isize_649c { __r }
}

impl pointer_traits_4002 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_i32_i32_i32) -> *const pair_const_pair_i32_i32_i32 { __r }
}

impl pointer_traits_9ae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_isize_isize_i32) -> *const pair_const_pair_isize_isize_i32 {
        __r
    }
}

impl pointer_traits_b642 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_usize_usize_bool) -> *const pair_const_pair_usize_usize_bool {
        __r
    }
}

impl pointer_traits_00f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_265f) -> *const pair_265f { __r }
}

impl pointer_traits_af6a {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_a2f2) -> *const pair_a2f2 { __r }
}

impl __Cr_pointer_traits_2739_c2739 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_const_string) -> *const pair_const_string_const_string {
        __r
    }
}

impl pointer_traits_d5cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_OrderedStats) -> *const pair_const_string_OrderedStats {
        __r
    }
}

impl pointer_traits_988c {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_PhaseStats) -> *const pair_const_string_PhaseStats { __r }
}

impl pointer_traits_90ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_9d2f) -> *const pair_9d2f { __r }
}

impl pointer_traits_7b72 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u8_ptr_5332) -> *const pair_const_u8_ptr_5332 { __r }
}

impl pointer_traits_const_pair_const_u8_u8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u8_u8) -> *const pair_const_u8_u8 { __r }
}

impl pointer_traits_7401 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_vector_pair_u32_u8,
    ) -> *const pair_const_u32_vector_pair_u32_u8 {
        __r
    }
}

impl pointer_traits_208d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_6641) -> *const pair_const_u32_6641 { __r }
}

impl pointer_traits_const_pair_const_u32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_u32) -> *const pair_const_u32_u32 { __r }
}

impl pointer_traits_56c9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_usize_ptr) -> *const pair_const_u32_usize_ptr { __r }
}

impl pointer_traits_e541 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_BranchHint) -> *const pair_const_u32_BranchHint { __r }
}

impl pointer_traits_65d7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_4915) -> *const pair_const_u32_4915 { __r }
}

impl pointer_traits_const_pair_const_u32_State_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_State) -> *const pair_const_u32_State { __r }
}

impl pointer_traits_0216 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_VirtualObject_ptr) -> *const pair_const_u32_VirtualObject_ptr {
        __r
    }
}

impl pointer_traits_fb16 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_BranchHintMap) -> *const pair_const_u32_BranchHintMap { __r }
}

impl pointer_traits_db77 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_CompilationPriority,
    ) -> *const pair_const_u32_CompilationPriority {
        __r
    }
}

impl pointer_traits_cd44 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_FunctionTypeFeedback,
    ) -> *const pair_const_u32_FunctionTypeFeedback {
        __r
    }
}

impl pointer_traits_4ba1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_0dee) -> *const pair_const_usize_0dee { __r }
}

impl pointer_traits_const_pair_const_usize_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_u32) -> *const pair_const_usize_u32 { __r }
}

impl pointer_traits_const_pair_const_usize_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_usize) -> *const pair_const_usize_usize { __r }
}

impl pointer_traits_e5ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_RangeStack) -> *const pair_const_usize_RangeStack { __r }
}

impl pointer_traits_8390 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_JitAllocation) -> *const pair_const_usize_JitAllocation {
        __r
    }
}

impl pointer_traits_0390 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_JitPage_ptr) -> *const pair_const_usize_JitPage_ptr { __r }
}

impl pointer_traits_73a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_WasmCode_ptr) -> *const pair_const_usize_WasmCode_ptr { __r }
}

impl pointer_traits_c04d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_08b5) -> *const pair_08b5 { __r }
}

impl pointer_traits_447c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_AstRawString_ptr_Entry_ptr,
    ) -> *const pair_const_AstRawString_ptr_Entry_ptr {
        __r
    }
}

impl pointer_traits_93c0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_Builtin_CallProbability,
    ) -> *const pair_const_Builtin_CallProbability {
        __r
    }
}

impl pointer_traits_2331 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_c714) -> *const pair_c714 { __r }
}

impl pointer_traits_dfea {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_cfb2) -> *const pair_cfb2 { __r }
}

impl pointer_traits_4ce1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_1e97) -> *const pair_1e97 { __r }
}

impl pointer_traits_6860 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Variable_Node_ptr) -> *const pair_const_Variable_Node_ptr { __r }
}

impl pointer_traits_c405 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_Block_ptr_IterationCount,
    ) -> *const pair_const_Block_ptr_IterationCount {
        __r
    }
}

impl pointer_traits_a73a {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Block_ptr_LoopInfo) -> *const pair_const_Block_ptr_LoopInfo { __r }
}

impl pointer_traits_81e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_OpIndex_ValueType) -> *const pair_const_OpIndex_ValueType { __r }
}

impl pointer_traits_0a64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Bytecode_0f59) -> *const pair_const_Bytecode_0f59 { __r }
}

impl pointer_traits_6097 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_c9b4) -> *const pair_c9b4 { __r }
}

impl pointer_traits_19d4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_String16_unique_ptr_Value,
    ) -> *const pair_const_String16_unique_ptr_Value {
        __r
    }
}

impl pointer_traits_b8a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_89b7) -> *const pair_const_Node_ptr_89b7 { __r }
}

impl pointer_traits_05c5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_Node_ptr_FieldInfo_d297f,
    ) -> *const __Cr_pair_const_Node_ptr_FieldInfo_d297f {
        __r
    }
}

impl pointer_traits_20eb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __r
    }
}

impl pointer_traits_67e2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_c34f) -> *const pair_const_Node_ptr_c34f { __r }
}

impl pointer_traits_d71d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_ba2b) -> *const pair_const_Node_ptr_ba2b { __r }
}

impl pointer_traits_548c {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_5713) -> *const pair_5713 { __r }
}

impl pointer_traits_19c3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_void_ptr_6be0) -> *const pair_const_void_ptr_6be0 { __r }
}

impl pointer_traits_const_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const string) -> *const string { __r }
}

impl pointer_traits_const_u8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const u8) -> *const u8 { __r }
}

impl pointer_traits_const_AddressRegion_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const AddressRegion) -> *const AddressRegion { __r }
}

impl pointer_traits_const_CanonicalGroup_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const TypeCanonicalizer_CanonicalGroup) -> *const TypeCanonicalizer_CanonicalGroup {
        __r
    }
}

impl pointer_traits_0f51 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> *const TypeCanonicalizer_CanonicalSingletonGroup {
        __r
    }
}

impl pointer_traits_b7b7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_2fe8) -> *mut __forward_begin_node_2fe8 { __r }
}

impl pointer_traits_c478 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_9703) -> *mut __forward_begin_node_9703 { __r }
}

impl pointer_traits_8956 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_a489) -> *mut __forward_begin_node_a489 { __r }
}

impl pointer_traits_406f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_d2f0) -> *mut __forward_begin_node_d2f0 { __r }
}

impl pointer_traits_3c31 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_ffaf) -> *mut __forward_begin_node_ffaf { __r }
}

impl pointer_traits_c6d8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
    ) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_a2b9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_list_node_399f) -> *mut __forward_list_node_399f { __r }
}

impl pointer_traits_b2e9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_list_node_564b) -> *mut __forward_list_node_564b { __r }
}

impl pointer_traits_6ee9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_HeapNumberRequest_void_ptr,
    ) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
        __r
    }
}

impl pointer_traits_a985 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_MessageDetails_void_ptr,
    ) -> *mut __forward_list_node_MessageDetails_void_ptr {
        __r
    }
}

impl pointer_traits_4650 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3f41) -> *mut __hash_node_base_3f41 { __r }
}

impl pointer_traits_ef8a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e0f6) -> *mut __hash_node_base_e0f6 { __r }
}

impl pointer_traits_9794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c997) -> *mut __hash_node_base_c997 { __r }
}

impl pointer_traits_749a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1d6a) -> *mut __hash_node_base_1d6a { __r }
}

impl pointer_traits_d842 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_949c) -> *mut __hash_node_base_949c { __r }
}

impl pointer_traits_72ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_86ab) -> *mut __hash_node_base_86ab { __r }
}

impl pointer_traits_0637 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ab82) -> *mut __hash_node_base_ab82 { __r }
}

impl pointer_traits_3acb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_e108 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_i32_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_i32_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_1487 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3e5e) -> *mut __hash_node_base_3e5e { __r }
}

impl pointer_traits_b1d8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3e37) -> *mut __hash_node_base_3e37 { __r }
}

impl pointer_traits_2363 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_2aa0) -> *mut __hash_node_base_2aa0 { __r }
}

impl pointer_traits_7e06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1402) -> *mut __hash_node_base_1402 { __r }
}

impl pointer_traits_5779 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_72bd) -> *mut __hash_node_base_72bd { __r }
}

impl pointer_traits_6461 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_afbc) -> *mut __hash_node_base_afbc { __r }
}

impl pointer_traits_2b10 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_736b) -> *mut __hash_node_base_736b { __r }
}

impl pointer_traits_ee15 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9321) -> *mut __hash_node_base_9321 { __r }
}

impl pointer_traits_63ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_621a) -> *mut __hash_node_base_621a { __r }
}

impl pointer_traits_5033 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4a4c) -> *mut __hash_node_base_4a4c { __r }
}

impl pointer_traits_f550 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_00db) -> *mut __hash_node_base_00db { __r }
}

impl pointer_traits_9df8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_274b) -> *mut __hash_node_base_274b { __r }
}

impl pointer_traits_848d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_2d7e) -> *mut __hash_node_base_2d7e { __r }
}

impl pointer_traits_2dbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_347d) -> *mut __hash_node_base_347d { __r }
}

impl pointer_traits_4a03 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ce3c) -> *mut __hash_node_base_ce3c { __r }
}

impl pointer_traits_33bf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_39ca) -> *mut __hash_node_base_39ca { __r }
}

impl pointer_traits_0cbc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d7aa) -> *mut __hash_node_base_d7aa { __r }
}

impl pointer_traits_6960 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_49ad) -> *mut __hash_node_base_49ad { __r }
}

impl pointer_traits_9242 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1f8b) -> *mut __hash_node_base_1f8b { __r }
}

impl pointer_traits_89c0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c2fb) -> *mut __hash_node_base_c2fb { __r }
}

impl pointer_traits_0ac6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8a6b) -> *mut __hash_node_base_8a6b { __r }
}

impl pointer_traits_7075 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4466) -> *mut __hash_node_base_4466 { __r }
}

impl pointer_traits_c63f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_576a) -> *mut __hash_node_base_576a { __r }
}

impl pointer_traits_8d37 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_edbe) -> *mut __hash_node_base_edbe { __r }
}

impl pointer_traits_4288 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3395) -> *mut __hash_node_base_3395 { __r }
}

impl pointer_traits_1beb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e8f9) -> *mut __hash_node_base_e8f9 { __r }
}

impl pointer_traits_5932 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4b55) -> *mut __hash_node_base_4b55 { __r }
}

impl pointer_traits_a271 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8ca3) -> *mut __hash_node_base_8ca3 { __r }
}

impl pointer_traits_9070 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_197b) -> *mut __hash_node_base_197b { __r }
}

impl pointer_traits_f106 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8610) -> *mut __hash_node_base_8610 { __r }
}

impl pointer_traits_d6e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7ca1) -> *mut __hash_node_base_7ca1 { __r }
}

impl pointer_traits_5b6c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a64b) -> *mut __hash_node_base_a64b { __r }
}

impl pointer_traits_1fe6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d668) -> *mut __hash_node_base_d668 { __r }
}

impl pointer_traits_4b5a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8480) -> *mut __hash_node_base_8480 { __r }
}

impl pointer_traits_32df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b968) -> *mut __hash_node_base_b968 { __r }
}

impl pointer_traits_e85d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c47a) -> *mut __hash_node_base_c47a { __r }
}

impl pointer_traits_8719 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_90ec) -> *mut __hash_node_base_90ec { __r }
}

impl pointer_traits_bf13 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4850) -> *mut __hash_node_base_4850 { __r }
}

impl pointer_traits_4595 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7ba7) -> *mut __hash_node_base_7ba7 { __r }
}

impl pointer_traits_d5a1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_240e) -> *mut __hash_node_base_240e { __r }
}

impl pointer_traits_f779 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_972f) -> *mut __hash_node_base_972f { __r }
}

impl pointer_traits_9653 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4707) -> *mut __hash_node_base_4707 { __r }
}

impl pointer_traits_4076 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_343e) -> *mut __hash_node_base_343e { __r }
}

impl pointer_traits_688f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c8a3) -> *mut __hash_node_base_c8a3 { __r }
}

impl pointer_traits_c9af {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e959) -> *mut __hash_node_base_e959 { __r }
}

impl pointer_traits_dd78 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d268) -> *mut __hash_node_base_d268 { __r }
}

impl pointer_traits_16f3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d69b) -> *mut __hash_node_base_d69b { __r }
}

impl pointer_traits_677f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b990) -> *mut __hash_node_base_b990 { __r }
}

impl pointer_traits_d014 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7968) -> *mut __hash_node_base_7968 { __r }
}

impl pointer_traits_6aaa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3cb5) -> *mut __hash_node_base_3cb5 { __r }
}

impl pointer_traits_f409 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fafc) -> *mut __hash_node_base_fafc { __r }
}

impl pointer_traits_7b3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_075a) -> *mut __hash_node_base_075a { __r }
}

impl pointer_traits_0f56 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0a34) -> *mut __hash_node_base_0a34 { __r }
}

impl pointer_traits_04cd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ecac) -> *mut __hash_node_base_ecac { __r }
}

impl pointer_traits_0a03 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_83ab) -> *mut __hash_node_base_83ab { __r }
}

impl pointer_traits_a6e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8948) -> *mut __hash_node_base_8948 { __r }
}

impl pointer_traits_4e36 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c8c2) -> *mut __hash_node_base_c8c2 { __r }
}

impl pointer_traits_f371 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3bbe) -> *mut __hash_node_base_3bbe { __r }
}

impl pointer_traits_1d82 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fc49) -> *mut __hash_node_base_fc49 { __r }
}

impl pointer_traits_bee9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9739) -> *mut __hash_node_base_9739 { __r }
}

impl pointer_traits_0d31 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_32de) -> *mut __hash_node_base_32de { __r }
}

impl pointer_traits_a549 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_920d) -> *mut __hash_node_base_920d { __r }
}

impl pointer_traits_678e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_48e7) -> *mut __hash_node_base_48e7 { __r }
}

impl pointer_traits_24e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d7d3) -> *mut __hash_node_base_d7d3 { __r }
}

impl pointer_traits_9b97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1586) -> *mut __hash_node_base_1586 { __r }
}

impl pointer_traits_17e4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6f96) -> *mut __hash_node_base_6f96 { __r }
}

impl pointer_traits_81b5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0370) -> *mut __hash_node_base_0370 { __r }
}

impl pointer_traits_d2a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bd74) -> *mut __hash_node_base_bd74 { __r }
}

impl pointer_traits_a628 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5e1b) -> *mut __hash_node_base_5e1b { __r }
}

impl pointer_traits_9ff8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4bd9) -> *mut __hash_node_base_4bd9 { __r }
}

impl pointer_traits_82b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e528) -> *mut __hash_node_base_e528 { __r }
}

impl pointer_traits_0d3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8385) -> *mut __hash_node_base_8385 { __r }
}

impl pointer_traits_300f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7b51) -> *mut __hash_node_base_7b51 { __r }
}

impl pointer_traits_4bf4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c782) -> *mut __hash_node_base_c782 { __r }
}

impl pointer_traits_07d9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0df2) -> *mut __hash_node_base_0df2 { __r }
}

impl pointer_traits_060e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b21d) -> *mut __hash_node_base_b21d { __r }
}

impl pointer_traits_029f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3f67) -> *mut __hash_node_base_3f67 { __r }
}

impl pointer_traits_4f1e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a917) -> *mut __hash_node_base_a917 { __r }
}

impl pointer_traits_48e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1928) -> *mut __hash_node_base_1928 { __r }
}

impl pointer_traits_a737 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_566a) -> *mut __hash_node_base_566a { __r }
}

impl pointer_traits_6d32 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_187c) -> *mut __hash_node_base_187c { __r }
}

impl pointer_traits_e0a9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_cd1f) -> *mut __hash_node_base_cd1f { __r }
}

impl pointer_traits_e7df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e199) -> *mut __hash_node_base_e199 { __r }
}

impl pointer_traits_2f64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9d25) -> *mut __hash_node_base_9d25 { __r }
}

impl pointer_traits_0a3d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_575d) -> *mut __hash_node_base_575d { __r }
}

impl pointer_traits_5b24 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7c32) -> *mut __hash_node_base_7c32 { __r }
}

impl pointer_traits_bc73 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a8e8) -> *mut __hash_node_base_a8e8 { __r }
}

impl pointer_traits_f9b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fade) -> *mut __hash_node_base_fade { __r }
}

impl pointer_traits_3bbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a3bc) -> *mut __hash_node_base_a3bc { __r }
}

impl pointer_traits_b9bb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4fd1) -> *mut __hash_node_base_4fd1 { __r }
}

impl pointer_traits_0683 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9e93) -> *mut __hash_node_base_9e93 { __r }
}

impl pointer_traits_727c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e1ce) -> *mut __hash_node_base_e1ce { __r }
}

impl pointer_traits_f173 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8a54) -> *mut __hash_node_base_8a54 { __r }
}

impl pointer_traits_a016 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f02a) -> *mut __hash_node_base_f02a { __r }
}

impl pointer_traits_855d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ef42) -> *mut __hash_node_base_ef42 { __r }
}

impl pointer_traits_bb1e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b5af) -> *mut __hash_node_base_b5af { __r }
}

impl pointer_traits_c019 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_812e) -> *mut __hash_node_base_812e { __r }
}

impl pointer_traits_b6c9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c9f8) -> *mut __hash_node_base_c9f8 { __r }
}

impl pointer_traits_bb0e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_751e) -> *mut __hash_node_base_751e { __r }
}

impl pointer_traits_76fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_12ee) -> *mut __hash_node_base_12ee { __r }
}

impl pointer_traits_d8e9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9eba) -> *mut __hash_node_base_9eba { __r }
}

impl pointer_traits_50e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d106) -> *mut __hash_node_base_d106 { __r }
}

impl pointer_traits_fae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9697) -> *mut __hash_node_base_9697 { __r }
}

impl pointer_traits_d70b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ddde) -> *mut __hash_node_base_ddde { __r }
}

impl pointer_traits_38af {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fdff) -> *mut __hash_node_base_fdff { __r }
}

impl pointer_traits_27b6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6e17) -> *mut __hash_node_base_6e17 { __r }
}

impl pointer_traits_0cb9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1fcb) -> *mut __hash_node_base_1fcb { __r }
}

impl pointer_traits_dbc9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_624e) -> *mut __hash_node_base_624e { __r }
}

impl pointer_traits_b1f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4c23) -> *mut __hash_node_base_4c23 { __r }
}

impl pointer_traits_db0d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_23a4) -> *mut __hash_node_base_23a4 { __r }
}

impl pointer_traits_3a4b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6dec) -> *mut __hash_node_base_6dec { __r }
}

impl pointer_traits_f933 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b91b) -> *mut __hash_node_base_b91b { __r }
}

impl pointer_traits_23a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_216b) -> *mut __hash_node_base_216b { __r }
}

impl pointer_traits_cb75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d89f) -> *mut __hash_node_base_d89f { __r }
}

impl pointer_traits_c0f3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_11ab) -> *mut __hash_node_base_11ab { __r }
}

impl pointer_traits_0c23 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b8d3) -> *mut __hash_node_base_b8d3 { __r }
}

impl pointer_traits_e0b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8d79) -> *mut __hash_node_base_8d79 { __r }
}

impl pointer_traits_650c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bb67) -> *mut __hash_node_base_bb67 { __r }
}

impl pointer_traits_c8df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b089) -> *mut __hash_node_base_b089 { __r }
}

impl pointer_traits_f769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __Cr___hash_node_base_a514_5a514) -> *mut __Cr___hash_node_base_a514_5a514 {
        __r
    }
}

impl pointer_traits_af82 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ed8e) -> *mut __hash_node_base_ed8e { __r }
}

impl pointer_traits_9f73 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7111) -> *mut __hash_node_base_7111 { __r }
}

impl pointer_traits_b68b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_be2e) -> *mut __hash_node_base_be2e { __r }
}

impl pointer_traits_8f2b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d2f5) -> *mut __hash_node_base_d2f5 { __r }
}

impl pointer_traits_fcbe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_215a) -> *mut __hash_node_base_215a { __r }
}

impl pointer_traits_9a8d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0443) -> *mut __hash_node_base_0443 { __r }
}

impl pointer_traits_b22a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4fdb) -> *mut __hash_node_base_4fdb { __r }
}

impl pointer_traits_705d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_eb0c) -> *mut __hash_node_base_eb0c { __r }
}

impl pointer_traits_ea45 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ad8e) -> *mut __hash_node_base_ad8e { __r }
}

impl pointer_traits_0794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6428) -> *mut __hash_node_base_6428 { __r }
}

impl pointer_traits_87c8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5c7a) -> *mut __hash_node_base_5c7a { __r }
}

impl pointer_traits_6c06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e612) -> *mut __hash_node_base_e612 { __r }
}

impl pointer_traits_d5b2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_44e6) -> *mut __hash_node_base_44e6 { __r }
}

impl pointer_traits_1e6d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_46a5) -> *mut __hash_node_base_46a5 { __r }
}

impl pointer_traits_9c64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e37f) -> *mut __hash_node_base_e37f { __r }
}

impl pointer_traits_64f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bc70) -> *mut __hash_node_base_bc70 { __r }
}

impl pointer_traits_9ad6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a2c4) -> *mut __hash_node_base_a2c4 { __r }
}

impl pointer_traits_c17b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_279e) -> *mut __hash_node_base_279e { __r }
}

impl pointer_traits_6636 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fb85) -> *mut __hash_node_base_fb85 { __r }
}

impl pointer_traits_1b84 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __Cr___hash_node_base_a514_fa514) -> *mut __Cr___hash_node_base_a514_fa514 {
        __r
    }
}

impl pointer_traits_134c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_03cf) -> *mut __hash_node_base_03cf { __r }
}

impl pointer_traits_4631 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a809) -> *mut __hash_node_base_a809 { __r }
}

impl pointer_traits_a34e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_de23) -> *mut __hash_node_base_de23 { __r }
}

impl pointer_traits_f678 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base___hash_node_string_void_ptr_pt_88639(
        __r: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_1b4c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_u32_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_9201 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f4a0) -> *mut __hash_node_base_f4a0 { __r }
}

impl pointer_traits_2866 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b790) -> *mut __hash_node_base_b790 { __r }
}

impl pointer_traits_9e12 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_2966 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_336e) -> *mut __hash_node_base_336e { __r }
}

impl pointer_traits_e8b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_28e0) -> *mut __hash_node_base_28e0 { __r }
}

impl pointer_traits_8c89 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_40d4) -> *mut __hash_node_base_40d4 { __r }
}

impl pointer_traits_9775 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1206) -> *mut __hash_node_base_1206 { __r }
}

impl pointer_traits_4bfc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bf86) -> *mut __hash_node_base_bf86 { __r }
}

impl pointer_traits_3706 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4a58) -> *mut __hash_node_base_4a58 { __r }
}

impl pointer_traits_99fe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5474) -> *mut __hash_node_base_5474 { __r }
}

impl pointer_traits_acd1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_222c) -> *mut __hash_node_base_222c { __r }
}

impl pointer_traits_375a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f731) -> *mut __hash_node_base_f731 { __r }
}

impl pointer_traits_a40f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4974) -> *mut __hash_node_base_4974 { __r }
}

impl pointer_traits_a02d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_b9f7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4107) -> *mut __hash_node_base_4107 { __r }
}

impl pointer_traits_5f3d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_91b8) -> *mut __hash_node_base_91b8 { __r }
}

impl pointer_traits_7882 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_50f7) -> *mut __hash_node_base_50f7 { __r }
}

impl pointer_traits_ff6f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ce89) -> *mut __hash_node_base_ce89 { __r }
}

impl pointer_traits_dac1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c0bd) -> *mut __hash_node_base_c0bd { __r }
}

impl pointer_traits_87d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4589) -> *mut __hash_node_base_4589 { __r }
}

impl pointer_traits_7a25 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c07d) -> *mut __hash_node_base_c07d { __r }
}

impl pointer_traits_02ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5dc5) -> *mut __hash_node_base_5dc5 { __r }
}

impl pointer_traits_ed4a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_d1f4) -> *mut __list_node_d1f4 { __r }
}

impl pointer_traits_effe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_2e71) -> *mut __list_node_2e71 { __r }
}

impl pointer_traits___list_node_u32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_u32_void_ptr) -> *mut __list_node_u32_void_ptr { __r }
}

impl pointer_traits___list_node_Request_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_Request_void_ptr) -> *mut __list_node_Request_void_ptr { __r }
}

impl pointer_traits___list_node_Bracket_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_Bracket_void_ptr) -> *mut __list_node_Bracket_void_ptr { __r }
}

impl pointer_traits_b387 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_BytecodeLabel_void_ptr) -> *mut __list_node_BytecodeLabel_void_ptr {
        __r
    }
}

impl pointer_traits___list_node_BFEntry_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_BFEntry_void_ptr) -> *mut __list_node_BFEntry_void_ptr { __r }
}

impl pointer_traits_9b51 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_Lookaround_ptr_void_ptr,
    ) -> *mut __list_node_Lookaround_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_8c62 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_EntryBuilder_void_ptr) -> *mut __list_node_EntryBuilder_void_ptr {
        __r
    }
}

impl pointer_traits_8c49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_4327) -> *mut __list_node_base_4327 { __r }
}

impl pointer_traits_63fb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_75da) -> *mut __list_node_base_75da { __r }
}

impl pointer_traits_3236 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_u32_void_ptr) -> *mut __list_node_base_u32_void_ptr { __r }
}

impl pointer_traits_1cae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_Request_void_ptr) -> *mut __list_node_base_Request_void_ptr {
        __r
    }
}

impl pointer_traits_3ffd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_Bracket_void_ptr) -> *mut __list_node_base_Bracket_void_ptr {
        __r
    }
}

impl pointer_traits_5ed9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_BytecodeLabel_void_ptr,
    ) -> *mut __list_node_base_BytecodeLabel_void_ptr {
        __r
    }
}

impl pointer_traits_81e6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_BFEntry_void_ptr) -> *mut __list_node_base_BFEntry_void_ptr {
        __r
    }
}

impl pointer_traits_60bf {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_Lookaround_ptr_void_ptr,
    ) -> *mut __list_node_base_Lookaround_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_219a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_EntryBuilder_void_ptr,
    ) -> *mut __list_node_base_EntryBuilder_void_ptr {
        __r
    }
}

impl pointer_traits_c7bc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_bool_allocator_bool,
    ) -> *mut __shared_ptr_emplace_bool_allocator_bool {
        __r
    }
}

impl pointer_traits_35c8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_dbc6) -> *mut __shared_ptr_emplace_dbc6 { __r }
}

impl pointer_traits_f42f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_d581) -> *mut __shared_ptr_emplace_d581 { __r }
}

impl pointer_traits_384a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_string_allocator_string,
    ) -> *mut __shared_ptr_emplace_string_allocator_string {
        __r
    }
}

impl pointer_traits_2fee {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    ) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
        __r
    }
}

impl pointer_traits_7eba {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
        __r
    }
}

impl pointer_traits_cf59 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_26cb,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
        __r
    }
}

impl pointer_traits_99f3 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
        __r
    }
}

impl pointer_traits_453d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
        __r
    }
}

impl pointer_traits_df14 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Global_Value_b758,
    ) -> *mut __shared_ptr_emplace_Global_Value_b758 {
        __r
    }
}

impl pointer_traits_5e18 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    ) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        __r
    }
}

impl pointer_traits_7085 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_WasmStreaming_68c6,
    ) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
        __r
    }
}

impl pointer_traits_85f6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_19cc) -> *mut __shared_ptr_emplace_19cc { __r }
}

impl pointer_traits_b769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_8159) -> *mut __shared_ptr_emplace_8159 { __r }
}

impl pointer_traits_1d2c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_c0e1) -> *mut __shared_ptr_emplace_c0e1 { __r }
}

impl pointer_traits_f077 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_35ca) -> *mut __shared_ptr_emplace_35ca { __r }
}

impl pointer_traits_e37e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_8f17) -> *mut __shared_ptr_emplace_8f17 { __r }
}

impl pointer_traits_efa7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_00d4) -> *mut __shared_ptr_emplace_00d4 { __r }
}

impl pointer_traits_fa35 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Counters_allocator_Counters,
    ) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
        __r
    }
}

impl pointer_traits_6a5e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_05e3) -> *mut __shared_ptr_emplace_05e3 { __r }
}

impl pointer_traits_6052 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_0df9) -> *mut __shared_ptr_emplace_0df9 { __r }
}

impl pointer_traits_a307 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_52b4) -> *mut __shared_ptr_emplace_52b4 { __r }
}

impl pointer_traits_3f71 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_3dd8) -> *mut __shared_ptr_emplace_3dd8 { __r }
}

impl pointer_traits_f358 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    ) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
        __r
    }
}

impl pointer_traits_f78f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
    ) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
        __r
    }
}

impl pointer_traits_edf9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_3784) -> *mut __shared_ptr_emplace_3784 { __r }
}

impl pointer_traits_2a64 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_SectionBuffer_f433,
    ) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
        __r
    }
}

impl pointer_traits_2708 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    ) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
        __r
    }
}

impl pointer_traits_39b2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_65ea) -> *mut __shared_ptr_emplace_65ea { __r }
}

impl pointer_traits_cfb2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_9d0a) -> *mut __shared_ptr_emplace_9d0a { __r }
}

impl __Cr_pointer_traits_6895_16895 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_ecb4) -> *mut __shared_ptr_emplace_ecb4 { __r }
}

impl pointer_traits_92ee {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
    ) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
        __r
    }
}

impl pointer_traits_6e95 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_2614) -> *mut __shared_ptr_emplace_2614 { __r }
}

impl pointer_traits_7a9f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_InjectedScript_02af,
    ) -> *mut __shared_ptr_emplace_InjectedScript_02af {
        __r
    }
}

impl pointer_traits_30de {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    ) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
        __r
    }
}

impl pointer_traits_9763 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_6989) -> *mut __shared_ptr_emplace_6989 { __r }
}

impl pointer_traits_043f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
    ) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
        __r
    }
}

impl pointer_traits_5375 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_i8_ptr_822f) -> *mut __shared_ptr_pointer_i8_ptr_822f {
        __r
    }
}

impl pointer_traits_7770 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_62d0) -> *mut __shared_ptr_pointer_62d0 { __r }
}

impl pointer_traits_7b8e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_0a70) -> *mut __shared_ptr_pointer_0a70 { __r }
}

impl pointer_traits_52a1 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Collator_ptr_0828,
    ) -> *mut __shared_ptr_pointer_Collator_ptr_0828 {
        __r
    }
}

impl pointer_traits_4181 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_71ef) -> *mut __shared_ptr_pointer_71ef { __r }
}

impl pointer_traits_55b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_a244) -> *mut __shared_ptr_pointer_a244 { __r }
}

impl pointer_traits_be8a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Locale_ptr_4ded,
    ) -> *mut __shared_ptr_pointer_Locale_ptr_4ded {
        __r
    }
}

impl pointer_traits_764a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_9833) -> *mut __shared_ptr_pointer_9833 { __r }
}

impl pointer_traits_e409 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_8991) -> *mut __shared_ptr_pointer_8991 { __r }
}

impl pointer_traits_609c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
    ) -> *mut __shared_ptr_pointer_vector_u8_ptr_2732 {
        __r
    }
}

impl pointer_traits_ecfe {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Duration_ptr_5809,
    ) -> *mut __shared_ptr_pointer_Duration_ptr_5809 {
        __r
    }
}

impl pointer_traits_8ce5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Instant_ptr_822d,
    ) -> *mut __shared_ptr_pointer_Instant_ptr_822d {
        __r
    }
}

impl pointer_traits_2bcb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
    ) -> *mut __shared_ptr_pointer_PlainDate_ptr_93a6 {
        __r
    }
}

impl pointer_traits_5db4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_7b24) -> *mut __shared_ptr_pointer_7b24 { __r }
}

impl pointer_traits_c489 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_d801) -> *mut __shared_ptr_pointer_d801 { __r }
}

impl pointer_traits_bfd4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
    ) -> *mut __shared_ptr_pointer_PlainTime_ptr_8013 {
        __r
    }
}

impl pointer_traits_3365 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_97fc) -> *mut __shared_ptr_pointer_97fc { __r }
}

impl pointer_traits_dd0c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_2e3b) -> *mut __shared_ptr_pointer_2e3b { __r }
}

impl pointer_traits_14c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_91e1) -> *mut __shared_ptr_pointer_91e1 { __r }
}

impl pointer_traits_6ca1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_3e14) -> *mut __shared_ptr_pointer_3e14 { __r }
}

impl pointer_traits_1e94 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
    ) -> *mut __shared_ptr_pointer_BackingStore_ptr_3c1f {
        __r
    }
}

impl pointer_traits_1116 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_099a) -> *mut __shared_ptr_pointer_099a { __r }
}

impl pointer_traits_6b14 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Coverage_ptr_c6c3,
    ) -> *mut __shared_ptr_pointer_Coverage_ptr_c6c3 {
        __r
    }
}

impl pointer_traits_71f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f6b5) -> *mut __shared_ptr_pointer_f6b5 { __r }
}

impl pointer_traits_2161 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ac3c) -> *mut __shared_ptr_pointer_ac3c { __r }
}

impl pointer_traits_ca42 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
    ) -> *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b {
        __r
    }
}

impl pointer_traits_2398 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
    ) -> *mut __shared_ptr_pointer_FastApiData_ptr_b585 {
        __r
    }
}

impl __Cr_pointer_traits_2739_52739 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
    ) -> *mut __shared_ptr_pointer_NativeModule_ptr_a4b4 {
        __r
    }
}

impl pointer_traits_ae75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5c71) -> *mut __shared_ptr_pointer_5c71 { __r }
}

impl pointer_traits_d783 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_32eb) -> *mut __shared_ptr_pointer_32eb { __r }
}

impl pointer_traits_1103 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_3555) -> *mut __shared_ptr_pointer_3555 { __r }
}

impl pointer_traits_d494 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_42e5) -> *mut __shared_ptr_pointer_42e5 { __r }
}

impl pointer_traits_6fcb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_001c) -> *mut __shared_ptr_pointer_001c { __r }
}

impl pointer_traits_2d60 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_c37f) -> *mut __shared_ptr_pointer_c37f { __r }
}

impl pointer_traits_50bf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ecfa) -> *mut __shared_ptr_pointer_ecfa { __r }
}

impl pointer_traits_0277 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_7016) -> *mut __shared_ptr_pointer_7016 { __r }
}

impl pointer_traits_767a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
    ) -> *mut __shared_ptr_pointer_CancelToken_ptr_aa3d {
        __r
    }
}

impl pointer_traits_f7f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_8da1) -> *mut __shared_ptr_pointer_8da1 { __r }
}

impl pointer_traits_092c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_d3b9) -> *mut __shared_ptr_pointer_d3b9 { __r }
}

impl pointer_traits___tree_node_u16_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_u16_void_ptr { __r }
}

impl pointer_traits_d724 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
    ) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_62cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3144) -> *mut __tree_node_3144 { __r }
}

impl pointer_traits_0941 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_Block_ptr_void_ptr,
    ) -> *mut __tree_node_const_Block_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_8395 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
    ) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_9a39 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_WeakCallbackItem_void_ptr,
    ) -> *mut __tree_node_WeakCallbackItem_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_i32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_i32_void_ptr) -> *mut __tree_node_i32_void_ptr { __r }
}

impl pointer_traits_6a5b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1f21) -> *mut __tree_node_1f21 { __r }
}

impl pointer_traits_106e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8e2d) -> *mut __tree_node_8e2d { __r }
}

impl pointer_traits_d919 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b1f7) -> *mut __tree_node_b1f7 { __r }
}

impl pointer_traits_722d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c9a1) -> *mut __tree_node_c9a1 { __r }
}

impl pointer_traits_49f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b6f5) -> *mut __tree_node_b6f5 { __r }
}

impl pointer_traits_8e42 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a337) -> *mut __tree_node_a337 { __r }
}

impl pointer_traits_cdf1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a66a) -> *mut __tree_node_a66a { __r }
}

impl __Cr_pointer_traits_89f2_f89f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d3eb) -> *mut __tree_node_d3eb { __r }
}

impl pointer_traits_ed28 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_f64_u32_void_ptr,
    ) -> *mut __tree_node___value_type_f64_u32_void_ptr {
        __r
    }
}

impl pointer_traits_74fc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_53ab) -> *mut __tree_node_53ab { __r }
}

impl pointer_traits_f440 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_cc8f) -> *mut __tree_node_cc8f { __r }
}

impl pointer_traits_18b7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        __r
    }
}

impl pointer_traits_0a5d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_84b9) -> *mut __tree_node_84b9 { __r }
}

impl pointer_traits_5105 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_11e7) -> *mut __tree_node_11e7 { __r }
}

impl pointer_traits_9576 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6134) -> *mut __tree_node_6134 { __r }
}

impl pointer_traits_4ed9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f713) -> *mut __tree_node_f713 { __r }
}

impl pointer_traits_560a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_59ea) -> *mut __tree_node_59ea { __r }
}

impl pointer_traits_4515 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ebeb) -> *mut __tree_node_ebeb { __r }
}

impl pointer_traits_b796 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b798) -> *mut __tree_node_b798 { __r }
}

impl pointer_traits_b2e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3004) -> *mut __tree_node_3004 { __r }
}

impl pointer_traits_f1ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d1ff) -> *mut __tree_node_d1ff { __r }
}

impl pointer_traits_7148 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_48d6) -> *mut __tree_node_48d6 { __r }
}

impl pointer_traits_8dfe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_732c) -> *mut __tree_node_732c { __r }
}

impl pointer_traits_a7e0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5666) -> *mut __tree_node_5666 { __r }
}

impl pointer_traits_53ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_24fd) -> *mut __tree_node_24fd { __r }
}

impl pointer_traits_c5d0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8be6) -> *mut __tree_node_8be6 { __r }
}

impl pointer_traits_cc67 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1ad7) -> *mut __tree_node_1ad7 { __r }
}

impl pointer_traits_229d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9c0f) -> *mut __tree_node_9c0f { __r }
}

impl pointer_traits_e0d4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_05fb) -> *mut __tree_node_05fb { __r }
}

impl pointer_traits_23ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4ae9) -> *mut __tree_node_4ae9 { __r }
}

impl pointer_traits_7f42 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b17c) -> *mut __tree_node_b17c { __r }
}

impl pointer_traits_e107 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_7b5e) -> *mut __tree_node_7b5e { __r }
}

impl pointer_traits_9b7d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8aee) -> *mut __tree_node_8aee { __r }
}

impl pointer_traits_fe5d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0dde) -> *mut __tree_node_0dde { __r }
}

impl pointer_traits_b7c1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3008) -> *mut __tree_node_3008 { __r }
}

impl pointer_traits_2d7d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5333) -> *mut __tree_node_5333 { __r }
}

impl pointer_traits_b347 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6ae1) -> *mut __tree_node_6ae1 { __r }
}

impl pointer_traits_4f9e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a56f) -> *mut __tree_node_a56f { __r }
}

impl pointer_traits_3a87 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b63b) -> *mut __tree_node_b63b { __r }
}

impl pointer_traits_7a08 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_7f6d_ref_114e7(__r: *mut __tree_node_7f6d) -> *mut __tree_node_7f6d {
        __r
    }
}

impl pointer_traits_635c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_dafc) -> *mut __tree_node_dafc { __r }
}

impl pointer_traits_ea60 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_efc7) -> *mut __tree_node_efc7 { __r }
}

impl pointer_traits_c9c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8f77) -> *mut __tree_node_8f77 { __r }
}

impl pointer_traits_caf2 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_2ade_ref_404f3(__r: *mut __tree_node_2ade) -> *mut __tree_node_2ade {
        __r
    }
}

impl pointer_traits_46eb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8b9f) -> *mut __tree_node_8b9f { __r }
}

impl pointer_traits_8a15 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a0cb) -> *mut __tree_node_a0cb { __r }
}

impl pointer_traits_940b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_73e4) -> *mut __tree_node_73e4 { __r }
}

impl pointer_traits_914b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u8_u8_void_ptr,
    ) -> *mut __tree_node___value_type_u8_u8_void_ptr {
        __r
    }
}

impl pointer_traits_9993 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_bool_void_ptr,
    ) -> *mut __tree_node___value_type_u32_bool_void_ptr {
        __r
    }
}

impl pointer_traits_fa3e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        __r
    }
}

impl pointer_traits_abca {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_string_void_ptr,
    ) -> *mut __tree_node___value_type_u32_string_void_ptr {
        __r
    }
}

impl pointer_traits_633e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0184) -> *mut __tree_node_0184 { __r }
}

impl pointer_traits_add3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9f1a) -> *mut __tree_node_9f1a { __r }
}

impl pointer_traits_bb33 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0f1e) -> *mut __tree_node_0f1e { __r }
}

impl pointer_traits_060b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        __r
    }
}

impl pointer_traits_5202 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ae1d) -> *mut __tree_node_ae1d { __r }
}

impl pointer_traits_2223 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3baf) -> *mut __tree_node_3baf { __r }
}

impl pointer_traits_7d8c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6d9e) -> *mut __tree_node_6d9e { __r }
}

impl pointer_traits_2a1d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_36ca) -> *mut __tree_node_36ca { __r }
}

impl pointer_traits_7a04 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_97ae) -> *mut __tree_node_97ae { __r }
}

impl pointer_traits_e6a3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6a12) -> *mut __tree_node_6a12 { __r }
}

impl pointer_traits_9859 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_fa79) -> *mut __tree_node_fa79 { __r }
}

impl pointer_traits_a812 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e1ab) -> *mut __tree_node_e1ab { __r }
}

impl pointer_traits_52bd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_usize_i32_void_ptr,
    ) -> *mut __tree_node___value_type_usize_i32_void_ptr {
        __r
    }
}

impl pointer_traits_a8d1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9cf2) -> *mut __tree_node_9cf2 { __r }
}

impl pointer_traits_2fc8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_43a7) -> *mut __tree_node_43a7 { __r }
}

impl pointer_traits_51a6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f73a) -> *mut __tree_node_f73a { __r }
}

impl pointer_traits_8058 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_usize_u32_void_ptr,
    ) -> *mut __tree_node___value_type_usize_u32_void_ptr {
        __r
    }
}

impl pointer_traits_8ebd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5714) -> *mut __tree_node_5714 { __r }
}

impl pointer_traits_3bd4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_66eb) -> *mut __tree_node_66eb { __r }
}

impl pointer_traits_2189 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b2bc) -> *mut __tree_node_b2bc { __r }
}

impl pointer_traits_7e54 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8e5b) -> *mut __tree_node_8e5b { __r }
}

impl pointer_traits_d403 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_93b1) -> *mut __tree_node_93b1 { __r }
}

impl pointer_traits_2c22 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c255) -> *mut __tree_node_c255 { __r }
}

impl pointer_traits_a8a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bafa) -> *mut __tree_node_bafa { __r }
}

impl pointer_traits_efb8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_117c) -> *mut __tree_node_117c { __r }
}

impl pointer_traits_efda {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6270) -> *mut __tree_node_6270 { __r }
}

impl pointer_traits_9ab1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_77c2) -> *mut __tree_node_77c2 { __r }
}

impl pointer_traits_bcd6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_81d7) -> *mut __tree_node_81d7 { __r }
}

impl pointer_traits_66ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_adf4) -> *mut __tree_node_adf4 { __r }
}

impl pointer_traits_bd24 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5033) -> *mut __tree_node_5033 { __r }
}

impl pointer_traits_3071 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_eb0c) -> *mut __tree_node_eb0c { __r }
}

impl pointer_traits_3220 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_651f) -> *mut __tree_node_651f { __r }
}

impl pointer_traits_26b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_44d3) -> *mut __tree_node_44d3 { __r }
}

impl pointer_traits_2e49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_954c) -> *mut __tree_node_954c { __r }
}

impl pointer_traits_00cb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_73f1) -> *mut __tree_node_73f1 { __r }
}

impl pointer_traits_70fe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3bdf) -> *mut __tree_node_3bdf { __r }
}

impl pointer_traits_bb97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ba8e) -> *mut __tree_node_ba8e { __r }
}

impl pointer_traits_3eab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5e68) -> *mut __tree_node_5e68 { __r }
}

impl pointer_traits_4769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a021) -> *mut __tree_node_a021 { __r }
}

impl pointer_traits_0af0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3428) -> *mut __tree_node_3428 { __r }
}

impl pointer_traits_2bae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bd7b) -> *mut __tree_node_bd7b { __r }
}

impl pointer_traits_937e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_47e4) -> *mut __tree_node_47e4 { __r }
}

impl pointer_traits_5da7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2807) -> *mut __tree_node_2807 { __r }
}

impl pointer_traits_e1e3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d1cc) -> *mut __tree_node_d1cc { __r }
}

impl pointer_traits_ad90 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2cbb) -> *mut __tree_node_2cbb { __r }
}

impl pointer_traits_de7f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_084e) -> *mut __tree_node_084e { __r }
}

impl pointer_traits_869c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_384f) -> *mut __tree_node_384f { __r }
}

impl __Cr_pointer_traits_6895_46895 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_967c) -> *mut __tree_node_967c { __r }
}

impl pointer_traits_da47 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_685b) -> *mut __tree_node_685b { __r }
}

impl pointer_traits_d512 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_00c2) -> *mut __tree_node_00c2 { __r }
}

impl pointer_traits_c313 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f711) -> *mut __tree_node_f711 { __r }
}

impl pointer_traits_522b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e44b) -> *mut __tree_node_e44b { __r }
}

impl pointer_traits_e2ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f220) -> *mut __tree_node_f220 { __r }
}

impl pointer_traits_8bbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_47d6) -> *mut __tree_node_47d6 { __r }
}

impl pointer_traits_154b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d317) -> *mut __tree_node_d317 { __r }
}

impl pointer_traits_8d99 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d506) -> *mut __tree_node_d506 { __r }
}

impl pointer_traits_42d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8291) -> *mut __tree_node_8291 { __r }
}

impl pointer_traits_726a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b09d) -> *mut __tree_node_b09d { __r }
}

impl pointer_traits_81d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bb96) -> *mut __tree_node_bb96 { __r }
}

impl pointer_traits_c6ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8293) -> *mut __tree_node_8293 { __r }
}

impl pointer_traits_d794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1af7) -> *mut __tree_node_1af7 { __r }
}

impl pointer_traits_1f3b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_817c) -> *mut __tree_node_817c { __r }
}

impl pointer_traits_b591 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_97bc) -> *mut __tree_node_97bc { __r }
}

impl pointer_traits_c761 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bc6c) -> *mut __tree_node_bc6c { __r }
}

impl pointer_traits_c132 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4a0d) -> *mut __tree_node_4a0d { __r }
}

impl pointer_traits_b1fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_daaa) -> *mut __tree_node_daaa { __r }
}

impl pointer_traits_6838 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d314) -> *mut __tree_node_d314 { __r }
}

impl pointer_traits_b6f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a2d9) -> *mut __tree_node_a2d9 { __r }
}

impl pointer_traits_f8f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9127) -> *mut __tree_node_9127 { __r }
}

impl pointer_traits_0b75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e851) -> *mut __tree_node_e851 { __r }
}

impl pointer_traits_27bc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b6a4) -> *mut __tree_node_b6a4 { __r }
}

impl pointer_traits_93e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2b94) -> *mut __tree_node_2b94 { __r }
}

impl pointer_traits_8dd1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3e1f) -> *mut __tree_node_3e1f { __r }
}

impl pointer_traits_53d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_020e) -> *mut __tree_node_020e { __r }
}

impl pointer_traits_5058 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
    ) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
        __r: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        __r
    }
}

impl pointer_traits_f82d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_string_view_void_ptr) -> *mut __tree_node_string_view_void_ptr {
        __r
    }
}

impl pointer_traits_7918 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
    ) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_u32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u32_void_ptr) -> *mut __tree_node_u32_void_ptr { __r }
}

impl pointer_traits___tree_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_usize_void_ptr) -> *mut __tree_node_usize_void_ptr { __r }
}

impl pointer_traits_42b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_AddressRegion_void_ptr) -> *mut __tree_node_AddressRegion_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_Builtin_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Builtin_void_ptr) -> *mut __tree_node_Builtin_void_ptr { __r }
}

impl pointer_traits_0f86 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ElementsKind_void_ptr) -> *mut __tree_node_ElementsKind_void_ptr {
        __r
    }
}

impl pointer_traits_aec3 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_Handle_SourceTextModule_void_ptr,
    ) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_b157e,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
        __r
    }
}

impl pointer_traits_9307 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_Tagged_AccessorPair_void_ptr,
    ) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
        __r
    }
}

impl pointer_traits_38ee {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Variable_ptr_void_ptr) -> *mut __tree_node_Variable_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_3a61 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Impl_ptr_void_ptr) -> *mut __tree_node_Impl_ptr_void_ptr { __r }
}

impl pointer_traits_a789 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_InstructionOperand_void_ptr,
    ) -> *mut __tree_node_InstructionOperand_void_ptr {
        __r
    }
}

impl pointer_traits_3932 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Candidate_void_ptr) -> *mut __tree_node_Candidate_void_ptr { __r }
}

impl pointer_traits_57f8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_LiveRange_ptr_void_ptr) -> *mut __tree_node_LiveRange_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_fb41 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Node_ptr_void_ptr) -> *mut __tree_node_Node_ptr_void_ptr { __r }
}

impl pointer_traits_8b9e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_RpoNumber_void_ptr) -> *mut __tree_node_RpoNumber_void_ptr { __r }
}

impl pointer_traits___tree_node_OpIndex_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_OpIndex_void_ptr) -> *mut __tree_node_OpIndex_void_ptr { __r }
}

impl pointer_traits_034b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    ) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
        __r
    }
}

impl pointer_traits_3042 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_BasicBlock_ptr_void_ptr,
    ) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_58da {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
    ) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_4e04 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_PropertyKey_void_ptr) -> *mut __tree_node_PropertyKey_void_ptr {
        __r
    }
}

impl pointer_traits_d6d9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ValueNode_ptr_void_ptr) -> *mut __tree_node_ValueNode_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_b9f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_String16_void_ptr) -> *mut __tree_node_String16_void_ptr { __r }
}

impl pointer_traits_f2d2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_void_ptr_void_ptr) -> *mut __tree_node_void_ptr_void_ptr { __r }
}

impl pointer_traits_d245 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_f64_unique_ptr_Task) -> *mut pair_const_f64_unique_ptr_Task { __r }
}

impl pointer_traits_pair_const_f64_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_f64_u32) -> *mut pair_const_f64_u32 { __r }
}

impl pointer_traits_pair_const_i32_OsrScopeState_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_OsrScopeState) -> *mut pair_const_i32_OsrScopeState { __r }
}

impl pointer_traits_pair_const_i32_Segment_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Segment) -> *mut pair_const_i32_Segment { __r }
}

impl pointer_traits_pair_const_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_i32) -> *mut pair_const_i32_i32 { __r }
}

impl pointer_traits_b455 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_de31) -> *mut pair_const_i32_de31 { __r }
}

impl pointer_traits_pair_const_i32_set_Builtin_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_set_Builtin) -> *mut pair_const_i32_set_Builtin { __r }
}

impl pointer_traits_f43b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_3936) -> *mut pair_const_i32_3936 { __r }
}

impl pointer_traits_5c1a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_6dc7) -> *mut pair_const_i32_6dc7 { __r }
}

impl pointer_traits_c4eb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_8970) -> *mut pair_const_i32_8970 { __r }
}

impl pointer_traits_9704 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ee60) -> *mut pair_const_i32_ee60 { __r }
}

impl pointer_traits_d24f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_unordered_set_i32) -> *mut pair_const_i32_unordered_set_i32 {
        __r
    }
}

impl pointer_traits_pair_const_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_vector_i32) -> *mut pair_const_i32_vector_i32 { __r }
}

impl pointer_traits_47f4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ProfileStackTrace) -> *mut pair_const_i32_ProfileStackTrace {
        __r
    }
}

impl pointer_traits_00ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_vector_Sampler_ptr) -> *mut pair_const_i32_vector_Sampler_ptr {
        __r
    }
}

impl pointer_traits_b830 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_3b35) -> *mut pair_const_i32_3b35 { __r }
}

impl pointer_traits_7a6f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_534b) -> *mut pair_const_i32_534b { __r }
}

impl pointer_traits_pair_const_i32_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_usize) -> *mut pair_const_i32_usize { __r }
}

impl pointer_traits_pair_const_i32_Global_Value_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Global_Value) -> *mut pair_const_i32_Global_Value { __r }
}

impl pointer_traits_c9c7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_71f1) -> *mut pair_const_i32_71f1 { __r }
}

impl pointer_traits_08e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_SmallVector_i32_32) -> *mut pair_const_i32_SmallVector_i32_32 {
        __r
    }
}

impl pointer_traits_pair_const_i32_ScriptData_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ScriptData) -> *mut pair_const_i32_ScriptData { __r }
}

impl pointer_traits_pair_const_i32_Handle_Object_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_Object) -> *mut pair_const_i32_Handle_Object { __r }
}

impl pointer_traits_9621 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_ScopeInfo) -> *mut pair_const_i32_Handle_ScopeInfo { __r }
}

impl pointer_traits_pair_const_i32_Handle_Script_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_Script) -> *mut pair_const_i32_Handle_Script { __r }
}

impl pointer_traits_pair_const_i32_JumpInfo_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_JumpInfo) -> *mut pair_const_i32_JumpInfo { __r }
}

impl pointer_traits_3d4e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Tagged_ScopeInfo) -> *mut pair_const_i32_Tagged_ScopeInfo { __r }
}

impl pointer_traits_5d69 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_5ad5) -> *mut pair_const_i32_5ad5 { __r }
}

impl pointer_traits_6bb0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_BasicBlock_ptr) -> *mut pair_const_i32_BasicBlock_ptr { __r }
}

impl pointer_traits_0c45 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Environment_ptr) -> *mut pair_const_i32_Environment_ptr { __r }
}

impl pointer_traits_c978 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_i32_InductionVariable_ptr,
    ) -> *mut pair_const_i32_InductionVariable_ptr {
        __r
    }
}

impl __Cr_pointer_traits_89f2_989f2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_i32_ScheduleGraphNode_ptr,
    ) -> *mut pair_const_i32_ScheduleGraphNode_ptr {
        __r
    }
}

impl pointer_traits_pair_const_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Node_ptr) -> *mut pair_const_i32_Node_ptr { __r }
}

impl pointer_traits_276b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_PhiMapValue_ptr) -> *mut pair_const_i32_PhiMapValue_ptr { __r }
}

impl pointer_traits_e4ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_5d17) -> *mut pair_const_i32_5d17 { __r }
}

impl pointer_traits_pair_const_i32_Variable_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Variable) -> *mut pair_const_i32_Variable { __r }
}

impl pointer_traits_801a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ContextScopeInfo) -> *mut pair_const_i32_ContextScopeInfo { __r }
}

impl pointer_traits_b801 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Int32Constant_ptr) -> *mut pair_const_i32_Int32Constant_ptr {
        __r
    }
}

impl pointer_traits_06f5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_SmiConstant_ptr) -> *mut pair_const_i32_SmiConstant_ptr { __r }
}

impl pointer_traits_1e1b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_7628) -> *mut pair_const_i32_7628 { __r }
}

impl pointer_traits_pair_const_i32_String16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_String16) -> *mut pair_const_i32_String16 { __r }
}

impl pointer_traits_d39c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_PerContextData) -> *mut pair_const_i32_PerContextData { __r }
}

impl pointer_traits_c583 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_cd36) -> *mut pair_const_i32_cd36 { __r }
}

impl pointer_traits_pair_const_i32_V8DebuggerId_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_V8DebuggerId) -> *mut pair_const_i32_V8DebuggerId { __r }
}

impl pointer_traits_219c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_isize_649c) -> *mut pair_const_isize_649c { __r }
}

impl pointer_traits_pair_const_isize_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_isize_Node_ptr) -> *mut pair_const_isize_Node_ptr { __r }
}

impl pointer_traits_3424 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_isize_IntPtrConstant_ptr,
    ) -> *mut pair_const_isize_IntPtrConstant_ptr {
        __r
    }
}

impl pointer_traits_f182 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_i8_Node_ptr) -> *mut pair_const_pair_i32_i8_Node_ptr { __r }
}

impl pointer_traits_pair_const_pair_i32_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_i32_i32) -> *mut pair_const_pair_i32_i32_i32 { __r }
}

impl pointer_traits_1481 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_String16_f64) -> *mut pair_const_pair_i32_String16_f64 {
        __r
    }
}

impl pointer_traits_5a01 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_String16_i32) -> *mut pair_const_pair_i32_String16_i32 {
        __r
    }
}

impl pointer_traits_ae49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_isize_i8_Node_ptr) -> *mut pair_const_pair_isize_i8_Node_ptr {
        __r
    }
}

impl pointer_traits_74da {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_usize_usize_u32) -> *mut pair_const_pair_usize_usize_u32 { __r }
}

impl pointer_traits_f4aa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_fa6c) -> *mut pair_fa6c { __r }
}

impl pointer_traits_36c6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_MeasureUnit) -> *mut pair_const_string_MeasureUnit { __r }
}

impl pointer_traits_pair_const_string_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_i32) -> *mut pair_const_string_i32 { __r }
}

impl pointer_traits_2c7f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_pair_usize_usize) -> *mut pair_const_string_pair_usize_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_dfeec(
        __r: *mut pair_const_string_string,
    ) -> *mut pair_const_string_string {
        __r
    }
}

impl pointer_traits_420f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_string_unique_ptr_Calendar,
    ) -> *mut pair_const_string_unique_ptr_Calendar {
        __r
    }
}

impl pointer_traits_6d9a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_d470) -> *mut pair_const_string_d470 { __r }
}

impl pointer_traits_cdf7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_efc8) -> *mut pair_const_string_efc8 { __r }
}

impl pointer_traits_2679 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_vector_Flag_ptr) -> *mut pair_const_string_vector_Flag_ptr {
        __r
    }
}

impl pointer_traits_pair_const_string_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_usize_ref_80e27(
        __r: *mut pair_const_string_usize,
    ) -> *mut pair_const_string_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_Builtin_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Builtin) -> *mut pair_const_string_Builtin { __r }
}

impl pointer_traits_6044 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_OrderedStats) -> *mut pair_const_string_OrderedStats { __r }
}

impl pointer_traits_pair_const_string_PhaseStats_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_PhaseStats) -> *mut pair_const_string_PhaseStats { __r }
}

impl pointer_traits_d263 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_InstanceType) -> *mut pair_const_string_InstanceType { __r }
}

impl pointer_traits_a694 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f7aa) -> *mut pair_f7aa { __r }
}

impl pointer_traits_pair_const_u32_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_bool) -> *mut pair_const_u32_bool { __r }
}

impl pointer_traits_pair_const_u32_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_string) -> *mut pair_const_u32_string { __r }
}

impl pointer_traits_5918 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_pair_u32_u8) -> *mut pair_const_u32_vector_pair_u32_u8 {
        __r
    }
}

impl pointer_traits_c60e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_6641) -> *mut pair_const_u32_6641 { __r }
}

impl pointer_traits_pair_const_u32_vector_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_u32) -> *mut pair_const_u32_vector_u32 { __r }
}

impl pointer_traits_0667 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_u32_vector_UniqueArray_i8,
    ) -> *mut pair_const_u32_vector_UniqueArray_i8 {
        __r
    }
}

impl pointer_traits_pair_const_u32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_u32) -> *mut pair_const_u32_u32 { __r }
}

impl pointer_traits_pair_const_u32_usize_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_usize_ptr) -> *mut pair_const_u32_usize_ptr { __r }
}

impl pointer_traits_2416 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_e47d) -> *mut pair_const_u32_e47d { __r }
}

impl pointer_traits_dbc4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_47c0) -> *mut pair_const_u32_47c0 { __r }
}

impl pointer_traits_99f4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_acfb) -> *mut pair_const_u32_acfb { __r }
}

impl pointer_traits_4951 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_NodeObservation_ptr) -> *mut pair_const_u32_NodeObservation_ptr {
        __r
    }
}

impl pointer_traits_pair_const_u32_State_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_State) -> *mut pair_const_u32_State { __r }
}

impl pointer_traits_8c7c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_VirtualObject_ptr) -> *mut pair_const_u32_VirtualObject_ptr {
        __r
    }
}

impl pointer_traits_8555 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_Uint32Constant_ptr) -> *mut pair_const_u32_Uint32Constant_ptr {
        __r
    }
}

impl pointer_traits_pair_const_u32_MovableLabel_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_MovableLabel) -> *mut pair_const_u32_MovableLabel { __r }
}

impl pointer_traits_pair_const_u32_NameMap_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_NameMap) -> *mut pair_const_u32_NameMap { __r }
}

impl pointer_traits_7886 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_u32_FunctionTypeFeedback,
    ) -> *mut pair_const_u32_FunctionTypeFeedback {
        __r
    }
}

impl pointer_traits_pair_const_u32_WireBytesRef_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_WireBytesRef) -> *mut pair_const_u32_WireBytesRef { __r }
}

impl pointer_traits_651d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_const_u8_ptr) -> *mut pair_const_usize_const_u8_ptr { __r }
}

impl pointer_traits_036e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_const_u16_ptr) -> *mut pair_const_usize_const_u16_ptr { __r }
}

impl pointer_traits_pair_const_usize_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_i32) -> *mut pair_const_usize_i32 { __r }
}

impl pointer_traits_584f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_unique_ptr_i8_array,
    ) -> *mut pair_const_usize_unique_ptr_i8_array {
        __r
    }
}

impl pointer_traits_6e43 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_013f) -> *mut pair_const_usize_013f { __r }
}

impl pointer_traits_9bdd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_unique_ptr_WasmCode,
    ) -> *mut pair_const_usize_unique_ptr_WasmCode {
        __r
    }
}

impl pointer_traits_08fd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_vector_usize) -> *mut pair_const_usize_vector_usize { __r }
}

impl pointer_traits_34ad {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_418c) -> *mut pair_const_usize_418c { __r }
}

impl pointer_traits_pair_const_usize_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_u32) -> *mut pair_const_usize_u32 { __r }
}

impl pointer_traits_baae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_Global_Context) -> *mut pair_const_usize_Global_Context { __r }
}

impl pointer_traits_pair_const_usize_RangeStack_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_RangeStack) -> *mut pair_const_usize_RangeStack { __r }
}

impl pointer_traits_42a9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_Cancelable_ptr) -> *mut pair_const_usize_Cancelable_ptr { __r }
}

impl pointer_traits_d6c0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_CodeEntryMapInfo) -> *mut pair_const_usize_CodeEntryMapInfo {
        __r
    }
}

impl pointer_traits_547c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_JitAllocation) -> *mut pair_const_usize_JitAllocation { __r }
}

impl pointer_traits_pair_const_usize_JitPage_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_JitPage_ptr) -> *mut pair_const_usize_JitPage_ptr { __r }
}

impl pointer_traits_7765 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_WasmCodePointer) -> *mut pair_const_usize_WasmCodePointer {
        __r
    }
}

impl pointer_traits_c651 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_Float64Constant_ptr,
    ) -> *mut pair_const_usize_Float64Constant_ptr {
        __r
    }
}

impl pointer_traits_ae64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_HeapConstant_ptr) -> *mut pair_const_usize_HeapConstant_ptr {
        __r
    }
}

impl pointer_traits_aa3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_70c8) -> *mut pair_const_usize_70c8 { __r }
}

impl pointer_traits_pair_const_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_void_ptr) -> *mut pair_const_usize_void_ptr { __r }
}

impl pointer_traits_65be {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_JSDispatchHandle_u32) -> *mut pair_const_JSDispatchHandle_u32 { __r }
}

impl pointer_traits_3f21 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ThreadId_3104) -> *mut pair_const_ThreadId_3104 { __r }
}

impl pointer_traits_3986 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Vector_const_u32_Tree_ptr,
    ) -> *mut pair_const_Vector_const_u32_Tree_ptr {
        __r
    }
}

impl pointer_traits_7dc9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_252d) -> *mut pair_252d { __r }
}

impl pointer_traits_d94a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_AstRawString_ptr_Entry_ptr,
    ) -> *mut pair_const_AstRawString_ptr_Entry_ptr {
        __r
    }
}

impl pointer_traits_53da {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_c3f5) -> *mut pair_const_Builtin_c3f5 { __r }
}

impl pointer_traits_fa3b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Builtin_CallProbabilities,
    ) -> *mut pair_const_Builtin_CallProbabilities {
        __r
    }
}

impl pointer_traits_pair_const_Builtin_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_u32) -> *mut pair_const_Builtin_u32 { __r }
}

impl pointer_traits_39fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_Cluster_ptr) -> *mut pair_const_Builtin_Cluster_ptr { __r }
}

impl pointer_traits_9e1c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f37d) -> *mut pair_f37d { __r }
}

impl pointer_traits_dcc6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Handle_HeapObject_usize) -> *mut pair_const_Handle_HeapObject_usize {
        __r
    }
}

impl pointer_traits_bae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0776) -> *mut pair_0776 { __r }
}

impl pointer_traits_f002 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1640) -> *mut pair_1640 { __r }
}

impl pointer_traits_923f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_b3e6) -> *mut pair_b3e6 { __r }
}

impl pointer_traits_0143 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_RootIndex_RootConstant_ptr,
    ) -> *mut pair_const_RootIndex_RootConstant_ptr {
        __r
    }
}

impl pointer_traits_2f18 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_82de) -> *mut pair_82de { __r }
}

impl pointer_traits_792a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0cf4) -> *mut pair_0cf4 { __r }
}

impl pointer_traits_a3e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_e8fa) -> *mut pair_e8fa { __r }
}

impl pointer_traits_f71e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1c35) -> *mut pair_1c35 { __r }
}

impl pointer_traits_21ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Tagged_Map_7408) -> *mut pair_const_Tagged_Map_7408 { __r }
}

impl pointer_traits_pair_const_Tagged_Smi_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Tagged_Smi_u32) -> *mut pair_const_Tagged_Smi_u32 { __r }
}

impl pointer_traits_pair_const_MoveKey_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_MoveKey_usize) -> *mut pair_const_MoveKey_usize { __r }
}

impl pointer_traits_b36a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3580) -> *mut pair_3580 { __r }
}

impl pointer_traits_de2c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_2ce0) -> *mut pair_2ce0 { __r }
}

impl pointer_traits_33bd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_InstructionOperand_i32) -> *mut pair_const_InstructionOperand_i32 {
        __r
    }
}

impl pointer_traits_d5ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1e97) -> *mut pair_1e97 { __r }
}

impl pointer_traits_081e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_MapRef_ZoneVector_MapRef,
    ) -> *mut pair_const_MapRef_ZoneVector_MapRef {
        __r
    }
}

impl pointer_traits_43ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_454e) -> *mut pair_454e { __r }
}

impl pointer_traits_9946 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_2ac4) -> *mut pair_const_RpoNumber_2ac4 { __r }
}

impl pointer_traits_2527 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_2a84) -> *mut pair_const_RpoNumber_2a84 { __r }
}

impl pointer_traits_2110 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_a982) -> *mut pair_const_RpoNumber_a982 { __r }
}

impl pointer_traits_f713 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_LoadOp_ptr_b329) -> *mut pair_const_LoadOp_ptr_b329 { __r }
}

impl pointer_traits_pair_const_OpIndex_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_usize) -> *mut pair_const_OpIndex_usize { __r }
}

impl pointer_traits_fca2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_de11) -> *mut pair_const_OpIndex_de11 { __r }
}

impl pointer_traits_7c1a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_99ac) -> *mut pair_const_OpIndex_99ac { __r }
}

impl pointer_traits_92e2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_dd4e) -> *mut pair_const_OpIndex_dd4e { __r }
}

impl pointer_traits_pair_const_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_OpIndex) -> *mut pair_const_OpIndex_OpIndex { __r }
}

impl pointer_traits_3a96 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_PackNode_ptr) -> *mut pair_const_OpIndex_PackNode_ptr { __r }
}

impl pointer_traits_pair_const_OpIndex_BaseData_ptr {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_OpIndex_BaseData_6c8c3,
    ) -> *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 {
        __r
    }
}

impl pointer_traits_pair_const_OpIndex_ValueType_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_ValueType) -> *mut pair_const_OpIndex_ValueType { __r }
}

impl pointer_traits_02be {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7640) -> *mut pair_7640 { __r }
}

impl pointer_traits_8898 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_df50) -> *mut pair_df50 { __r }
}

impl pointer_traits_a106 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3fd4) -> *mut pair_3fd4 { __r }
}

impl pointer_traits_513a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f3ab) -> *mut pair_f3ab { __r }
}

impl pointer_traits_1bb8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_399f) -> *mut pair_399f { __r }
}

impl pointer_traits_f85e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_BasicBlock_ptr_Block_ptr,
    ) -> *mut pair_const_BasicBlock_ptr_Block_ptr {
        __r
    }
}

impl pointer_traits_3951 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_DeoptFrame_ptr_i32) -> *mut pair_const_DeoptFrame_ptr_i32 { __r }
}

impl pointer_traits_8f97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6cf0) -> *mut pair_6cf0 { __r }
}

impl pointer_traits_00ca {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_NodeBase_ptr_OpIndex) -> *mut pair_const_NodeBase_ptr_OpIndex { __r }
}

impl pointer_traits_9604 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_VirtualObject_ptr_i32) -> *mut pair_const_VirtualObject_ptr_i32 {
        __r
    }
}

impl pointer_traits_b632 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Bytecode_0f59) -> *mut pair_const_Bytecode_0f59 { __r }
}

impl pointer_traits_5413 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_9265) -> *mut pair_9265 { __r }
}

impl pointer_traits_e26d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Key_5a77) -> *mut pair_const_Key_5a77 { __r }
}

impl pointer_traits_a6f7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_90cb) -> *mut pair_90cb { __r }
}

impl pointer_traits_62cd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c9b4) -> *mut pair_c9b4 { __r }
}

impl pointer_traits_cbdf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3afd) -> *mut pair_3afd { __r }
}

impl pointer_traits_6d06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_041c) -> *mut pair_const_String16_041c { __r }
}

impl pointer_traits_b754 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_50e4) -> *mut pair_const_String16_50e4 { __r }
}

impl pointer_traits_3cc4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_094e) -> *mut pair_const_String16_094e { __r }
}

impl pointer_traits_422f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_String16_unique_ptr_Value,
    ) -> *mut pair_const_String16_unique_ptr_Value {
        __r
    }
}

impl pointer_traits_f8ca {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_String16_unordered_set_i32,
    ) -> *mut pair_const_String16_unordered_set_i32 {
        __r
    }
}

impl pointer_traits_b77b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_vector_i32) -> *mut pair_const_String16_vector_i32 { __r }
}

impl pointer_traits_fffc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_011b) -> *mut pair_const_String16_011b { __r }
}

impl pointer_traits_2ef7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_BreakpointInfo) -> *mut pair_const_String16_BreakpointInfo {
        __r
    }
}

impl pointer_traits_dd51 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_7018) -> *mut pair_const_String16_7018 { __r }
}

impl pointer_traits_8bfa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_d8d8) -> *mut pair_d8d8 { __r }
}

impl pointer_traits_0160 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_ptr_u8_ptr) -> *mut pair_const_void_ptr_ptr_u8_ptr { __r }
}

impl pointer_traits_d782 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_void_ptr_ptr) -> *mut pair_const_void_ptr_void_ptr_ptr {
        __r
    }
}

impl __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_void_ptr_usize_ee42e,
    ) -> *mut __Cr_pair_const_void_ptr_usize_ee42e {
        __r
    }
}

impl pointer_traits_a4c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0809) -> *mut pair_0809 { __r }
}

impl pointer_traits_0531 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_cce8) -> *mut pair_cce8 { __r }
}

impl pointer_traits_66c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6c8f) -> *mut pair_6c8f { __r }
}

impl pointer_traits_b336 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c629) -> *mut pair_c629 { __r }
}

impl pointer_traits_3eda {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_58c7) -> *mut pair_58c7 { __r }
}

impl pointer_traits_9042 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Isolate_ptr_HeadAndTail) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        __r
    }
}

impl pointer_traits_34e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_8a5b) -> *mut pair_8a5b { __r }
}

impl pointer_traits_a7b0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_24f3) -> *mut pair_24f3 { __r }
}

impl pointer_traits_7fdc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Label_ptr_vector_i32) -> *mut pair_const_Label_ptr_vector_i32 { __r }
}

impl pointer_traits_527a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3980) -> *mut pair_3980 { __r }
}

impl pointer_traits_a2d5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_MutablePage_ptr_isize) -> *mut pair_const_MutablePage_ptr_isize {
        __r
    }
}

impl pointer_traits_2f56 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_71a7) -> *mut pair_71a7 { __r }
}

impl pointer_traits_pair_const_Scope_ptr_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Scope_ptr_i32) -> *mut pair_const_Scope_ptr_i32 { __r }
}

impl pointer_traits_pair_const_Zone_ptr_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Zone_ptr_usize) -> *mut pair_const_Zone_ptr_usize { __r }
}

impl pointer_traits_cd20 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6e40) -> *mut pair_6e40 { __r }
}

impl pointer_traits_603b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_BasicBlock_ptr_Node_ptr) -> *mut pair_const_BasicBlock_ptr_Node_ptr {
        __r
    }
}

impl pointer_traits_6981 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Impl_ptr_vector_Node_ptr,
    ) -> *mut pair_const_Impl_ptr_vector_Node_ptr {
        __r
    }
}

impl pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Impl_ptr_Node_ptr) -> *mut pair_const_Impl_ptr_Node_ptr { __r }
}

impl pointer_traits_a52d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4d17) -> *mut pair_4d17 { __r }
}

impl pointer_traits_pair_const_Node_ptr_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_bool) -> *mut pair_const_Node_ptr_bool { __r }
}

impl pointer_traits_pair_const_Node_ptr_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_i32) -> *mut pair_const_Node_ptr_i32 { __r }
}

impl pointer_traits_082d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_89b7) -> *mut pair_const_Node_ptr_89b7 { __r }
}

impl pointer_traits_da9d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_e8ba) -> *mut pair_const_Node_ptr_e8ba { __r }
}

impl pointer_traits_a62d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> *mut __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __r
    }
}

impl pointer_traits_77be {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_TopLevelLiveRange_ptr_Vote,
    ) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        __r
    }
}

impl pointer_traits_831a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_TopLevelLiveRange_ptr_i32,
    ) -> *mut pair_const_TopLevelLiveRange_ptr_i32 {
        __r
    }
}

impl pointer_traits_2422 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7cc8) -> *mut pair_7cc8 { __r }
}

impl pointer_traits_213d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_71cf) -> *mut pair_71cf { __r }
}

impl pointer_traits_b268 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_70af) -> *mut pair_70af { __r }
}

impl pointer_traits_a913 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_303e) -> *mut pair_303e { __r }
}

impl pointer_traits_fc00 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ValueNode_ptr_NodeUse) -> *mut pair_const_ValueNode_ptr_NodeUse {
        __r
    }
}

impl pointer_traits_e307 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ValueNode_ptr_Range) -> *mut pair_const_ValueNode_ptr_Range { __r }
}

impl pointer_traits_a319 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_5713) -> *mut pair_5713 { __r }
}

impl pointer_traits_4185 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6a94) -> *mut pair_6a94 { __r }
}

impl pointer_traits_616d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_01e1) -> *mut pair_01e1 { __r }
}

impl pointer_traits_795a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7c56) -> *mut pair_7c56 { __r }
}

impl pointer_traits_ee9a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c823) -> *mut pair_c823 { __r }
}

impl pointer_traits_4034 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4b1c) -> *mut pair_4b1c { __r }
}

impl pointer_traits_3abd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_8f31) -> *mut pair_8f31 { __r }
}

impl pointer_traits_5e7c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_a4c2) -> *mut pair_a4c2 { __r }
}

impl pointer_traits_d6f0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_V8RuntimeAgentImpl_ptr_i32,
    ) -> *mut pair_const_V8RuntimeAgentImpl_ptr_i32 {
        __r
    }
}

impl pointer_traits_be7a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_43a2) -> *mut pair_const_void_ptr_43a2 { __r }
}

impl __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_void_ptr_usize_3db30,
    ) -> *mut __Cr_pair_const_void_ptr_usize_3db30 {
        __r
    }
}

impl pointer_traits_0029 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_HeadAndTail) -> *mut pair_const_void_ptr_HeadAndTail { __r }
}

impl pointer_traits_Bracket_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut ControlEquivalence_Bracket) -> *mut ControlEquivalence_Bracket { __r }
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_6593b(
    __p: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry,
) -> *mut SwissNameDictionary_Rehash_LocalIsolate_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_3e5c4(
    __p: *mut FastIterateArray_Entry,
) -> *mut FastIterateArray_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_85e36(
    __p: *mut SwissNameDictionary_Rehash_Isolate_Entry,
) -> *mut SwissNameDictionary_Rehash_Isolate_Entry {
    __p
}

#[inline]
pub unsafe fn __to_address_LoopHeader(
    __p: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
) -> *mut RawMachineAssembler_MakeReschedulable_LoopHeader {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_State_ptr_State_ptr_ptr_141_13f60(
    __p: *mut *mut Formatter_State,
) -> *mut *mut Formatter_State {
    __p
}

#[inline]
pub unsafe fn __to_address_StackTraceDebugDetails(__p: *mut StackTraceDebugDetails) -> *mut StackTraceDebugDetails {
    __p
}

#[inline]
pub unsafe fn __to_address_bool(__p: *mut bool) -> *mut bool { __p }

#[inline]
pub unsafe fn __to_address_i8_ptr(__p: *mut *mut i8) -> *mut *mut i8 { __p }

#[inline]
pub unsafe fn __Cr___to_address_u16_u16_ptr_141_9f086(__p: *mut u16) -> *mut u16 { __p }

#[inline]
pub unsafe fn __Cr___to_address_i8_i8_ptr_141_45058(__p: *mut i8) -> *mut i8 { __p }

#[inline]
pub unsafe fn __to_address_const_bool(__p: *const bool) -> *const bool { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c(__p: *mut *const i8) -> *mut *const i8 { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c(__p: *const *const i8) -> *const *const i8 { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_u16_u16_ptr_141_9444a(__p: *const u16) -> *const u16 { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_fe9fd(
    __p: *mut *const HeapObjectHeader,
) -> *mut *const HeapObjectHeader {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c(
    __p: *const *const HeapObjectHeader,
) -> *const *const HeapObjectHeader {
    __p
}

#[inline]
pub unsafe fn __to_address_const_f64(__p: *const f64) -> *const f64 { __p }

#[inline]
pub unsafe fn __to_address_const_f32(__p: *const f32) -> *const f32 { __p }

#[inline]
pub unsafe fn __to_address_const_UnicodeString(__p: *const UnicodeString) -> *const UnicodeString { __p }

#[inline]
pub unsafe fn __to_address_const_i32(__p: *const i32) -> *const i32 { __p }

#[inline]
pub unsafe fn __to_address_const_csub_match(__p: *const csub_match) -> *const csub_match { __p }

#[inline]
pub unsafe fn __to_address_cbe7(
    __p: *const pair_const_void_ptr_const_void_ptr,
) -> *const pair_const_void_ptr_const_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_i32_i32(__p: *const pair_i32_i32) -> *const pair_i32_i32 { __p }

#[inline]
pub unsafe fn __to_address_1ae0(
    __p: *const pair_span_const_u8_span_const_u8,
) -> *const pair_span_const_u8_span_const_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_b1ba(__p: *const pair_span_const_u8_f2cd) -> *const pair_span_const_u8_f2cd { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_de40b(
    __p: *const __Cr_pair_span_const_u8_member_5423f,
) -> *const __Cr_pair_span_const_u8_member_5423f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_c2fa6(
    __p: *const __Cr_pair_span_const_u8_member_1a949,
) -> *const __Cr_pair_span_const_u8_member_1a949 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_13fc1(
    __p: *const __Cr_pair_span_const_u8_member_f376f,
) -> *const __Cr_pair_span_const_u8_member_f376f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_77e8c(
    __p: *const __Cr_pair_span_const_u8_member_220ec,
) -> *const __Cr_pair_span_const_u8_member_220ec {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_81c4b(
    __p: *const __Cr_pair_span_const_u8_member_1bc98,
) -> *const __Cr_pair_span_const_u8_member_1bc98 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_413bc(
    __p: *const __Cr_pair_span_const_u8_member_022b3,
) -> *const __Cr_pair_span_const_u8_member_022b3 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_string_string(__p: *const pair_string_string) -> *const pair_string_string { __p }

#[inline]
pub unsafe fn __to_address_const_pair_usize_const_i8_ptr(
    __p: *const pair_usize_const_i8_ptr,
) -> *const pair_usize_const_i8_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_0a08(
    __p: *const pair_Handle_String__Handle_Object,
) -> *const pair_Handle_String__Handle_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_fn_void_ptr(
    __p: *const __Cr_pair_fn_void_ptr_77475,
) -> *const __Cr_pair_fn_void_ptr_77475 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_shared_ptr_Global_Value(
    __p: *const shared_ptr_Global_Value,
) -> *const shared_ptr_Global_Value {
    __p
}

#[inline]
pub unsafe fn __to_address_const_shared_ptr_StackFrame(
    __p: *const shared_ptr_StackFrame,
) -> *const shared_ptr_StackFrame {
    __p
}

#[inline]
pub unsafe fn __to_address_const_string(__p: *const string) -> *const string { __p }

#[inline]
pub unsafe fn __to_address_const_string_view(__p: *const string_view) -> *const string_view { __p }

#[inline]
pub unsafe fn __to_address_4ac8(__p: *const tuple_const_i8_ptr_601b) -> *const tuple_const_i8_ptr_601b { __p }

#[inline]
pub unsafe fn __to_address_b34f(__p: *const tuple_const_i8_ptr_0dbc) -> *const tuple_const_i8_ptr_0dbc { __p }

#[inline]
pub unsafe fn __to_address_const_vector_u8(__p: *const vector_u8) -> *const vector_u8 { __p }

#[inline]
pub unsafe fn __to_address_const_vector_ValueType(__p: *const vector_ValueType) -> *const vector_ValueType { __p }

#[inline]
pub unsafe fn __to_address_const_u8_ptr(__p: *mut *const u8) -> *mut *const u8 { __p }

#[inline]
pub unsafe fn __to_address_const_u8(__p: *const u8) -> *const u8 { __p }

#[inline]
pub unsafe fn __to_address_const_u32(__p: *const u32) -> *const u32 { __p }

#[inline]
pub unsafe fn __to_address_const_usize(__p: *const usize) -> *const usize { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_u16_u16_ptr_141_a1ae0(__p: *const u16) -> *const u16 { __p }

#[inline]
pub unsafe fn __to_address_const_Allocation(
    __p: *const AllocationProfile_Allocation,
) -> *const AllocationProfile_Allocation {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Sample(__p: *const AllocationProfile_Sample) -> *const AllocationProfile_Sample { __p }

#[inline]
pub unsafe fn __to_address_const_CFunction(__p: *const CFunction) -> *const CFunction { __p }

#[inline]
pub unsafe fn __to_address_const_CpuProfileDeoptFrame(__p: *const CpuProfileDeoptFrame) -> *const CpuProfileDeoptFrame {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CpuProfileNode_ptr(__p: *mut *const CpuProfileNode) -> *mut *const CpuProfileNode {
    __p
}

#[inline]
pub unsafe fn __to_address_const_UseCounterFeature(
    __p: *const Isolate_UseCounterFeature,
) -> *const Isolate_UseCounterFeature {
    __p
}

#[inline]
pub unsafe fn __to_address_16f2(__p: *const DiscriminatedUnion_f0d8) -> *const DiscriminatedUnion_f0d8 { __p }

#[inline]
pub unsafe fn __to_address_58d2(__p: *mut *const TemplateHashMapEntry_d008) -> *mut *const TemplateHashMapEntry_d008 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_PatternItem(__p: *const PatternItem) -> *const PatternItem { __p }

#[inline]
pub unsafe fn __to_address_const_PatternMap(__p: *const PatternMap) -> *const PatternMap { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_141_3515a(
    __p: *mut *const AstRawString,
) -> *mut *const AstRawString {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_141_367ae(
    __p: *const *const AstRawString,
) -> *const *const AstRawString {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CodeEntryAndPosition(__p: *const CodeEntryAndPosition) -> *const CodeEntryAndPosition {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ContextWorklistPair(__p: *const ContextWorklistPair) -> *const ContextWorklistPair {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CoverageBlock(__p: *const CoverageBlock) -> *const CoverageBlock { __p }

#[inline]
pub unsafe fn __to_address_const_DirectHandle_AccessorInfo(
    __p: *const DirectHandle_AccessorInfo,
) -> *const DirectHandle_AccessorInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_3a75(
    __p: *const DirectHandle_ExposedTrustedObject,
) -> *const DirectHandle_ExposedTrustedObject {
    __p
}

#[inline]
pub unsafe fn __to_address_2805(
    __p: *const DirectHandle_FunctionTemplateInfo,
) -> *const DirectHandle_FunctionTemplateInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_8582(__p: *const DirectHandle_InstructionStream) -> *const DirectHandle_InstructionStream {
    __p
}

#[inline]
pub unsafe fn __to_address_0702(__p: *const DirectHandle_InterceptorInfo) -> *const DirectHandle_InterceptorInfo { __p }

#[inline]
pub unsafe fn __to_address_const_DirectHandle_Map(__p: *const DirectHandle_Map) -> *const DirectHandle_Map { __p }

#[inline]
pub unsafe fn __to_address_const_DirectHandle_Object(__p: *const DirectHandle_Object) -> *const DirectHandle_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DirectHandle_Script(__p: *const DirectHandle_Script) -> *const DirectHandle_Script {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DirectHandle_String_(__p: *const DirectHandle_String_) -> *const DirectHandle_String_ {
    __p
}

#[inline]
pub unsafe fn __to_address_7f44(
    __p: *const DirectHandleUnchecked_JSMessageObject,
) -> *const DirectHandleUnchecked_JSMessageObject {
    __p
}

#[inline]
pub unsafe fn __to_address_47ec(
    __p: *const DirectHandleUnchecked_SourceTextModule,
) -> *const DirectHandleUnchecked_SourceTextModule {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ExternalPointerTag(__p: *const ExternalPointerTag) -> *const ExternalPointerTag { __p }

#[inline]
pub unsafe fn __to_address_const_Handle_Map(__p: *const Handle_Map) -> *const Handle_Map { __p }

#[inline]
pub unsafe fn __to_address_const_LocalUnchecked_Message(
    __p: *const LocalUnchecked_Message,
) -> *const LocalUnchecked_Message {
    __p
}

#[inline]
pub unsafe fn __to_address_const_LocalUnchecked_Module(
    __p: *const LocalUnchecked_Module,
) -> *const LocalUnchecked_Module {
    __p
}

#[inline]
pub unsafe fn __to_address_const_MachineRepresentation(
    __p: *const MachineRepresentation,
) -> *const MachineRepresentation {
    __p
}

#[inline]
pub unsafe fn __to_address_const_MachineType(__p: *const MachineType) -> *const MachineType { __p }

#[inline]
pub unsafe fn __to_address_const_PinnedObjectEntry(__p: *const PinnedObjectEntry) -> *const PinnedObjectEntry { __p }

#[inline]
pub unsafe fn __to_address_const_ProfileNode_ptr(__p: *mut *const ProfileNode) -> *mut *const ProfileNode { __p }

#[inline]
pub unsafe fn __to_address_93d3(__p: *const SerializeEmbedderFieldsCallback) -> *const SerializeEmbedderFieldsCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_const_SpeculationMode(__p: *const SpeculationMode) -> *const SpeculationMode { __p }

#[inline]
pub unsafe fn __to_address_const_Tagged_Context(__p: *const Tagged_Context) -> *const Tagged_Context { __p }

#[inline]
pub unsafe fn __to_address_const_CaseInfo(__p: *const CaseInfo) -> *const CaseInfo { __p }

#[inline]
pub unsafe fn __to_address_const_CompilationDependency_ptr(
    __p: *mut *const CompilationDependency,
) -> *mut *const CompilationDependency {
    __p
}

#[inline]
pub unsafe fn __to_address_const_LoopInfo(__p: *const LoopInfo) -> *const LoopInfo { __p }

#[inline]
pub unsafe fn __to_address_const_MapRef(__p: *const MapRef) -> *const MapRef { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Type_Type_ptr_141_f20ba(__p: *const Type) -> *const Type { __p }

#[inline]
pub unsafe fn __to_address_const_UseInterval(__p: *const UseInterval) -> *const UseInterval { __p }

#[inline]
pub unsafe fn __to_address_const_Block_ptr(__p: *mut *const Block) -> *mut *const Block { __p }

#[inline]
pub unsafe fn __to_address_const_Instr(__p: *const FrameStateData_Instr) -> *const FrameStateData_Instr { __p }

#[inline]
pub unsafe fn __to_address_const_MapMaskAndOr(__p: *const MapMaskAndOr) -> *const MapMaskAndOr { __p }

#[inline]
pub unsafe fn __to_address_f388(__p: *const MaybeRegisterRepresentation) -> *const MaybeRegisterRepresentation { __p }

#[inline]
pub unsafe fn __to_address_const_OpIndex(__p: *const OpIndex) -> *const OpIndex { __p }

#[inline]
pub unsafe fn __to_address_const_RegisterRepresentation(
    __p: *const RegisterRepresentation,
) -> *const RegisterRepresentation {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Kind_Kind_ptr_141_2ac3f(
    __p: *const Simd128BinopOp_Kind,
) -> *const Simd128BinopOp_Kind {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Kind_Kind_ptr_141_f246f(
    __p: *const Simd128UnaryOp_Kind,
) -> *const Simd128UnaryOp_Kind {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_a4b8a(
    __p: *const SnapshotTable_bool_Snapshot,
) -> *const SnapshotTable_bool_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f2414(
    __p: *const SnapshotTable_const_ValueNode_ptr_Snapshot,
) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_bd470(
    __p: *const SnapshotTable_MapMaskAndOr_Snapshot,
) -> *const SnapshotTable_MapMaskAndOr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_5fd30(
    __p: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f9f65(
    __p: *const SnapshotTable_OpIndex_VariableData_Snapshot,
) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_76255(
    __p: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_2a93c(
    __p: *const SnapshotTable_8e6a_Snapshot,
) -> *const SnapshotTable_8e6a_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_efe47(
    __p: *const SnapshotTable_Type_Snapshot,
) -> *const SnapshotTable_Type_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_658d8(
    __p: *const SnapshotTable_ValueNode_ptr_Snapshot,
) -> *const SnapshotTable_ValueNode_ptr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_ab950(
    __p: *const FieldValuesTable_Snapshot,
) -> *const FieldValuesTable_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f1832(
    __p: *const SnapshotTable_ValueType_Snapshot,
) -> *const SnapshotTable_ValueType_Snapshot {
    __p
}

#[inline]
pub unsafe fn __to_address_const_StoreObservability(__p: *const StoreObservability) -> *const StoreObservability { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Type_Type_ptr_141_27408(
    __p: *const crate::src::compiler::turboshaft::types::Type,
) -> *const crate::src::compiler::turboshaft::types::Type {
    __p
}

#[inline]
pub unsafe fn __to_address_const_V_Any(__p: *const V_Any) -> *const V_Any { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Value_Value_ptr_141_beff8(__p: *const Value) -> *const Value { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f(
    __p: *const *const BasicBlock,
) -> *const *const BasicBlock {
    __p
}

#[inline]
pub unsafe fn __to_address_const_NodeBase_ptr(__p: *mut *const NodeBase) -> *mut *const NodeBase { __p }

#[inline]
pub unsafe fn __to_address_const_VirtualObject_ptr(__p: *mut *const VirtualObject) -> *mut *const VirtualObject { __p }

#[inline]
pub unsafe fn __to_address_const_BytecodeArgumentCheck(
    __p: *const BytecodeArgumentCheck,
) -> *const BytecodeArgumentCheck {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CharacterRange(__p: *const CharacterRange) -> *const CharacterRange { __p }

#[inline]
pub unsafe fn __to_address_const_Instruction(__p: *const Instruction) -> *const Instruction { __p }

#[inline]
pub unsafe fn __to_address_const_Interval(__p: *const Interval) -> *const Interval { __p }

#[inline]
pub unsafe fn __to_address_const_TrappingInstructionData(
    __p: *const TrappingInstructionData,
) -> *const TrappingInstructionData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Value_Value_ptr_141_7d7e5(
    __p: *const crate::src::wasm::turboshaft_graph_interface::Value,
) -> *const crate::src::wasm::turboshaft_graph_interface::Value {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CanonicalValueType(__p: *const CanonicalValueType) -> *const CanonicalValueType { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Value_Value_ptr_141_596dc(
    __p: *const DebugSideTable_Entry_Value,
) -> *const DebugSideTable_Entry_Value {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Entry(__p: *const DebugSideTable_Entry) -> *const DebugSideTable_Entry { __p }

#[inline]
pub unsafe fn __to_address_const_LiftoffVarState(__p: *const LiftoffVarState) -> *const LiftoffVarState { __p }

#[inline]
pub unsafe fn __to_address_const_ModuleTypeIndex(__p: *const ModuleTypeIndex) -> *const ModuleTypeIndex { __p }

#[inline]
pub unsafe fn __to_address_const_CanonicalType(
    __p: *const TypeCanonicalizer_CanonicalType,
) -> *const TypeCanonicalizer_CanonicalType {
    __p
}

#[inline]
pub unsafe fn __to_address_b65d(__p: *const ValueBase_FullValidationTag) -> *const ValueBase_FullValidationTag { __p }

#[inline]
pub unsafe fn __to_address_const_ValueBase_NoValidationTag(
    __p: *const ValueBase_NoValidationTag,
) -> *const ValueBase_NoValidationTag {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ValueKind(__p: *const ValueKind) -> *const ValueKind { __p }

#[inline]
pub unsafe fn __to_address_const_ValueType(__p: *const ValueType) -> *const ValueType { __p }

#[inline]
pub unsafe fn __to_address_const_WasmCodeRange(__p: *const WasmCodeRange) -> *const WasmCodeRange { __p }

#[inline]
pub unsafe fn __to_address_const_WasmExport(__p: *const WasmExport) -> *const WasmExport { __p }

#[inline]
pub unsafe fn __to_address_const_WasmMemory(__p: *const WasmMemory) -> *const WasmMemory { __p }

#[inline]
pub unsafe fn __to_address_const_WasmDataSegment(
    __p: *const WasmModuleBuilder_WasmDataSegment,
) -> *const WasmModuleBuilder_WasmDataSegment {
    __p
}

#[inline]
pub unsafe fn __to_address_const_WellKnownImport(__p: *const WellKnownImport) -> *const WellKnownImport { __p }

#[inline]
pub unsafe fn __to_address_const_String16(__p: *const String16) -> *const String16 { __p }

#[inline]
pub unsafe fn __to_address_ObjectStatsEntry(
    __p: *mut HeapStatistics_ObjectStatsEntry,
) -> *mut HeapStatistics_ObjectStatsEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_PageStatistics(
    __p: *mut HeapStatistics_PageStatistics,
) -> *mut HeapStatistics_PageStatistics {
    __p
}

#[inline]
pub unsafe fn __to_address_SpaceStatistics(
    __p: *mut HeapStatistics_SpaceStatistics,
) -> *mut HeapStatistics_SpaceStatistics {
    __p
}

#[inline]
pub unsafe fn __to_address_SweptPageState(__p: *mut SweepingState_SweptPageState) -> *mut SweepingState_SweptPageState {
    __p
}

#[inline]
pub unsafe fn __to_address_SweepingState(__p: *mut SweepingState) -> *mut SweepingState { __p }

#[inline]
pub unsafe fn __to_address_BasePage_ptr(__p: *mut *mut BasePage) -> *mut *mut BasePage { __p }

#[inline]
pub unsafe fn __to_address_const_BasePage_ptr(__p: *const *mut BasePage) -> *const *mut BasePage { __p }

#[inline]
pub unsafe fn __to_address_9a5c(
    __p: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Block_Block_ptr_141_69692(__p: *mut FreeList_Block) -> *mut FreeList_Block { __p }

#[inline]
pub unsafe fn __to_address_const_Entry_ptr(__p: *const *mut FreeList_Entry) -> *const *mut FreeList_Entry { __p }

#[inline]
pub unsafe fn __to_address_HeapBase_ptr(__p: *mut *mut HeapBase) -> *mut *mut HeapBase { __p }

#[inline]
pub unsafe fn __to_address_MoveListener_ptr(__p: *mut *mut MoveListener) -> *mut *mut MoveListener { __p }

#[inline]
pub unsafe fn __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_896d2(
    __p: *mut *mut NormalPage,
) -> *mut *mut NormalPage {
    __p
}

#[inline]
pub unsafe fn __to_address_NormalPageSpace_ptr(__p: *mut *mut NormalPageSpace) -> *mut *mut NormalPageSpace { __p }

#[inline]
pub unsafe fn __to_address_PageMemoryRegion_ptr(__p: *mut *mut PageMemoryRegion) -> *mut *mut PageMemoryRegion { __p }

#[inline]
pub unsafe fn __to_address_PreFinalizer(__p: *mut PreFinalizer) -> *mut PreFinalizer { __p }

#[inline]
pub unsafe fn __to_address_AllocationObserver_ptr(
    __p: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __p
}

#[inline]
pub unsafe fn __to_address_0892(
    __p: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __p
}

#[inline]
pub unsafe fn __to_address_f64(__p: *mut f64) -> *mut f64 { __p }

#[inline]
pub unsafe fn __to_address_f32(__p: *mut f32) -> *mut f32 { __p }

#[inline]
pub unsafe fn __to_address_Local(
    __p: *mut Worklist_Tagged_HeapObject_64_Local,
) -> *mut Worklist_Tagged_HeapObject_64_Local {
    __p
}

#[inline]
pub unsafe fn __to_address_Locale(__p: *mut Locale) -> *mut Locale { __p }

#[inline]
pub unsafe fn __to_address_MeasureUnit(__p: *mut MeasureUnit) -> *mut MeasureUnit { __p }

#[inline]
pub unsafe fn __to_address_UnicodeString(__p: *mut UnicodeString) -> *mut UnicodeString { __p }

#[inline]
pub unsafe fn __to_address_i32_ptr(__p: *mut *mut i32) -> *mut *mut i32 { __p }

#[inline]
pub unsafe fn __to_address_i32(__p: *mut i32) -> *mut i32 { __p }

#[inline]
pub unsafe fn __to_address_isize(__p: *mut isize) -> *mut isize { __p }

#[inline]
pub unsafe fn __to_address_i16(__p: *mut i16) -> *mut i16 { __p }

#[inline]
pub unsafe fn __Cr___to_address_i8_i8_ptr_141_6f51d(__p: *mut i8) -> *mut i8 { __p }

#[inline]
pub unsafe fn __to_address_92d4(__p: *mut __hash_node_a67a) -> *mut __hash_node_a67a { __p }

#[inline]
pub unsafe fn __to_address_192c(__p: *mut __hash_node_a7c8) -> *mut __hash_node_a7c8 { __p }

#[inline]
pub unsafe fn __to_address_0fe3(__p: *mut __hash_node_a6ad) -> *mut __hash_node_a6ad { __p }

#[inline]
pub unsafe fn __to_address_fcf7(__p: *mut __hash_node_b8cc) -> *mut __hash_node_b8cc { __p }

#[inline]
pub unsafe fn __to_address_6017(__p: *mut __hash_node_df8d) -> *mut __hash_node_df8d { __p }

#[inline]
pub unsafe fn __to_address_d426(__p: *mut __hash_node_5227) -> *mut __hash_node_5227 { __p }

#[inline]
pub unsafe fn __to_address_14f2(__p: *mut __hash_node_bd3b) -> *mut __hash_node_bd3b { __p }

#[inline]
pub unsafe fn __to_address_babf(__p: *mut __hash_node_e770) -> *mut __hash_node_e770 { __p }

#[inline]
pub unsafe fn __to_address_2792(__p: *mut __hash_node_f2c3) -> *mut __hash_node_f2c3 { __p }

#[inline]
pub unsafe fn __to_address_013c(__p: *mut __hash_node_a2cf) -> *mut __hash_node_a2cf { __p }

#[inline]
pub unsafe fn __to_address_562b(__p: *mut __hash_node_6f99) -> *mut __hash_node_6f99 { __p }

#[inline]
pub unsafe fn __to_address_da15(__p: *mut __hash_node_2ed0) -> *mut __hash_node_2ed0 { __p }

#[inline]
pub unsafe fn __to_address_8d49(__p: *mut __hash_node_5bed) -> *mut __hash_node_5bed { __p }

#[inline]
pub unsafe fn __to_address_cc64(__p: *mut __hash_node_e6e8) -> *mut __hash_node_e6e8 { __p }

#[inline]
pub unsafe fn __to_address_da3f(__p: *mut __hash_node_6196) -> *mut __hash_node_6196 { __p }

#[inline]
pub unsafe fn __to_address_e5ef(__p: *mut __hash_node_cae0) -> *mut __hash_node_cae0 { __p }

#[inline]
pub unsafe fn __to_address_b97c(__p: *mut __hash_node_b42f) -> *mut __hash_node_b42f { __p }

#[inline]
pub unsafe fn __to_address_5e9e(__p: *mut __hash_node_8ab7) -> *mut __hash_node_8ab7 { __p }

#[inline]
pub unsafe fn __to_address_0264(__p: *mut __hash_node_0e35) -> *mut __hash_node_0e35 { __p }

#[inline]
pub unsafe fn __to_address_c516(__p: *mut __hash_node_5591) -> *mut __hash_node_5591 { __p }

#[inline]
pub unsafe fn __to_address_4c83(__p: *mut __hash_node_7495) -> *mut __hash_node_7495 { __p }

#[inline]
pub unsafe fn __to_address_7059(__p: *mut __hash_node_203f) -> *mut __hash_node_203f { __p }

#[inline]
pub unsafe fn __to_address_4422(__p: *mut __hash_node_5a41) -> *mut __hash_node_5a41 { __p }

#[inline]
pub unsafe fn __to_address_cd2b(__p: *mut __hash_node_7615) -> *mut __hash_node_7615 { __p }

#[inline]
pub unsafe fn __to_address_0092(__p: *mut __hash_node_54bb) -> *mut __hash_node_54bb { __p }

#[inline]
pub unsafe fn __to_address_012e(__p: *mut __hash_node_d494) -> *mut __hash_node_d494 { __p }

#[inline]
pub unsafe fn __to_address_8dee(__p: *mut __hash_node_c1bf) -> *mut __hash_node_c1bf { __p }

#[inline]
pub unsafe fn __to_address_d663(__p: *mut __hash_node_c0d8) -> *mut __hash_node_c0d8 { __p }

#[inline]
pub unsafe fn __to_address_97a0(__p: *mut __hash_node_7c4a) -> *mut __hash_node_7c4a { __p }

#[inline]
pub unsafe fn __to_address_1aae(__p: *mut __hash_node_eaaf) -> *mut __hash_node_eaaf { __p }

#[inline]
pub unsafe fn __to_address_dde4(__p: *mut __hash_node_d457) -> *mut __hash_node_d457 { __p }

#[inline]
pub unsafe fn __to_address_03ed(__p: *mut __hash_node_ebb4) -> *mut __hash_node_ebb4 { __p }

#[inline]
pub unsafe fn __to_address_5d98(__p: *mut __hash_node_3bf9) -> *mut __hash_node_3bf9 { __p }

#[inline]
pub unsafe fn __to_address_15ad(__p: *mut __hash_node_6e32) -> *mut __hash_node_6e32 { __p }

#[inline]
pub unsafe fn __to_address_23cb(__p: *mut __hash_node_0605) -> *mut __hash_node_0605 { __p }

#[inline]
pub unsafe fn __to_address_2174(__p: *mut __hash_node_1d02) -> *mut __hash_node_1d02 { __p }

#[inline]
pub unsafe fn __to_address_e798(__p: *mut __hash_node_f869) -> *mut __hash_node_f869 { __p }

#[inline]
pub unsafe fn __to_address_f33f(__p: *mut __hash_node_2d10) -> *mut __hash_node_2d10 { __p }

#[inline]
pub unsafe fn __to_address_37f1(__p: *mut __hash_node_eacd) -> *mut __hash_node_eacd { __p }

#[inline]
pub unsafe fn __to_address_beba(__p: *mut __hash_node_099e) -> *mut __hash_node_099e { __p }

#[inline]
pub unsafe fn __to_address_42a7(__p: *mut __hash_node_057e) -> *mut __hash_node_057e { __p }

#[inline]
pub unsafe fn __to_address_3d22(__p: *mut __hash_node_5af7) -> *mut __hash_node_5af7 { __p }

#[inline]
pub unsafe fn __to_address_a37a(__p: *mut __hash_node_2387) -> *mut __hash_node_2387 { __p }

#[inline]
pub unsafe fn __to_address_f0f4(__p: *mut __hash_node_c5af) -> *mut __hash_node_c5af { __p }

#[inline]
pub unsafe fn __to_address_6eb3(__p: *mut __hash_node_9a30) -> *mut __hash_node_9a30 { __p }

#[inline]
pub unsafe fn __to_address_0f6f(__p: *mut __hash_node_65cb) -> *mut __hash_node_65cb { __p }

#[inline]
pub unsafe fn __to_address_ee02(__p: *mut __hash_node_911d) -> *mut __hash_node_911d { __p }

#[inline]
pub unsafe fn __to_address_65e4(__p: *mut __hash_node_4b0f) -> *mut __hash_node_4b0f { __p }

#[inline]
pub unsafe fn __to_address_825d(__p: *mut __hash_node_af08) -> *mut __hash_node_af08 { __p }

#[inline]
pub unsafe fn __to_address_26cc(__p: *mut __hash_node_1443) -> *mut __hash_node_1443 { __p }

#[inline]
pub unsafe fn __to_address_ffce(__p: *mut __hash_node_f2e5) -> *mut __hash_node_f2e5 { __p }

#[inline]
pub unsafe fn __to_address_6416(__p: *mut __hash_node_67c9) -> *mut __hash_node_67c9 { __p }

#[inline]
pub unsafe fn __to_address_9206(__p: *mut __hash_node_9117) -> *mut __hash_node_9117 { __p }

#[inline]
pub unsafe fn __to_address_ea44(__p: *mut __hash_node_7c43) -> *mut __hash_node_7c43 { __p }

#[inline]
pub unsafe fn __to_address_d195(__p: *mut __hash_node_4a94) -> *mut __hash_node_4a94 { __p }

#[inline]
pub unsafe fn __to_address_d2df(__p: *mut __hash_node_f523) -> *mut __hash_node_f523 { __p }

#[inline]
pub unsafe fn __to_address_58fd(__p: *mut __hash_node_51ec) -> *mut __hash_node_51ec { __p }

#[inline]
pub unsafe fn __to_address_8009(__p: *mut __hash_node_29fa) -> *mut __hash_node_29fa { __p }

#[inline]
pub unsafe fn __to_address_fa32(__p: *mut __hash_node_ab28) -> *mut __hash_node_ab28 { __p }

#[inline]
pub unsafe fn __to_address___hash_node_String16_void_ptr(
    __p: *mut __hash_node_String16_void_ptr,
) -> *mut __hash_node_String16_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_a3c6(__p: *mut *mut __hash_node_base_3f41) -> *mut *mut __hash_node_base_3f41 { __p }

#[inline]
pub unsafe fn __to_address_6cda(__p: *mut *mut __hash_node_base_e0f6) -> *mut *mut __hash_node_base_e0f6 { __p }

#[inline]
pub unsafe fn __to_address_9d36(__p: *mut *mut __hash_node_base_c997) -> *mut *mut __hash_node_base_c997 { __p }

#[inline]
pub unsafe fn __to_address_563d(__p: *mut *mut __hash_node_base_1d6a) -> *mut *mut __hash_node_base_1d6a { __p }

#[inline]
pub unsafe fn __to_address_cc24(__p: *mut *mut __hash_node_base_949c) -> *mut *mut __hash_node_base_949c { __p }

#[inline]
pub unsafe fn __to_address_cc11(__p: *mut *mut __hash_node_base_86ab) -> *mut *mut __hash_node_base_86ab { __p }

#[inline]
pub unsafe fn __to_address_cb84(__p: *mut *mut __hash_node_base_ab82) -> *mut *mut __hash_node_base_ab82 { __p }

#[inline]
pub unsafe fn __to_address_ea24(
    __p: *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_99c1(
    __p: *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_0a1d(__p: *mut *mut __hash_node_base_3e5e) -> *mut *mut __hash_node_base_3e5e { __p }

#[inline]
pub unsafe fn __to_address_b18f(__p: *mut *mut __hash_node_base_3e37) -> *mut *mut __hash_node_base_3e37 { __p }

#[inline]
pub unsafe fn __to_address_2c42(__p: *mut *mut __hash_node_base_2aa0) -> *mut *mut __hash_node_base_2aa0 { __p }

#[inline]
pub unsafe fn __to_address_d939(__p: *mut *mut __hash_node_base_1402) -> *mut *mut __hash_node_base_1402 { __p }

#[inline]
pub unsafe fn __to_address_f930(__p: *mut *mut __hash_node_base_72bd) -> *mut *mut __hash_node_base_72bd { __p }

#[inline]
pub unsafe fn __to_address_2623(__p: *mut *mut __hash_node_base_afbc) -> *mut *mut __hash_node_base_afbc { __p }

#[inline]
pub unsafe fn __to_address_a06b(__p: *mut *mut __hash_node_base_736b) -> *mut *mut __hash_node_base_736b { __p }

#[inline]
pub unsafe fn __to_address_972b(__p: *mut *mut __hash_node_base_9321) -> *mut *mut __hash_node_base_9321 { __p }

#[inline]
pub unsafe fn __to_address_7e96(__p: *mut *mut __hash_node_base_621a) -> *mut *mut __hash_node_base_621a { __p }

#[inline]
pub unsafe fn __to_address_2ce6(__p: *mut *mut __hash_node_base_4a4c) -> *mut *mut __hash_node_base_4a4c { __p }

#[inline]
pub unsafe fn __to_address_fedf(__p: *mut *mut __hash_node_base_00db) -> *mut *mut __hash_node_base_00db { __p }

#[inline]
pub unsafe fn __to_address_04ba(__p: *mut *mut __hash_node_base_274b) -> *mut *mut __hash_node_base_274b { __p }

#[inline]
pub unsafe fn __to_address_d1a3(__p: *mut *mut __hash_node_base_2d7e) -> *mut *mut __hash_node_base_2d7e { __p }

#[inline]
pub unsafe fn __to_address_431d(__p: *mut *mut __hash_node_base_347d) -> *mut *mut __hash_node_base_347d { __p }

#[inline]
pub unsafe fn __to_address_d911(__p: *mut *mut __hash_node_base_ce3c) -> *mut *mut __hash_node_base_ce3c { __p }

#[inline]
pub unsafe fn __to_address_012c(__p: *mut *mut __hash_node_base_39ca) -> *mut *mut __hash_node_base_39ca { __p }

#[inline]
pub unsafe fn __to_address_fd38(__p: *mut *mut __hash_node_base_d7aa) -> *mut *mut __hash_node_base_d7aa { __p }

#[inline]
pub unsafe fn __to_address_8a48(__p: *mut *mut __hash_node_base_49ad) -> *mut *mut __hash_node_base_49ad { __p }

#[inline]
pub unsafe fn __to_address_4004(__p: *mut *mut __hash_node_base_1f8b) -> *mut *mut __hash_node_base_1f8b { __p }

#[inline]
pub unsafe fn __to_address_acc4(__p: *mut *mut __hash_node_base_c2fb) -> *mut *mut __hash_node_base_c2fb { __p }

#[inline]
pub unsafe fn __to_address_e423(__p: *mut *mut __hash_node_base_8a6b) -> *mut *mut __hash_node_base_8a6b { __p }

#[inline]
pub unsafe fn __to_address_b289(__p: *mut *mut __hash_node_base_4466) -> *mut *mut __hash_node_base_4466 { __p }

#[inline]
pub unsafe fn __to_address_d383(__p: *mut *mut __hash_node_base_576a) -> *mut *mut __hash_node_base_576a { __p }

#[inline]
pub unsafe fn __to_address_1094(__p: *mut *mut __hash_node_base_edbe) -> *mut *mut __hash_node_base_edbe { __p }

#[inline]
pub unsafe fn __to_address_9747(__p: *mut *mut __hash_node_base_3395) -> *mut *mut __hash_node_base_3395 { __p }

#[inline]
pub unsafe fn __to_address_a67c(__p: *mut *mut __hash_node_base_e8f9) -> *mut *mut __hash_node_base_e8f9 { __p }

#[inline]
pub unsafe fn __to_address_bc23(__p: *mut *mut __hash_node_base_4b55) -> *mut *mut __hash_node_base_4b55 { __p }

#[inline]
pub unsafe fn __to_address_2325(__p: *mut *mut __hash_node_base_8ca3) -> *mut *mut __hash_node_base_8ca3 { __p }

#[inline]
pub unsafe fn __to_address_6fb3(__p: *mut *mut __hash_node_base_197b) -> *mut *mut __hash_node_base_197b { __p }

#[inline]
pub unsafe fn __to_address_d1e2(__p: *mut *mut __hash_node_base_8610) -> *mut *mut __hash_node_base_8610 { __p }

#[inline]
pub unsafe fn __to_address_0e2b(__p: *mut *mut __hash_node_base_7ca1) -> *mut *mut __hash_node_base_7ca1 { __p }

#[inline]
pub unsafe fn __to_address_fd6b(__p: *mut *mut __hash_node_base_a64b) -> *mut *mut __hash_node_base_a64b { __p }

#[inline]
pub unsafe fn __to_address_a270(__p: *mut *mut __hash_node_base_d668) -> *mut *mut __hash_node_base_d668 { __p }

#[inline]
pub unsafe fn __to_address_f270(__p: *mut *mut __hash_node_base_8480) -> *mut *mut __hash_node_base_8480 { __p }

#[inline]
pub unsafe fn __to_address_d351(__p: *mut *mut __hash_node_base_b968) -> *mut *mut __hash_node_base_b968 { __p }

#[inline]
pub unsafe fn __to_address_114c(__p: *mut *mut __hash_node_base_c47a) -> *mut *mut __hash_node_base_c47a { __p }

#[inline]
pub unsafe fn __to_address_32f4(__p: *mut *mut __hash_node_base_90ec) -> *mut *mut __hash_node_base_90ec { __p }

#[inline]
pub unsafe fn __to_address_f761(__p: *mut *mut __hash_node_base_4850) -> *mut *mut __hash_node_base_4850 { __p }

#[inline]
pub unsafe fn __to_address_8135(__p: *mut *mut __hash_node_base_7ba7) -> *mut *mut __hash_node_base_7ba7 { __p }

#[inline]
pub unsafe fn __to_address_fc3a(__p: *mut *mut __hash_node_base_240e) -> *mut *mut __hash_node_base_240e { __p }

#[inline]
pub unsafe fn __to_address_9555(__p: *mut *mut __hash_node_base_972f) -> *mut *mut __hash_node_base_972f { __p }

#[inline]
pub unsafe fn __to_address_abf8(__p: *mut *mut __hash_node_base_4707) -> *mut *mut __hash_node_base_4707 { __p }

#[inline]
pub unsafe fn __to_address_2766(__p: *mut *mut __hash_node_base_343e) -> *mut *mut __hash_node_base_343e { __p }

#[inline]
pub unsafe fn __to_address_2af7(__p: *mut *mut __hash_node_base_c8a3) -> *mut *mut __hash_node_base_c8a3 { __p }

#[inline]
pub unsafe fn __to_address_8d4a(__p: *mut *mut __hash_node_base_e959) -> *mut *mut __hash_node_base_e959 { __p }

#[inline]
pub unsafe fn __to_address_f6c9(__p: *mut *mut __hash_node_base_d268) -> *mut *mut __hash_node_base_d268 { __p }

#[inline]
pub unsafe fn __to_address_9e25(__p: *mut *mut __hash_node_base_d69b) -> *mut *mut __hash_node_base_d69b { __p }

#[inline]
pub unsafe fn __to_address_187d(__p: *mut *mut __hash_node_base_b990) -> *mut *mut __hash_node_base_b990 { __p }

#[inline]
pub unsafe fn __to_address_72d3(__p: *mut *mut __hash_node_base_7968) -> *mut *mut __hash_node_base_7968 { __p }

#[inline]
pub unsafe fn __to_address_4406(__p: *mut *mut __hash_node_base_3cb5) -> *mut *mut __hash_node_base_3cb5 { __p }

#[inline]
pub unsafe fn __to_address_fd22(__p: *mut *mut __hash_node_base_fafc) -> *mut *mut __hash_node_base_fafc { __p }

#[inline]
pub unsafe fn __to_address_d37a(__p: *mut *mut __hash_node_base_075a) -> *mut *mut __hash_node_base_075a { __p }

#[inline]
pub unsafe fn __to_address_e74e(__p: *mut *mut __hash_node_base_0a34) -> *mut *mut __hash_node_base_0a34 { __p }

#[inline]
pub unsafe fn __to_address_4798(__p: *mut *mut __hash_node_base_ecac) -> *mut *mut __hash_node_base_ecac { __p }

#[inline]
pub unsafe fn __to_address_09ef(__p: *mut *mut __hash_node_base_83ab) -> *mut *mut __hash_node_base_83ab { __p }

#[inline]
pub unsafe fn __to_address_0ffb(__p: *mut *mut __hash_node_base_8948) -> *mut *mut __hash_node_base_8948 { __p }

#[inline]
pub unsafe fn __to_address_5571(__p: *mut *mut __hash_node_base_c8c2) -> *mut *mut __hash_node_base_c8c2 { __p }

#[inline]
pub unsafe fn __to_address_d0d6(__p: *mut *mut __hash_node_base_3bbe) -> *mut *mut __hash_node_base_3bbe { __p }

#[inline]
pub unsafe fn __to_address_fdd3(__p: *mut *mut __hash_node_base_fc49) -> *mut *mut __hash_node_base_fc49 { __p }

#[inline]
pub unsafe fn __to_address_19af(__p: *mut *mut __hash_node_base_9739) -> *mut *mut __hash_node_base_9739 { __p }

#[inline]
pub unsafe fn __to_address_5359(__p: *mut *mut __hash_node_base_32de) -> *mut *mut __hash_node_base_32de { __p }

#[inline]
pub unsafe fn __to_address_c2e1(__p: *mut *mut __hash_node_base_920d) -> *mut *mut __hash_node_base_920d { __p }

#[inline]
pub unsafe fn __to_address_cc61(__p: *mut *mut __hash_node_base_48e7) -> *mut *mut __hash_node_base_48e7 { __p }

#[inline]
pub unsafe fn __to_address_d5d7(__p: *mut *mut __hash_node_base_d7d3) -> *mut *mut __hash_node_base_d7d3 { __p }

#[inline]
pub unsafe fn __to_address_3781(__p: *mut *mut __hash_node_base_1586) -> *mut *mut __hash_node_base_1586 { __p }

#[inline]
pub unsafe fn __to_address_40f3(__p: *mut *mut __hash_node_base_6f96) -> *mut *mut __hash_node_base_6f96 { __p }

#[inline]
pub unsafe fn __to_address_4c49(__p: *mut *mut __hash_node_base_0370) -> *mut *mut __hash_node_base_0370 { __p }

#[inline]
pub unsafe fn __to_address_da21(__p: *mut *mut __hash_node_base_bd74) -> *mut *mut __hash_node_base_bd74 { __p }

#[inline]
pub unsafe fn __to_address_e067(__p: *mut *mut __hash_node_base_5e1b) -> *mut *mut __hash_node_base_5e1b { __p }

#[inline]
pub unsafe fn __to_address_35bf(__p: *mut *mut __hash_node_base_4bd9) -> *mut *mut __hash_node_base_4bd9 { __p }

#[inline]
pub unsafe fn __to_address_5338(__p: *mut *mut __hash_node_base_e528) -> *mut *mut __hash_node_base_e528 { __p }

#[inline]
pub unsafe fn __to_address_84ad(__p: *mut *mut __hash_node_base_8385) -> *mut *mut __hash_node_base_8385 { __p }

#[inline]
pub unsafe fn __to_address_c92b(__p: *mut *mut __hash_node_base_7b51) -> *mut *mut __hash_node_base_7b51 { __p }

#[inline]
pub unsafe fn __to_address_6314(__p: *mut *mut __hash_node_base_c782) -> *mut *mut __hash_node_base_c782 { __p }

#[inline]
pub unsafe fn __to_address_8ef6(__p: *mut *mut __hash_node_base_0df2) -> *mut *mut __hash_node_base_0df2 { __p }

#[inline]
pub unsafe fn __to_address_7c2e(__p: *mut *mut __hash_node_base_b21d) -> *mut *mut __hash_node_base_b21d { __p }

#[inline]
pub unsafe fn __to_address_33cb(__p: *mut *mut __hash_node_base_3f67) -> *mut *mut __hash_node_base_3f67 { __p }

#[inline]
pub unsafe fn __to_address_11fb(__p: *mut *mut __hash_node_base_a917) -> *mut *mut __hash_node_base_a917 { __p }

#[inline]
pub unsafe fn __to_address_52d8(__p: *mut *mut __hash_node_base_1928) -> *mut *mut __hash_node_base_1928 { __p }

#[inline]
pub unsafe fn __to_address_ee09(__p: *mut *mut __hash_node_base_566a) -> *mut *mut __hash_node_base_566a { __p }

#[inline]
pub unsafe fn __to_address_1e03(__p: *mut *mut __hash_node_base_187c) -> *mut *mut __hash_node_base_187c { __p }

#[inline]
pub unsafe fn __to_address_96f2(__p: *mut *mut __hash_node_base_cd1f) -> *mut *mut __hash_node_base_cd1f { __p }

#[inline]
pub unsafe fn __to_address_a2bf(__p: *mut *mut __hash_node_base_e199) -> *mut *mut __hash_node_base_e199 { __p }

#[inline]
pub unsafe fn __to_address_24f9(__p: *mut *mut __hash_node_base_9d25) -> *mut *mut __hash_node_base_9d25 { __p }

#[inline]
pub unsafe fn __to_address_8a21(__p: *mut *mut __hash_node_base_575d) -> *mut *mut __hash_node_base_575d { __p }

#[inline]
pub unsafe fn __to_address_f1b2(__p: *mut *mut __hash_node_base_7c32) -> *mut *mut __hash_node_base_7c32 { __p }

#[inline]
pub unsafe fn __to_address_9141(__p: *mut *mut __hash_node_base_a8e8) -> *mut *mut __hash_node_base_a8e8 { __p }

#[inline]
pub unsafe fn __to_address_28a6(__p: *mut *mut __hash_node_base_fade) -> *mut *mut __hash_node_base_fade { __p }

#[inline]
pub unsafe fn __to_address_8fab(__p: *mut *mut __hash_node_base_a3bc) -> *mut *mut __hash_node_base_a3bc { __p }

#[inline]
pub unsafe fn __to_address_389b(__p: *mut *mut __hash_node_base_4fd1) -> *mut *mut __hash_node_base_4fd1 { __p }

#[inline]
pub unsafe fn __to_address_3224(__p: *mut *mut __hash_node_base_9e93) -> *mut *mut __hash_node_base_9e93 { __p }

#[inline]
pub unsafe fn __to_address_ffd7(__p: *mut *mut __hash_node_base_e1ce) -> *mut *mut __hash_node_base_e1ce { __p }

#[inline]
pub unsafe fn __to_address_4cca(__p: *mut *mut __hash_node_base_8a54) -> *mut *mut __hash_node_base_8a54 { __p }

#[inline]
pub unsafe fn __to_address_9ca3(__p: *mut *mut __hash_node_base_f02a) -> *mut *mut __hash_node_base_f02a { __p }

#[inline]
pub unsafe fn __to_address_45f1(__p: *mut *mut __hash_node_base_ef42) -> *mut *mut __hash_node_base_ef42 { __p }

#[inline]
pub unsafe fn __to_address_d2d1(__p: *mut *mut __hash_node_base_b5af) -> *mut *mut __hash_node_base_b5af { __p }

#[inline]
pub unsafe fn __to_address_ee83(__p: *mut *mut __hash_node_base_812e) -> *mut *mut __hash_node_base_812e { __p }

#[inline]
pub unsafe fn __to_address_96f1(__p: *mut *mut __hash_node_base_c9f8) -> *mut *mut __hash_node_base_c9f8 { __p }

#[inline]
pub unsafe fn __to_address_3c7d(__p: *mut *mut __hash_node_base_751e) -> *mut *mut __hash_node_base_751e { __p }

#[inline]
pub unsafe fn __to_address_18db(__p: *mut *mut __hash_node_base_12ee) -> *mut *mut __hash_node_base_12ee { __p }

#[inline]
pub unsafe fn __to_address_128a(__p: *mut *mut __hash_node_base_9eba) -> *mut *mut __hash_node_base_9eba { __p }

#[inline]
pub unsafe fn __to_address_e03b(__p: *mut *mut __hash_node_base_d106) -> *mut *mut __hash_node_base_d106 { __p }

#[inline]
pub unsafe fn __to_address_87ca(__p: *mut *mut __hash_node_base_9697) -> *mut *mut __hash_node_base_9697 { __p }

#[inline]
pub unsafe fn __to_address_42d3(__p: *mut *mut __hash_node_base_ddde) -> *mut *mut __hash_node_base_ddde { __p }

#[inline]
pub unsafe fn __to_address_4973(__p: *mut *mut __hash_node_base_fdff) -> *mut *mut __hash_node_base_fdff { __p }

#[inline]
pub unsafe fn __to_address_0b74(__p: *mut *mut __hash_node_base_6e17) -> *mut *mut __hash_node_base_6e17 { __p }

#[inline]
pub unsafe fn __to_address_2c57(__p: *mut *mut __hash_node_base_1fcb) -> *mut *mut __hash_node_base_1fcb { __p }

#[inline]
pub unsafe fn __to_address_7a5c(__p: *mut *mut __hash_node_base_624e) -> *mut *mut __hash_node_base_624e { __p }

#[inline]
pub unsafe fn __to_address_f507(__p: *mut *mut __hash_node_base_4c23) -> *mut *mut __hash_node_base_4c23 { __p }

#[inline]
pub unsafe fn __to_address_5780(__p: *mut *mut __hash_node_base_23a4) -> *mut *mut __hash_node_base_23a4 { __p }

#[inline]
pub unsafe fn __to_address_4ba1(__p: *mut *mut __hash_node_base_6dec) -> *mut *mut __hash_node_base_6dec { __p }

#[inline]
pub unsafe fn __to_address_e612(__p: *mut *mut __hash_node_base_b91b) -> *mut *mut __hash_node_base_b91b { __p }

#[inline]
pub unsafe fn __to_address_d9f3(__p: *mut *mut __hash_node_base_216b) -> *mut *mut __hash_node_base_216b { __p }

#[inline]
pub unsafe fn __to_address_2d88(__p: *mut *mut __hash_node_base_d89f) -> *mut *mut __hash_node_base_d89f { __p }

#[inline]
pub unsafe fn __to_address_fc47(__p: *mut *mut __hash_node_base_11ab) -> *mut *mut __hash_node_base_11ab { __p }

#[inline]
pub unsafe fn __to_address_7719(__p: *mut *mut __hash_node_base_b8d3) -> *mut *mut __hash_node_base_b8d3 { __p }

#[inline]
pub unsafe fn __to_address_66d2(__p: *mut *mut __hash_node_base_8d79) -> *mut *mut __hash_node_base_8d79 { __p }

#[inline]
pub unsafe fn __to_address_056c(__p: *mut *mut __hash_node_base_bb67) -> *mut *mut __hash_node_base_bb67 { __p }

#[inline]
pub unsafe fn __to_address_5fff(__p: *mut *mut __hash_node_base_b089) -> *mut *mut __hash_node_base_b089 { __p }

#[inline]
pub unsafe fn __to_address_f093(
    __p: *mut *mut __Cr___hash_node_base_a514_5a514,
) -> *mut *mut __Cr___hash_node_base_a514_5a514 {
    __p
}

#[inline]
pub unsafe fn __to_address_9996(__p: *mut *mut __hash_node_base_ed8e) -> *mut *mut __hash_node_base_ed8e { __p }

#[inline]
pub unsafe fn __to_address_925d(__p: *mut *mut __hash_node_base_7111) -> *mut *mut __hash_node_base_7111 { __p }

#[inline]
pub unsafe fn __to_address_3284(__p: *mut *mut __hash_node_base_be2e) -> *mut *mut __hash_node_base_be2e { __p }

#[inline]
pub unsafe fn __to_address_f9c6(__p: *mut *mut __hash_node_base_d2f5) -> *mut *mut __hash_node_base_d2f5 { __p }

#[inline]
pub unsafe fn __to_address_1d6c(__p: *mut *mut __hash_node_base_215a) -> *mut *mut __hash_node_base_215a { __p }

#[inline]
pub unsafe fn __to_address_c877(__p: *mut *mut __hash_node_base_0443) -> *mut *mut __hash_node_base_0443 { __p }

#[inline]
pub unsafe fn __to_address_5165(__p: *mut *mut __hash_node_base_4fdb) -> *mut *mut __hash_node_base_4fdb { __p }

#[inline]
pub unsafe fn __to_address_d787(__p: *mut *mut __hash_node_base_eb0c) -> *mut *mut __hash_node_base_eb0c { __p }

#[inline]
pub unsafe fn __to_address_23de(__p: *mut *mut __hash_node_base_ad8e) -> *mut *mut __hash_node_base_ad8e { __p }

#[inline]
pub unsafe fn __to_address_201a(__p: *mut *mut __hash_node_base_6428) -> *mut *mut __hash_node_base_6428 { __p }

#[inline]
pub unsafe fn __to_address_8806(__p: *mut *mut __hash_node_base_5c7a) -> *mut *mut __hash_node_base_5c7a { __p }

#[inline]
pub unsafe fn __to_address_4126(__p: *mut *mut __hash_node_base_e612) -> *mut *mut __hash_node_base_e612 { __p }

#[inline]
pub unsafe fn __to_address_3637(__p: *mut *mut __hash_node_base_44e6) -> *mut *mut __hash_node_base_44e6 { __p }

#[inline]
pub unsafe fn __to_address_c3a5(__p: *mut *mut __hash_node_base_46a5) -> *mut *mut __hash_node_base_46a5 { __p }

#[inline]
pub unsafe fn __to_address_fb50(__p: *mut *mut __hash_node_base_e37f) -> *mut *mut __hash_node_base_e37f { __p }

#[inline]
pub unsafe fn __to_address_df49(__p: *mut *mut __hash_node_base_bc70) -> *mut *mut __hash_node_base_bc70 { __p }

#[inline]
pub unsafe fn __to_address_aa62(__p: *mut *mut __hash_node_base_a2c4) -> *mut *mut __hash_node_base_a2c4 { __p }

#[inline]
pub unsafe fn __to_address_a2f1(__p: *mut *mut __hash_node_base_279e) -> *mut *mut __hash_node_base_279e { __p }

#[inline]
pub unsafe fn __to_address_a261(__p: *mut *mut __hash_node_base_fb85) -> *mut *mut __hash_node_base_fb85 { __p }

#[inline]
pub unsafe fn __to_address_d60a(
    __p: *mut *mut __Cr___hash_node_base_a514_fa514,
) -> *mut *mut __Cr___hash_node_base_a514_fa514 {
    __p
}

#[inline]
pub unsafe fn __to_address_614e(__p: *mut *mut __hash_node_base_03cf) -> *mut *mut __hash_node_base_03cf { __p }

#[inline]
pub unsafe fn __to_address_ee26(__p: *mut *mut __hash_node_base_a809) -> *mut *mut __hash_node_base_a809 { __p }

#[inline]
pub unsafe fn __to_address_b87d(__p: *mut *mut __hash_node_base_de23) -> *mut *mut __hash_node_base_de23 { __p }

#[inline]
pub unsafe fn __to_address_f862(
    __p: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_0686(
    __p: *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_cfc7(__p: *mut *mut __hash_node_base_f4a0) -> *mut *mut __hash_node_base_f4a0 { __p }

#[inline]
pub unsafe fn __to_address_6a55(__p: *mut *mut __hash_node_base_b790) -> *mut *mut __hash_node_base_b790 { __p }

#[inline]
pub unsafe fn __to_address_a802(
    __p: *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_2ac2(__p: *mut *mut __hash_node_base_336e) -> *mut *mut __hash_node_base_336e { __p }

#[inline]
pub unsafe fn __to_address_5f44(__p: *mut *mut __hash_node_base_28e0) -> *mut *mut __hash_node_base_28e0 { __p }

#[inline]
pub unsafe fn __to_address_5015(__p: *mut *mut __hash_node_base_40d4) -> *mut *mut __hash_node_base_40d4 { __p }

#[inline]
pub unsafe fn __to_address_cda0(__p: *mut *mut __hash_node_base_1206) -> *mut *mut __hash_node_base_1206 { __p }

#[inline]
pub unsafe fn __to_address_b2b1(__p: *mut *mut __hash_node_base_bf86) -> *mut *mut __hash_node_base_bf86 { __p }

#[inline]
pub unsafe fn __to_address_d81c(__p: *mut *mut __hash_node_base_4a58) -> *mut *mut __hash_node_base_4a58 { __p }

#[inline]
pub unsafe fn __to_address_35fa(__p: *mut *mut __hash_node_base_222c) -> *mut *mut __hash_node_base_222c { __p }

#[inline]
pub unsafe fn __to_address_dcde(__p: *mut *mut __hash_node_base_f731) -> *mut *mut __hash_node_base_f731 { __p }

#[inline]
pub unsafe fn __to_address_4742(__p: *mut *mut __hash_node_base_4974) -> *mut *mut __hash_node_base_4974 { __p }

#[inline]
pub unsafe fn __to_address_355b(
    __p: *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_e281(__p: *mut *mut __hash_node_base_4107) -> *mut *mut __hash_node_base_4107 { __p }

#[inline]
pub unsafe fn __to_address_dc2c(__p: *mut *mut __hash_node_base_91b8) -> *mut *mut __hash_node_base_91b8 { __p }

#[inline]
pub unsafe fn __to_address_db2c(__p: *mut *mut __hash_node_base_50f7) -> *mut *mut __hash_node_base_50f7 { __p }

#[inline]
pub unsafe fn __to_address_df73(__p: *mut *mut __hash_node_base_ce89) -> *mut *mut __hash_node_base_ce89 { __p }

#[inline]
pub unsafe fn __to_address_dd6b(__p: *mut *mut __hash_node_base_c0bd) -> *mut *mut __hash_node_base_c0bd { __p }

#[inline]
pub unsafe fn __to_address_ea7c(__p: *mut *mut __hash_node_base_4589) -> *mut *mut __hash_node_base_4589 { __p }

#[inline]
pub unsafe fn __to_address_2367(__p: *mut *mut __hash_node_base_c07d) -> *mut *mut __hash_node_base_c07d { __p }

#[inline]
pub unsafe fn __to_address_da5f(__p: *mut *mut __hash_node_base_5dc5) -> *mut *mut __hash_node_base_5dc5 { __p }

#[inline]
pub unsafe fn __to_address_ff20(__p: *mut __map_const_iterator_c9b9) -> *mut __map_const_iterator_c9b9 { __p }

#[inline]
pub unsafe fn __to_address_6eac(__p: *mut __map_const_iterator_2e1c) -> *mut __map_const_iterator_2e1c { __p }

#[inline]
pub unsafe fn __to_address_e7d4(
    __p: *mut __shared_ptr_emplace_bool_allocator_bool,
) -> *mut __shared_ptr_emplace_bool_allocator_bool {
    __p
}

#[inline]
pub unsafe fn __to_address_f49c(__p: *mut __shared_ptr_emplace_dbc6) -> *mut __shared_ptr_emplace_dbc6 { __p }

#[inline]
pub unsafe fn __to_address_155c(__p: *mut __shared_ptr_emplace_d581) -> *mut __shared_ptr_emplace_d581 { __p }

#[inline]
pub unsafe fn __to_address_8f85(
    __p: *mut __shared_ptr_emplace_string_allocator_string,
) -> *mut __shared_ptr_emplace_string_allocator_string {
    __p
}

#[inline]
pub unsafe fn __to_address_a464(
    __p: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_675a(
    __p: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
    __p
}

#[inline]
pub unsafe fn __to_address_b069(
    __p: *mut __shared_ptr_emplace_vector_Chunk_26cb,
) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
    __p
}

#[inline]
pub unsafe fn __to_address_a529(
    __p: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
    __p
}

#[inline]
pub unsafe fn __to_address_8995(
    __p: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
    __p
}

#[inline]
pub unsafe fn __to_address_e87c(
    __p: *mut __shared_ptr_emplace_Global_Value_b758,
) -> *mut __shared_ptr_emplace_Global_Value_b758 {
    __p
}

#[inline]
pub unsafe fn __to_address_9884(
    __p: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
    __p
}

#[inline]
pub unsafe fn __to_address_a970(
    __p: *mut __shared_ptr_emplace_WasmStreaming_68c6,
) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
    __p
}

#[inline]
pub unsafe fn __to_address_c1de(__p: *mut __shared_ptr_emplace_19cc) -> *mut __shared_ptr_emplace_19cc { __p }

#[inline]
pub unsafe fn __to_address_995a(__p: *mut __shared_ptr_emplace_8159) -> *mut __shared_ptr_emplace_8159 { __p }

#[inline]
pub unsafe fn __to_address_40e6(__p: *mut __shared_ptr_emplace_c0e1) -> *mut __shared_ptr_emplace_c0e1 { __p }

#[inline]
pub unsafe fn __to_address_1538(__p: *mut __shared_ptr_emplace_35ca) -> *mut __shared_ptr_emplace_35ca { __p }

#[inline]
pub unsafe fn __to_address_edde(__p: *mut __shared_ptr_emplace_8f17) -> *mut __shared_ptr_emplace_8f17 { __p }

#[inline]
pub unsafe fn __to_address_3ea7(__p: *mut __shared_ptr_emplace_00d4) -> *mut __shared_ptr_emplace_00d4 { __p }

#[inline]
pub unsafe fn __to_address_2a89(
    __p: *mut __shared_ptr_emplace_Counters_allocator_Counters,
) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
    __p
}

#[inline]
pub unsafe fn __to_address_ebf5(__p: *mut __shared_ptr_emplace_05e3) -> *mut __shared_ptr_emplace_05e3 { __p }

#[inline]
pub unsafe fn __to_address_ce24(__p: *mut __shared_ptr_emplace_0df9) -> *mut __shared_ptr_emplace_0df9 { __p }

#[inline]
pub unsafe fn __to_address_85fa(__p: *mut __shared_ptr_emplace_52b4) -> *mut __shared_ptr_emplace_52b4 { __p }

#[inline]
pub unsafe fn __to_address_dcdb(__p: *mut __shared_ptr_emplace_3dd8) -> *mut __shared_ptr_emplace_3dd8 { __p }

#[inline]
pub unsafe fn __to_address_e5ce(
    __p: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    __p
}

#[inline]
pub unsafe fn __to_address_8097(
    __p: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
    __p
}

#[inline]
pub unsafe fn __to_address_ee12(__p: *mut __shared_ptr_emplace_3784) -> *mut __shared_ptr_emplace_3784 { __p }

#[inline]
pub unsafe fn __to_address_9ed0(
    __p: *mut __shared_ptr_emplace_SectionBuffer_f433,
) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
    __p
}

#[inline]
pub unsafe fn __to_address_33e4(
    __p: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    __p
}

#[inline]
pub unsafe fn __to_address_c15c(__p: *mut __shared_ptr_emplace_65ea) -> *mut __shared_ptr_emplace_65ea { __p }

#[inline]
pub unsafe fn __to_address_fa58(__p: *mut __shared_ptr_emplace_9d0a) -> *mut __shared_ptr_emplace_9d0a { __p }

#[inline]
pub unsafe fn __to_address_1111(__p: *mut __shared_ptr_emplace_ecb4) -> *mut __shared_ptr_emplace_ecb4 { __p }

#[inline]
pub unsafe fn __to_address_700f(
    __p: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
    __p
}

#[inline]
pub unsafe fn __to_address_b722(__p: *mut __shared_ptr_emplace_2614) -> *mut __shared_ptr_emplace_2614 { __p }

#[inline]
pub unsafe fn __to_address_98d6(
    __p: *mut __shared_ptr_emplace_InjectedScript_02af,
) -> *mut __shared_ptr_emplace_InjectedScript_02af {
    __p
}

#[inline]
pub unsafe fn __to_address_c6ed(
    __p: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    __p
}

#[inline]
pub unsafe fn __to_address_03b6(__p: *mut __shared_ptr_emplace_6989) -> *mut __shared_ptr_emplace_6989 { __p }

#[inline]
pub unsafe fn __to_address_7c26(
    __p: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
    __p
}

#[inline]
pub unsafe fn __to_address___state_i8_ptr(__p: *mut *mut __state_i8) -> *mut *mut __state_i8 { __p }

#[inline]
pub unsafe fn __to_address___state_i8(__p: *mut __state_i8) -> *mut __state_i8 { __p }

#[inline]
pub unsafe fn __to_address_atomic_bool(__p: *mut atomic_bool) -> *mut atomic_bool { __p }

#[inline]
pub unsafe fn __to_address_atomic_WellKnownImport(__p: *mut atomic_WellKnownImport) -> *mut atomic_WellKnownImport {
    __p
}

#[inline]
pub unsafe fn __to_address_csub_match(__p: *mut csub_match) -> *mut csub_match { __p }

#[inline]
pub unsafe fn __to_address_pair_i8_i8(__p: *mut pair_i8_i8) -> *mut pair_i8_i8 { __p }

#[inline]
pub unsafe fn __to_address_pair_const_i8_ptr_i32(__p: *mut pair_const_i8_ptr_i32) -> *mut pair_const_i8_ptr_i32 { __p }

#[inline]
pub unsafe fn __to_address_d3a0(
    __p: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_f35d(
    __p: *mut pair_const_void_ptr_const_void_ptr,
) -> *mut pair_const_void_ptr_const_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_i32_i32(__p: *mut pair_i32_i32) -> *mut pair_i32_i32 { __p }

#[inline]
pub unsafe fn __to_address_pair_i32_usize(__p: *mut pair_i32_usize) -> *mut pair_i32_usize { __p }

#[inline]
pub unsafe fn __to_address_pair_i32_Label_ptr(__p: *mut pair_i32_Label_ptr) -> *mut pair_i32_Label_ptr { __p }

#[inline]
pub unsafe fn __to_address_pair_i32_Node_ptr(__p: *mut pair_i32_Node_ptr) -> *mut pair_i32_Node_ptr { __p }

#[inline]
pub unsafe fn __to_address_pair_i32_ValueNode_ptr(__p: *mut pair_i32_ValueNode_ptr) -> *mut pair_i32_ValueNode_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_i32_String16(__p: *mut pair_i32_String16) -> *mut pair_i32_String16 { __p }

#[inline]
pub unsafe fn __to_address_pair_i32_V8StackTraceId_ptr(
    __p: *mut *mut pair_i32_V8StackTraceId,
) -> *mut *mut pair_i32_V8StackTraceId {
    __p
}

#[inline]
pub unsafe fn __to_address_226a(__p: *mut pair_9527) -> *mut pair_9527 { __p }

#[inline]
pub unsafe fn __to_address_5240(__p: *mut pair_shared_ptr_NativeModule_bool) -> *mut pair_shared_ptr_NativeModule_bool {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_span_const_u8_span_const_u8(
    __p: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_7d77(__p: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd { __p }

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9(
    __p: *mut __Cr_pair_span_const_u8_member_5423f,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d(
    __p: *mut __Cr_pair_span_const_u8_member_1a949,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e(
    __p: *mut __Cr_pair_span_const_u8_member_f376f,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376(
    __p: *mut __Cr_pair_span_const_u8_member_220ec,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb(
    __p: *mut __Cr_pair_span_const_u8_member_1bc98,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b(
    __p: *mut __Cr_pair_span_const_u8_member_022b3,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_f64(__p: *mut pair_string_f64) -> *mut pair_string_f64 { __p }

#[inline]
pub unsafe fn __to_address_pair_string_string(__p: *mut pair_string_string) -> *mut pair_string_string { __p }

#[inline]
pub unsafe fn __to_address_pair_u32_u8(__p: *mut pair_u32_u8) -> *mut pair_u32_u8 { __p }

#[inline]
pub unsafe fn __to_address_pair_u32_u32(__p: *mut pair_u32_u32) -> *mut pair_u32_u32 { __p }

#[inline]
pub unsafe fn __to_address_pair_u32_CallTargetVector(
    __p: *mut pair_u32_CallTargetVector,
) -> *mut pair_u32_CallTargetVector {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_7672b(
    __p: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
) -> *mut __Cr_pair_u32_UnresolvedForwardRef_55b09 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_e6d65(
    __p: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
) -> *mut __Cr_pair_u32_UnresolvedForwardRef_a616e {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_u32_WellKnownImport(
    __p: *mut pair_u32_WellKnownImport,
) -> *mut pair_u32_WellKnownImport {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd(
    __p: *mut __Cr_pair_fn_void_ptr_0232b,
) -> *mut __Cr_pair_fn_void_ptr_0232b {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_usize_const_i8_ptr(__p: *mut pair_usize_const_i8_ptr) -> *mut pair_usize_const_i8_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_usize_u32(__p: *mut pair_usize_u32) -> *mut pair_usize_u32 { __p }

#[inline]
pub unsafe fn __to_address_pair_usize_usize_ptr(__p: *mut *mut pair_usize_usize) -> *mut *mut pair_usize_usize { __p }

#[inline]
pub unsafe fn __to_address_pair_usize_usize(__p: *mut pair_usize_usize) -> *mut pair_usize_usize { __p }

#[inline]
pub unsafe fn __to_address_pair_usize_NormalPage_ptr(
    __p: *mut pair_usize_NormalPage_ptr,
) -> *mut pair_usize_NormalPage_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_Global_Context_const_i8_ptr(
    __p: *mut pair_Global_Context_const_i8_ptr,
) -> *mut pair_Global_Context_const_i8_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_JSDispatchHandle_u16(
    __p: *mut pair_JSDispatchHandle_u16,
) -> *mut pair_JSDispatchHandle_u16 {
    __p
}

#[inline]
pub unsafe fn __to_address_eb68(
    __p: *mut pair_Node_ptr_PendingPhantomCallback,
) -> *mut pair_Node_ptr_PendingPhantomCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_2b23(__p: *mut pair_41d9) -> *mut pair_41d9 { __p }

#[inline]
pub unsafe fn __to_address_pair_Handle_Object_Handle_Object(
    __p: *mut pair_Handle_Object_Handle_Object,
) -> *mut pair_Handle_Object_Handle_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_5a2a(__p: *mut pair_a11d) -> *mut pair_a11d { __p }

#[inline]
pub unsafe fn __to_address_03e4(__p: *mut pair_Handle_String__Handle_Object) -> *mut pair_Handle_String__Handle_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_InstanceType_MapRef(
    __p: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __p
}

#[inline]
pub unsafe fn __to_address_bb9e(__p: *mut pair_Literal_ptr_f5fa) -> *mut pair_Literal_ptr_f5fa { __p }

#[inline]
pub unsafe fn __to_address_dca7(__p: *mut pair_Literal_ptr_7e99) -> *mut pair_Literal_ptr_7e99 { __p }

#[inline]
pub unsafe fn __to_address_5f7c(
    __p: *mut pair_ParallelWorkItem_MutablePage_ptr,
) -> *mut pair_ParallelWorkItem_MutablePage_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_Tagged_String__i32_ptr(
    __p: *mut *mut pair_Tagged_String__i32,
) -> *mut *mut pair_Tagged_String__i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_Tagged_String__i32(__p: *mut pair_Tagged_String__i32) -> *mut pair_Tagged_String__i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_Variable_ptr_Variable_ptr(
    __p: *mut pair_Variable_ptr_Variable_ptr,
) -> *mut pair_Variable_ptr_Variable_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_VariableProxy_ptr_i32(
    __p: *mut pair_VariableProxy_ptr_i32,
) -> *mut pair_VariableProxy_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_ValueNode_ptr_InputLocation(
    __p: *mut pair_ValueNode_ptr_InputLocation,
) -> *mut pair_ValueNode_ptr_InputLocation {
    __p
}

#[inline]
pub unsafe fn __to_address_b1ba_pair_Nestability_unique_ptr_Task_ptr_ptr(
    __p: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_Nestability_unique_ptr_Task(
    __p: *mut pair_Nestability_unique_ptr_Task,
) -> *mut pair_Nestability_unique_ptr_Task {
    __p
}

#[inline]
pub unsafe fn __to_address_3615(__p: *mut pair_String16_5977) -> *mut pair_String16_5977 { __p }

#[inline]
pub unsafe fn __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(
    __p: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_fn_void_ptr_ptr(
    __p: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(
    __p: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(
    __p: *mut __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_Global_Value(__p: *mut shared_ptr_Global_Value) -> *mut shared_ptr_Global_Value {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(
    __p: *mut __Cr_shared_ptr_BackingStore_908c5,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_NativeModule(__p: *mut shared_ptr_NativeModule) -> *mut shared_ptr_NativeModule {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_SectionBuffer(
    __p: *mut shared_ptr_SectionBuffer,
) -> *mut shared_ptr_SectionBuffer {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_AsyncStackTrace(
    __p: *mut shared_ptr_AsyncStackTrace,
) -> *mut shared_ptr_AsyncStackTrace {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_StackFrame(__p: *mut shared_ptr_StackFrame) -> *mut shared_ptr_StackFrame { __p }

#[inline]
pub unsafe fn __to_address_shared_ptr_V8DebuggerScript(
    __p: *mut shared_ptr_V8DebuggerScript,
) -> *mut shared_ptr_V8DebuggerScript {
    __p
}

#[inline]
pub unsafe fn __to_address_span_const_i8(__p: *mut span_const_i8) -> *mut span_const_i8 { __p }

#[inline]
pub unsafe fn __to_address_ssub_match(__p: *mut ssub_match) -> *mut ssub_match { __p }

#[inline]
pub unsafe fn __to_address_string(__p: *mut string) -> *mut string { __p }

#[inline]
pub unsafe fn __to_address_string_view(__p: *mut string_view) -> *mut string_view { __p }

#[inline]
pub unsafe fn __to_address_thread(__p: *mut thread) -> *mut thread { __p }

#[inline]
pub unsafe fn __to_address_b60b(__p: *mut tuple_const_i8_ptr_601b) -> *mut tuple_const_i8_ptr_601b { __p }

#[inline]
pub unsafe fn __to_address_c41a(__p: *mut tuple_const_i8_ptr_0dbc) -> *mut tuple_const_i8_ptr_0dbc { __p }

#[inline]
pub unsafe fn __to_address_tuple_u32_u32_u32(__p: *mut tuple_u32_u32_u32) -> *mut tuple_u32_u32_u32 { __p }

#[inline]
pub unsafe fn __to_address_tuple_Flag_ptr_Flag_ptr(__p: *mut tuple_Flag_ptr_Flag_ptr) -> *mut tuple_Flag_ptr_Flag_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_d19d(
    __p: *mut tuple_Tagged_HeapObject_SlotType_usize,
) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_ValueNode_ptr_i32(__p: *mut tuple_ValueNode_ptr_i32) -> *mut tuple_ValueNode_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_i8_array(__p: *mut unique_ptr_i8_array) -> *mut unique_ptr_i8_array { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_CustomSpaceBase(
    __p: *mut unique_ptr_CustomSpaceBase,
) -> *mut unique_ptr_CustomSpaceBase {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_BaseSpace(__p: *mut unique_ptr_BaseSpace) -> *mut unique_ptr_BaseSpace { __p }

#[inline]
pub unsafe fn __to_address_0238(
    __p: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Node(__p: *mut unique_ptr_Node) -> *mut unique_ptr_Node { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_IdleTask_ptr(
    __p: *mut *mut unique_ptr_IdleTask,
) -> *mut *mut unique_ptr_IdleTask {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_IdleTask(__p: *mut unique_ptr_IdleTask) -> *mut unique_ptr_IdleTask { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Task_ptr(
    __p: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Task(__p: *mut __Cr_unique_ptr_Task_abff1) -> *mut __Cr_unique_ptr_Task_abff1 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ParallelItem(__p: *mut unique_ptr_ParallelItem) -> *mut unique_ptr_ParallelItem {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_TaskState(__p: *mut unique_ptr_TaskState) -> *mut unique_ptr_TaskState { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_CpuProfile(__p: *mut unique_ptr_CpuProfile) -> *mut unique_ptr_CpuProfile { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Evacuator(__p: *mut unique_ptr_Evacuator) -> *mut unique_ptr_Evacuator { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_HeapSnapshot(__p: *mut unique_ptr_HeapSnapshot) -> *mut unique_ptr_HeapSnapshot {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Scavenger(__p: *mut unique_ptr_Scavenger) -> *mut unique_ptr_Scavenger { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_BlockVector(__p: *mut unique_ptr_BlockVector) -> *mut unique_ptr_BlockVector {
    __p
}

#[inline]
pub unsafe fn __to_address_edd8(
    __p: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __p
}

#[inline]
pub unsafe fn __to_address_5c79(__p: *mut unique_ptr_TurbofanCompilationJob) -> *mut unique_ptr_TurbofanCompilationJob {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_UpdatingItem(__p: *mut unique_ptr_UpdatingItem) -> *mut unique_ptr_UpdatingItem {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_DelayedEventBase_ptr(
    __p: *mut *mut unique_ptr_DelayedEventBase,
) -> *mut *mut unique_ptr_DelayedEventBase {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_DelayedEventBase(
    __p: *mut unique_ptr_DelayedEventBase,
) -> *mut unique_ptr_DelayedEventBase {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_QueueImpl(__p: *mut unique_ptr_QueueImpl) -> *mut unique_ptr_QueueImpl { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_AsyncCompileJob(
    __p: *mut unique_ptr_AsyncCompileJob,
) -> *mut unique_ptr_AsyncCompileJob {
    __p
}

#[inline]
pub unsafe fn __to_address_276a(
    __p: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_StackMemory(__p: *mut unique_ptr_StackMemory) -> *mut unique_ptr_StackMemory {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_WasmCode(__p: *mut unique_ptr_WasmCode) -> *mut unique_ptr_WasmCode { __p }

#[inline]
pub unsafe fn __to_address_42dd(
    __p: *mut unique_ptr_WasmFunctionCoverageData,
) -> *mut unique_ptr_WasmFunctionCoverageData {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_WorkerThread(__p: *mut unique_ptr_WorkerThread) -> *mut unique_ptr_WorkerThread {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_TraceBufferChunk(
    __p: *mut unique_ptr_TraceBufferChunk,
) -> *mut unique_ptr_TraceBufferChunk {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_V8ConsoleMessage_ptr(
    __p: *mut *mut unique_ptr_V8ConsoleMessage,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_V8ConsoleMessage(
    __p: *mut unique_ptr_V8ConsoleMessage,
) -> *mut unique_ptr_V8ConsoleMessage {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_V8DebuggerScript(
    __p: *mut unique_ptr_V8DebuggerScript,
) -> *mut unique_ptr_V8DebuggerScript {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Inspectable(__p: *mut unique_ptr_Inspectable) -> *mut unique_ptr_Inspectable {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_e40bf(
    __p: *mut __Cr_unique_ptr_SearchMatch_25ae3,
) -> *mut __Cr_unique_ptr_SearchMatch_25ae3 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_BreakLocation(
    __p: *mut unique_ptr_BreakLocation,
) -> *mut unique_ptr_BreakLocation {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_b84ee(
    __p: *mut __Cr_unique_ptr_CallFrame_bd9ae,
) -> *mut __Cr_unique_ptr_CallFrame_bd9ae {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_DebugSymbols(__p: *mut unique_ptr_DebugSymbols) -> *mut unique_ptr_DebugSymbols {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Location(__p: *mut unique_ptr_Location) -> *mut unique_ptr_Location { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_LocationRange(
    __p: *mut unique_ptr_LocationRange,
) -> *mut unique_ptr_LocationRange {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ResolvedBreakpoint(
    __p: *mut unique_ptr_ResolvedBreakpoint,
) -> *mut unique_ptr_ResolvedBreakpoint {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Scope(__p: *mut unique_ptr_Scope) -> *mut unique_ptr_Scope { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_ScriptPosition(
    __p: *mut unique_ptr_ScriptPosition,
) -> *mut unique_ptr_ScriptPosition {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_c0f43(
    __p: *mut __Cr_unique_ptr_SearchMatch_f5056,
) -> *mut __Cr_unique_ptr_SearchMatch_f5056 {
    __p
}

#[inline]
pub unsafe fn __to_address_f6ae(__p: *mut unique_ptr_CollectGarbageCallback) -> *mut unique_ptr_CollectGarbageCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_fa90(
    __p: *mut unique_ptr_SamplingHeapProfileNode,
) -> *mut unique_ptr_SamplingHeapProfileNode {
    __p
}

#[inline]
pub unsafe fn __to_address_7a56(
    __p: *mut unique_ptr_SamplingHeapProfileSample,
) -> *mut unique_ptr_SamplingHeapProfileSample {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_CoverageRange(
    __p: *mut unique_ptr_CoverageRange,
) -> *mut unique_ptr_CoverageRange {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_FunctionCoverage(
    __p: *mut unique_ptr_FunctionCoverage,
) -> *mut unique_ptr_FunctionCoverage {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_PositionTickInfo(
    __p: *mut unique_ptr_PositionTickInfo,
) -> *mut unique_ptr_PositionTickInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ProfileNode(__p: *mut unique_ptr_ProfileNode) -> *mut unique_ptr_ProfileNode {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ScriptCoverage(
    __p: *mut unique_ptr_ScriptCoverage,
) -> *mut unique_ptr_ScriptCoverage {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_CallArgument(__p: *mut unique_ptr_CallArgument) -> *mut unique_ptr_CallArgument {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_960ad(
    __p: *mut __Cr_unique_ptr_CallFrame_2b440,
) -> *mut __Cr_unique_ptr_CallFrame_2b440 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_EntryPreview(__p: *mut unique_ptr_EntryPreview) -> *mut unique_ptr_EntryPreview {
    __p
}

#[inline]
pub unsafe fn __to_address_fb25(
    __p: *mut unique_ptr_InternalPropertyDescriptor,
) -> *mut unique_ptr_InternalPropertyDescriptor {
    __p
}

#[inline]
pub unsafe fn __to_address_9e61(
    __p: *mut unique_ptr_PrivatePropertyDescriptor,
) -> *mut unique_ptr_PrivatePropertyDescriptor {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_PropertyDescriptor(
    __p: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
) -> *mut __Cr_unique_ptr_PropertyDescriptor_dfb65 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_PropertyPreview(
    __p: *mut unique_ptr_PropertyPreview,
) -> *mut unique_ptr_PropertyPreview {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_RemoteObject(
    __p: *mut __Cr_unique_ptr_RemoteObject_46b3c,
) -> *mut __Cr_unique_ptr_RemoteObject_46b3c {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_c6f73(
    __p: *mut __Cr_unique_ptr_Domain_c2cac,
) -> *mut __Cr_unique_ptr_Domain_c2cac {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_a599b(
    __p: *mut __Cr_unique_ptr_Domain_886c1,
) -> *mut __Cr_unique_ptr_Domain_886c1 {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Value(__p: *mut unique_ptr_Value) -> *mut unique_ptr_Value { __p }

#[inline]
pub unsafe fn __to_address_33dd(__p: *mut unordered_map_9342) -> *mut unordered_map_9342 { __p }

#[inline]
pub unsafe fn __to_address_f272(__p: *mut variant_HistogramUpdate_4b84) -> *mut variant_HistogramUpdate_4b84 { __p }

#[inline]
pub unsafe fn __to_address_vector_u8(__p: *mut vector_u8) -> *mut vector_u8 { __p }

#[inline]
pub unsafe fn __to_address_vector_u16(__p: *mut __Cr_vector_u16_afb8d) -> *mut __Cr_vector_u16_afb8d { __p }

#[inline]
pub unsafe fn __to_address_vector_Part(__p: *mut vector_Part) -> *mut vector_Part { __p }

#[inline]
pub unsafe fn __to_address_vector_Node_ptr(__p: *mut __Cr_vector_Node_ptr_6063a) -> *mut __Cr_vector_Node_ptr_6063a {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_DeserializationUnit_ptr(
    __p: *mut *mut vector_DeserializationUnit,
) -> *mut *mut vector_DeserializationUnit {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_DeserializationUnit(
    __p: *mut vector_DeserializationUnit,
) -> *mut vector_DeserializationUnit {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_ValueType(__p: *mut vector_ValueType) -> *mut vector_ValueType { __p }

#[inline]
pub unsafe fn __to_address_weak_ptr_NativeModule(__p: *mut weak_ptr_NativeModule) -> *mut weak_ptr_NativeModule { __p }

#[inline]
pub unsafe fn __to_address_u8(__p: *mut u8) -> *mut u8 { __p }

#[inline]
pub unsafe fn __to_address_u32(__p: *mut u32) -> *mut u32 { __p }

#[inline]
pub unsafe fn __to_address_usize_ptr(__p: *mut *mut usize) -> *mut *mut usize { __p }

#[inline]
pub unsafe fn __Cr___to_address_u16_u16_ptr_141_82f08(__p: *mut u16) -> *mut u16 { __p }

#[inline]
pub unsafe fn __to_address_Allocation(__p: *mut AllocationProfile_Allocation) -> *mut AllocationProfile_Allocation {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(
    __p: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __p
}

#[inline]
pub unsafe fn __to_address_Sample(__p: *mut AllocationProfile_Sample) -> *mut AllocationProfile_Sample { __p }

#[inline]
pub unsafe fn __to_address_CompiledWasmModule(__p: *mut CompiledWasmModule) -> *mut CompiledWasmModule { __p }

#[inline]
pub unsafe fn __to_address_CpuProfileDeoptFrame(__p: *mut CpuProfileDeoptFrame) -> *mut CpuProfileDeoptFrame { __p }

#[inline]
pub unsafe fn __to_address_CpuProfileDeoptInfo(__p: *mut CpuProfileDeoptInfo) -> *mut CpuProfileDeoptInfo { __p }

#[inline]
pub unsafe fn __to_address_LineTick(__p: *mut CpuProfileNode_LineTick) -> *mut CpuProfileNode_LineTick { __p }

#[inline]
pub unsafe fn __to_address_Global_ArrayBuffer(__p: *mut Global_ArrayBuffer) -> *mut Global_ArrayBuffer { __p }

#[inline]
pub unsafe fn __to_address_Global_Object(__p: *mut Global_Object) -> *mut Global_Object { __p }

#[inline]
pub unsafe fn __to_address_Global_String_(__p: *mut Global_String_) -> *mut Global_String_ { __p }

#[inline]
pub unsafe fn __to_address_Global_Script(__p: *mut v8_Global_Script_12db9) -> *mut v8_Global_Script_12db9 { __p }

#[inline]
pub unsafe fn __to_address_HeapStatsUpdate(__p: *mut HeapStatsUpdate) -> *mut HeapStatsUpdate { __p }

#[inline]
pub unsafe fn __to_address_UseCounterFeature(__p: *mut Isolate_UseCounterFeature) -> *mut Isolate_UseCounterFeature {
    __p
}

#[inline]
pub unsafe fn __to_address_line_info_t(__p: *mut JitCodeEvent_line_info_t) -> *mut JitCodeEvent_line_info_t { __p }

#[inline]
pub unsafe fn __to_address_Local_Value(__p: *mut Local_Value) -> *mut Local_Value { __p }

#[inline]
pub unsafe fn __to_address_MemoryRange(__p: *mut MemoryRange) -> *mut MemoryRange { __p }

#[inline]
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_92ffa(
    __p: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __p
}

#[inline]
pub unsafe fn __to_address_ScriptData(__p: *mut StackTrace_ScriptData) -> *mut StackTrace_ScriptData { __p }

#[inline]
pub unsafe fn __to_address_ScriptIdAndContext(
    __p: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    __p
}

#[inline]
pub unsafe fn __to_address_StartupData(__p: *mut StartupData) -> *mut StartupData { __p }

#[inline]
pub unsafe fn __to_address_AddressRegion(__p: *mut AddressRegion) -> *mut AddressRegion { __p }

#[inline]
pub unsafe fn __to_address_4a55(__p: *mut DiscriminatedUnion_f0d8) -> *mut DiscriminatedUnion_f0d8 { __p }

#[inline]
pub unsafe fn __to_address_SmallVector_OpIndex_2(__p: *mut SmallVector_OpIndex_2) -> *mut SmallVector_OpIndex_2 { __p }

#[inline]
pub unsafe fn __to_address_JSDispatchHandle(__p: *mut JSDispatchHandle) -> *mut JSDispatchHandle { __p }

#[inline]
pub unsafe fn __to_address_8051(
    __p: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    __p
}

#[inline]
pub unsafe fn __to_address_UniqueArray_i8(__p: *mut UniqueArray_i8) -> *mut UniqueArray_i8 { __p }

#[inline]
pub unsafe fn __to_address_Vector_const_i8(__p: *mut Vector_const_i8) -> *mut Vector_const_i8 { __p }

#[inline]
pub unsafe fn __to_address_Vector_const_u8(__p: *mut Vector_const_u8) -> *mut Vector_const_u8 { __p }

#[inline]
pub unsafe fn __to_address_Vector_InliningTree_ptr(__p: *mut Vector_InliningTree_ptr) -> *mut Vector_InliningTree_ptr {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_BreakLocation_BreakLocation_ptr_141_4bdaa(
    __p: *mut BreakLocation,
) -> *mut BreakLocation {
    __p
}

#[inline]
pub unsafe fn __to_address_DebugSymbols(__p: *mut WasmScript_DebugSymbols) -> *mut WasmScript_DebugSymbols { __p }

#[inline]
pub unsafe fn __to_address_ParallelItem_ptr(__p: *mut *mut ParallelItem) -> *mut *mut ParallelItem { __p }

#[inline]
pub unsafe fn __to_address_Part(__p: *mut Part) -> *mut Part { __p }

#[inline]
pub unsafe fn __to_address_PatternData(__p: *mut PatternData) -> *mut PatternData { __p }

#[inline]
pub unsafe fn __to_address_PatternItem(__p: *mut PatternItem) -> *mut PatternItem { __p }

#[inline]
pub unsafe fn __to_address_PatternMap(__p: *mut PatternMap) -> *mut PatternMap { __p }

#[inline]
pub unsafe fn __to_address_SharedFunctionInfoAndCount(
    __p: *mut SharedFunctionInfoAndCount,
) -> *mut SharedFunctionInfoAndCount {
    __p
}

#[inline]
pub unsafe fn __to_address_AllocationObserverCounter(
    __p: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __p
}

#[inline]
pub unsafe fn __to_address_AllocationTraceNode_ptr(
    __p: *mut *mut AllocationTraceNode,
) -> *mut *mut AllocationTraceNode {
    __p
}

#[inline]
pub unsafe fn __to_address_FunctionInfo_ptr(
    __p: *mut *mut AllocationTracker_FunctionInfo,
) -> *mut *mut AllocationTracker_FunctionInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_NewCompiledDataForCachedSfi(
    __p: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55(
    __p: *mut crate::src::debug::debug::BreakLocation,
) -> *mut crate::src::debug::debug::BreakLocation {
    __p
}

#[inline]
pub unsafe fn __to_address_Builtin(__p: *mut Builtin) -> *mut Builtin { __p }

#[inline]
pub unsafe fn __to_address_BuiltinDensitySlot(
    __p: *mut BuiltinsSorter_BuiltinDensitySlot,
) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_ea4e3(
    __p: *mut ChunkedStream_u8_Chunk,
) -> *mut ChunkedStream_u8_Chunk {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_24a73(
    __p: *mut ChunkedStream_u16_Chunk,
) -> *mut ChunkedStream_u16_Chunk {
    __p
}

#[inline]
pub unsafe fn __to_address_Cluster_ptr(__p: *mut *mut Cluster) -> *mut *mut Cluster { __p }

#[inline]
pub unsafe fn __to_address_CodeCommentEntry(__p: *mut CodeCommentEntry) -> *mut CodeCommentEntry { __p }

#[inline]
pub unsafe fn __to_address_CodeEntry_ptr(__p: *mut *mut CodeEntry) -> *mut *mut CodeEntry { __p }

#[inline]
pub unsafe fn __to_address_CodeEntryAndPosition(__p: *mut CodeEntryAndPosition) -> *mut CodeEntryAndPosition { __p }

#[inline]
pub unsafe fn __to_address_ContextWorklistPair(__p: *mut ContextWorklistPair) -> *mut ContextWorklistPair { __p }

#[inline]
pub unsafe fn __to_address_ContinuationRecord(__p: *mut ContinuationRecord) -> *mut ContinuationRecord { __p }

#[inline]
pub unsafe fn __to_address_CoverageBlock(__p: *mut CoverageBlock) -> *mut CoverageBlock { __p }

#[inline]
pub unsafe fn __to_address_CoverageFunction(__p: *mut CoverageFunction) -> *mut CoverageFunction { __p }

#[inline]
pub unsafe fn __to_address_CoverageScript(__p: *mut CoverageScript) -> *mut CoverageScript { __p }

#[inline]
pub unsafe fn __to_address_SampleInfo_ptr(__p: *mut *mut CpuProfile_SampleInfo) -> *mut *mut CpuProfile_SampleInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_ContextChainElement(
    __p: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
    __p
}

#[inline]
pub unsafe fn __to_address_DeferredFinalizationJobData(
    __p: *mut DeferredFinalizationJobData,
) -> *mut DeferredFinalizationJobData {
    __p
}

#[inline]
pub unsafe fn __to_address_DeoptimizationLiteral_ptr(
    __p: *mut *mut DeoptimizationLiteral,
) -> *mut *mut DeoptimizationLiteral {
    __p
}

#[inline]
pub unsafe fn __to_address_DeoptimizationLiteral(__p: *mut DeoptimizationLiteral) -> *mut DeoptimizationLiteral { __p }

#[inline]
pub unsafe fn __to_address_ValueToMaterialize(
    __p: *mut Deoptimizer_ValueToMaterialize,
) -> *mut Deoptimizer_ValueToMaterialize {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_658ca(
    __p: *mut Deserializer_Isolate_UnresolvedForwardRef,
) -> *mut Deserializer_Isolate_UnresolvedForwardRef {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_cc236(
    __p: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
) -> *mut Deserializer_LocalIsolate_UnresolvedForwardRef {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandle_InternalizedString(
    __p: *mut DirectHandle_InternalizedString,
) -> *mut DirectHandle_InternalizedString {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandle_Map(__p: *mut DirectHandle_Map) -> *mut DirectHandle_Map { __p }

#[inline]
pub unsafe fn __to_address_DirectHandle_Object(__p: *mut DirectHandle_Object) -> *mut DirectHandle_Object { __p }

#[inline]
pub unsafe fn __to_address_DirectHandle_String_(__p: *mut DirectHandle_String_) -> *mut DirectHandle_String_ { __p }

#[inline]
pub unsafe fn __to_address_8927(
    __p: *mut DirectHandleUnchecked_AccessorInfo,
) -> *mut DirectHandleUnchecked_AccessorInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_db7f(
    __p: *mut DirectHandleUnchecked_AccessorPair,
) -> *mut DirectHandleUnchecked_AccessorPair {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_BigInt(
    __p: *mut DirectHandleUnchecked_BigInt,
) -> *mut DirectHandleUnchecked_BigInt {
    __p
}

#[inline]
pub unsafe fn __to_address_36ee(
    __p: *mut DirectHandleUnchecked_ExposedTrustedObject,
) -> *mut DirectHandleUnchecked_ExposedTrustedObject {
    __p
}

#[inline]
pub unsafe fn __to_address_bfab(
    __p: *mut DirectHandleUnchecked_FeedbackCell,
) -> *mut DirectHandleUnchecked_FeedbackCell {
    __p
}

#[inline]
pub unsafe fn __to_address_de70(
    __p: *mut DirectHandleUnchecked_FeedbackVector,
) -> *mut DirectHandleUnchecked_FeedbackVector {
    __p
}

#[inline]
pub unsafe fn __to_address_a4a9(
    __p: *mut DirectHandleUnchecked_FunctionTemplateInfo,
) -> *mut DirectHandleUnchecked_FunctionTemplateInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_HeapObject(
    __p: *mut DirectHandleUnchecked_HeapObject,
) -> *mut DirectHandleUnchecked_HeapObject {
    __p
}

#[inline]
pub unsafe fn __to_address_713c(
    __p: *mut DirectHandleUnchecked_InstructionStream,
) -> *mut DirectHandleUnchecked_InstructionStream {
    __p
}

#[inline]
pub unsafe fn __to_address_4168(
    __p: *mut DirectHandleUnchecked_InterceptorInfo,
) -> *mut DirectHandleUnchecked_InterceptorInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_e059(
    __p: *mut DirectHandleUnchecked_InternalizedString,
) -> *mut DirectHandleUnchecked_InternalizedString {
    __p
}

#[inline]
pub unsafe fn __to_address_045b(
    __p: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_JSPromise(
    __p: *mut DirectHandleUnchecked_JSPromise,
) -> *mut DirectHandleUnchecked_JSPromise {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_JSReceiver(
    __p: *mut DirectHandleUnchecked_JSReceiver,
) -> *mut DirectHandleUnchecked_JSReceiver {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_Map(
    __p: *mut DirectHandleUnchecked_Map,
) -> *mut DirectHandleUnchecked_Map {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_Object(
    __p: *mut DirectHandleUnchecked_Object,
) -> *mut DirectHandleUnchecked_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_Script(
    __p: *mut DirectHandleUnchecked_Script,
) -> *mut DirectHandleUnchecked_Script {
    __p
}

#[inline]
pub unsafe fn __to_address_1e94(
    __p: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_String_(
    __p: *mut DirectHandleUnchecked_String_,
) -> *mut DirectHandleUnchecked_String_ {
    __p
}

#[inline]
pub unsafe fn __to_address_0f3c(
    __p: *mut DirectHandleUnchecked_WasmModuleObject,
) -> *mut DirectHandleUnchecked_WasmModuleObject {
    __p
}

#[inline]
pub unsafe fn __to_address_7822(
    __p: *mut DirectHandleUnchecked_WasmTagObject,
) -> *mut DirectHandleUnchecked_WasmTagObject {
    __p
}

#[inline]
pub unsafe fn __to_address_ElementsKind(__p: *mut ElementsKind) -> *mut ElementsKind { __p }

#[inline]
pub unsafe fn __to_address_BuiltinLookupEntry(
    __p: *mut EmbeddedData_BuiltinLookupEntry,
) -> *mut EmbeddedData_BuiltinLookupEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_LayoutDescription(
    __p: *mut EmbeddedData_LayoutDescription,
) -> *mut EmbeddedData_LayoutDescription {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Edge_Edge_ptr_141_fd950(
    __p: *mut EmbedderGraphImpl_Edge,
) -> *mut EmbedderGraphImpl_Edge {
    __p
}

#[inline]
pub unsafe fn __to_address_EntrySourceLocation(__p: *mut EntrySourceLocation) -> *mut EntrySourceLocation { __p }

#[inline]
pub unsafe fn __to_address_const_Expression_ptr(__p: *const *mut Expression) -> *const *mut Expression { __p }

#[inline]
pub unsafe fn __to_address_ExternalPointerSlot(__p: *mut ExternalPointerSlot) -> *mut ExternalPointerSlot { __p }

#[inline]
pub unsafe fn __to_address_f2be(
    __p: *mut FinalizeUnoptimizedCompilationData,
) -> *mut FinalizeUnoptimizedCompilationData {
    __p
}

#[inline]
pub unsafe fn __to_address_Flag_ptr(__p: *mut *mut Flag) -> *mut *mut Flag { __p }

#[inline]
pub unsafe fn __to_address_Flag(__p: *mut Flag) -> *mut Flag { __p }

#[inline]
pub unsafe fn __to_address_FrameSummary(__p: *mut FrameSummary) -> *mut FrameSummary { __p }

#[inline]
pub unsafe fn __to_address_FunctionLiteral_ptr(__p: *mut *mut FunctionLiteral) -> *mut *mut FunctionLiteral { __p }

#[inline]
pub unsafe fn __Cr___to_address_CallbackData_CallbackData_ptr_141_06675(
    __p: *mut GCCallbacks_CallbackData,
) -> *mut GCCallbacks_CallbackData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_CallbackData_CallbackData_ptr_141_72738(
    __p: *mut GCCallbacksInSafepoint_CallbackData,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    __p
}

#[inline]
pub unsafe fn __to_address_GCRootsProvider_ptr(__p: *mut *mut GCRootsProvider) -> *mut *mut GCRootsProvider { __p }

#[inline]
pub unsafe fn __Cr___to_address_Node_ptr_Node_ptr_ptr_141_f0b38(
    __p: *mut *mut GlobalHandles_Node,
) -> *mut *mut GlobalHandles_Node {
    __p
}

#[inline]
pub unsafe fn __to_address_PendingPhantomCallback(
    __p: *mut GlobalHandles_PendingPhantomCallback,
) -> *mut GlobalHandles_PendingPhantomCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_Handle_BytecodeArray(__p: *mut Handle_BytecodeArray) -> *mut Handle_BytecodeArray { __p }

#[inline]
pub unsafe fn __to_address_Handle_Code(__p: *mut Handle_Code) -> *mut Handle_Code { __p }

#[inline]
pub unsafe fn __to_address_Handle_HeapObject(__p: *mut Handle_HeapObject) -> *mut Handle_HeapObject { __p }

#[inline]
pub unsafe fn __to_address_Handle_JSFunction(__p: *mut Handle_JSFunction) -> *mut Handle_JSFunction { __p }

#[inline]
pub unsafe fn __to_address_Handle_JSObject(__p: *mut Handle_JSObject) -> *mut Handle_JSObject { __p }

#[inline]
pub unsafe fn __to_address_Handle_JSTypedArray(__p: *mut Handle_JSTypedArray) -> *mut Handle_JSTypedArray { __p }

#[inline]
pub unsafe fn __to_address_Handle_Map(__p: *mut Handle_Map) -> *mut Handle_Map { __p }

#[inline]
pub unsafe fn __to_address_a8d6(
    __p: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __p
}

#[inline]
pub unsafe fn __to_address_Handle_NativeContext(__p: *mut Handle_NativeContext) -> *mut Handle_NativeContext { __p }

#[inline]
pub unsafe fn __to_address_Handle_Object(__p: *mut Handle_Object) -> *mut Handle_Object { __p }

#[inline]
pub unsafe fn __to_address_Handle_PrototypeInfo(__p: *mut Handle_PrototypeInfo) -> *mut Handle_PrototypeInfo { __p }

#[inline]
pub unsafe fn __to_address_Handle_ScopeInfo(__p: *mut Handle_ScopeInfo) -> *mut Handle_ScopeInfo { __p }

#[inline]
pub unsafe fn __to_address_Handle_Script(__p: *mut Handle_Script) -> *mut Handle_Script { __p }

#[inline]
pub unsafe fn __to_address_Handle_SharedFunctionInfo(
    __p: *mut Handle_SharedFunctionInfo,
) -> *mut Handle_SharedFunctionInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_Handle_String_(__p: *mut Handle_String_) -> *mut Handle_String_ { __p }

#[inline]
pub unsafe fn __to_address_Handle_TrustedObject_ptr(
    __p: *mut *mut Handle_TrustedObject,
) -> *mut *mut Handle_TrustedObject {
    __p
}

#[inline]
pub unsafe fn __to_address_5b60(__p: *mut Handle_3ca6) -> *mut Handle_3ca6 { __p }

#[inline]
pub unsafe fn __to_address_HeapEntry_ptr(__p: *mut *mut HeapEntry) -> *mut *mut HeapEntry { __p }

#[inline]
pub unsafe fn __to_address_HeapGraphEdge_ptr(__p: *mut *mut HeapGraphEdge) -> *mut *mut HeapGraphEdge { __p }

#[inline]
pub unsafe fn __to_address_HeapObjectAllocationTracker_ptr(
    __p: *mut *mut HeapObjectAllocationTracker,
) -> *mut *mut HeapObjectAllocationTracker {
    __p
}

#[inline]
pub unsafe fn __to_address_EntryInfo(__p: *mut HeapObjectsMap_EntryInfo) -> *mut HeapObjectsMap_EntryInfo { __p }

#[inline]
pub unsafe fn __to_address_TimeInterval(__p: *mut HeapObjectsMap_TimeInterval) -> *mut HeapObjectsMap_TimeInterval {
    __p
}

#[inline]
pub unsafe fn __to_address_ICInfo(__p: *mut ICInfo) -> *mut ICInfo { __p }

#[inline]
pub unsafe fn __to_address_IsCompiledScope(__p: *mut IsCompiledScope) -> *mut IsCompiledScope { __p }

#[inline]
pub unsafe fn __to_address_Isolate_ptr(__p: *mut *mut Isolate) -> *mut *mut Isolate { __p }

#[inline]
pub unsafe fn __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_bab23(
    __p: *mut JsonParser_u8_JsonContinuation,
) -> *mut JsonParser_u8_JsonContinuation {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_5931c(
    __p: *mut JsonParser_u16_JsonContinuation,
) -> *mut JsonParser_u16_JsonContinuation {
    __p
}

#[inline]
pub unsafe fn __to_address_JumpInfo(__p: *mut JumpOptimizationInfo_JumpInfo) -> *mut JumpOptimizationInfo_JumpInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_JumpTableInfoEntry(__p: *mut JumpTableInfoEntry) -> *mut JumpTableInfoEntry { __p }

#[inline]
pub unsafe fn __to_address_Label_ptr(__p: *mut *mut Label) -> *mut *mut Label { __p }

#[inline]
pub unsafe fn __to_address_const_Label_ptr(__p: *const *mut Label) -> *const *mut Label { __p }

#[inline]
pub unsafe fn __to_address_LargePage_ptr(__p: *mut *mut LargePage) -> *mut *mut LargePage { __p }

#[inline]
pub unsafe fn __to_address_Job_ptr(__p: *mut *mut LazyCompileDispatcher_Job) -> *mut *mut LazyCompileDispatcher_Job {
    __p
}

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Array(__p: *mut LocalUnchecked_Array) -> *mut LocalUnchecked_Array { __p }

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Context(__p: *mut LocalUnchecked_Context) -> *mut LocalUnchecked_Context {
    __p
}

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Message(__p: *mut LocalUnchecked_Message) -> *mut LocalUnchecked_Message {
    __p
}

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Module(__p: *mut LocalUnchecked_Module) -> *mut LocalUnchecked_Module { __p }

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Name(__p: *mut LocalUnchecked_Name) -> *mut LocalUnchecked_Name { __p }

#[inline]
pub unsafe fn __to_address_LocalUnchecked_Value(__p: *mut LocalUnchecked_Value) -> *mut LocalUnchecked_Value { __p }

#[inline]
pub unsafe fn __to_address_LogEventListener_ptr(__p: *mut *mut LogEventListener) -> *mut *mut LogEventListener { __p }

#[inline]
pub unsafe fn __to_address_MachineRepresentation(__p: *mut MachineRepresentation) -> *mut MachineRepresentation { __p }

#[inline]
pub unsafe fn __to_address_MachineType(__p: *mut MachineType) -> *mut MachineType { __p }

#[inline]
pub unsafe fn __to_address_PooledVirtualMemory(
    __p: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __p
}

#[inline]
pub unsafe fn __to_address_MigrationObserver_ptr(__p: *mut *mut MigrationObserver) -> *mut *mut MigrationObserver {
    __p
}

#[inline]
pub unsafe fn __to_address_MutablePage_ptr(__p: *mut *mut MutablePage) -> *mut *mut MutablePage { __p }

#[inline]
pub unsafe fn __to_address_const_MutablePage_ptr(__p: *const *mut MutablePage) -> *const *mut MutablePage { __p }

#[inline]
pub unsafe fn __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(
    __p: *mut *mut crate::src::heap::normal_page::NormalPage,
) -> *mut *mut crate::src::heap::normal_page::NormalPage {
    __p
}

#[inline]
pub unsafe fn __to_address_NumberFormatSpan(__p: *mut NumberFormatSpan) -> *mut NumberFormatSpan { __p }

#[inline]
pub unsafe fn __to_address_const_ObjectLiteralProperty_ptr(
    __p: *const *mut ObjectLiteralProperty,
) -> *const *mut ObjectLiteralProperty {
    __p
}

#[inline]
pub unsafe fn __to_address_ObjectData(__p: *mut ObjectStats_ObjectData) -> *mut ObjectStats_ObjectData { __p }

#[inline]
pub unsafe fn __to_address_InlinedFunctionHolder(
    __p: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
) -> *mut OptimizedCompilationInfo_InlinedFunctionHolder {
    __p
}

#[inline]
pub unsafe fn __to_address_OptimizingCompileTaskState(
    __p: *mut OptimizingCompileTaskState,
) -> *mut OptimizingCompileTaskState {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Declaration_Declaration_ptr_141_79255(
    __p: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
) -> *mut ParserBase_Parser_DeclarationParsingResult_Declaration {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Declaration_Declaration_ptr_141_e7150(
    __p: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
) -> *mut ParserBase_PreParser_DeclarationParsingResult_Declaration {
    __p
}

#[inline]
pub unsafe fn __to_address_PerClientSafepointData(__p: *mut PerClientSafepointData) -> *mut PerClientSafepointData {
    __p
}

#[inline]
pub unsafe fn __to_address_PinnedObjectEntry(__p: *mut PinnedObjectEntry) -> *mut PinnedObjectEntry { __p }

#[inline]
pub unsafe fn __to_address_PooledPage(__p: *mut PooledPage) -> *mut PooledPage { __p }

#[inline]
pub unsafe fn __to_address_Position(__p: *mut Position) -> *mut Position { __p }

#[inline]
pub unsafe fn __to_address_PreparseDataBuilder_ptr(
    __p: *mut *mut PreparseDataBuilder,
) -> *mut *mut PreparseDataBuilder {
    __p
}

#[inline]
pub unsafe fn __to_address_const_PreparseDataBuilder_ptr(
    __p: *const *mut PreparseDataBuilder,
) -> *const *mut PreparseDataBuilder {
    __p
}

#[inline]
pub unsafe fn __to_address_PrivateMember(__p: *mut PrivateMember) -> *mut PrivateMember { __p }

#[inline]
pub unsafe fn __to_address_ProfileNode_ptr(__p: *mut *mut ProfileNode) -> *mut *mut ProfileNode { __p }

#[inline]
pub unsafe fn __to_address_PropertyDescriptor(__p: *mut PropertyDescriptor) -> *mut PropertyDescriptor { __p }

#[inline]
pub unsafe fn __to_address_ExternalPointerRegistryEntry(
    __p: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_TrustedPointerRegistryEntry(
    __p: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_ReadOnlyPage_ptr(__p: *mut *mut ReadOnlyPage) -> *mut *mut ReadOnlyPage { __p }

#[inline]
pub unsafe fn __to_address_const_ReadOnlyPage_ptr(__p: *const *mut ReadOnlyPage) -> *const *mut ReadOnlyPage { __p }

#[inline]
pub unsafe fn __to_address_CompressedEntry_ptr(
    __p: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_Scope_ptr(__p: *mut *mut Scope) -> *mut *mut Scope { __p }

#[inline]
pub unsafe fn __Cr___to_address_Segment_Segment_ptr_141_afd3b(
    __p: *mut SegmentedTable_f810_Segment,
) -> *mut SegmentedTable_f810_Segment {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Segment_Segment_ptr_141_df809(
    __p: *mut SegmentedTable_63dc_Segment,
) -> *mut SegmentedTable_63dc_Segment {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Segment_Segment_ptr_141_c4819(
    __p: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
) -> *mut SegmentedTable_JSDispatchEntry_536870912_Segment {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Segment_Segment_ptr_141_1ee5c(
    __p: *mut SegmentedTable_6649_Segment,
) -> *mut SegmentedTable_6649_Segment {
    __p
}

#[inline]
pub unsafe fn __to_address_Stream(
    __p: *mut SegmentsIterator_Segment_CompactionResult_Stream,
) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
    __p
}

#[inline]
pub unsafe fn __to_address_SerializeEmbedderFieldsCallback(
    __p: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializeEmbedderFieldsCallback {
    __p
}

#[inline]
pub unsafe fn __to_address_BackrefLocation(__p: *mut Serializer_BackrefLocation) -> *mut Serializer_BackrefLocation {
    __p
}

#[inline]
pub unsafe fn __to_address_SerializableContext(
    __p: *mut SnapshotCreatorImpl_SerializableContext,
) -> *mut SnapshotCreatorImpl_SerializableContext {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_b75e2(
    __p: *mut *mut SnapshotData,
) -> *mut *mut SnapshotData {
    __p
}

#[inline]
pub unsafe fn __to_address_SourcePositionInfo(__p: *mut SourcePositionInfo) -> *mut SourcePositionInfo { __p }

#[inline]
pub unsafe fn __to_address_SourcePositionTuple(
    __p: *mut SourcePositionTable_SourcePositionTuple,
) -> *mut SourcePositionTable_SourcePositionTuple {
    __p
}

#[inline]
pub unsafe fn __to_address_SourceScopeInfo(__p: *mut SourceScopeInfo) -> *mut SourceScopeInfo { __p }

#[inline]
pub unsafe fn __to_address_SourceScopeUse(__p: *mut SourceScopeUse) -> *mut SourceScopeUse { __p }

#[inline]
pub unsafe fn __to_address_const_Statement_ptr(__p: *const *mut Statement) -> *const *mut Statement { __p }

#[inline]
pub unsafe fn __to_address_ConcurrentMajorSweeper(
    __p: *mut Sweeper_ConcurrentMajorSweeper,
) -> *mut Sweeper_ConcurrentMajorSweeper {
    __p
}

#[inline]
pub unsafe fn __to_address_ConcurrentMinorSweeper(
    __p: *mut Sweeper_ConcurrentMinorSweeper,
) -> *mut Sweeper_ConcurrentMinorSweeper {
    __p
}

#[inline]
pub unsafe fn __to_address_Tagged_Context(__p: *mut Tagged_Context) -> *mut Tagged_Context { __p }

#[inline]
pub unsafe fn __to_address_Tagged_HeapObject(__p: *mut Tagged_HeapObject) -> *mut Tagged_HeapObject { __p }

#[inline]
pub unsafe fn __to_address_Tagged_NativeContext(__p: *mut Tagged_NativeContext) -> *mut Tagged_NativeContext { __p }

#[inline]
pub unsafe fn __to_address_Tagged_Object(__p: *mut Tagged_Object) -> *mut Tagged_Object { __p }

#[inline]
pub unsafe fn __to_address_Tagged_SharedFunctionInfo(
    __p: *mut Tagged_SharedFunctionInfo,
) -> *mut Tagged_SharedFunctionInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_Tagged_WeakArrayList(__p: *mut Tagged_WeakArrayList) -> *mut Tagged_WeakArrayList { __p }

#[inline]
pub unsafe fn __to_address_TaggedImpl_1_usize(__p: *mut TaggedImpl_1_usize) -> *mut TaggedImpl_1_usize { __p }

#[inline]
pub unsafe fn __to_address_TracedNodeBlock_ptr(__p: *mut *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock { __p }

#[inline]
pub unsafe fn __to_address_iterator(__p: *mut TranslatedFrame_iterator) -> *mut TranslatedFrame_iterator { __p }

#[inline]
pub unsafe fn __to_address_ObjectPosition(
    __p: *mut TranslatedState_ObjectPosition,
) -> *mut TranslatedState_ObjectPosition {
    __p
}

#[inline]
pub unsafe fn __to_address_TrustedPointerTableEntry_ptr(
    __p: *mut *mut TrustedPointerTableEntry,
) -> *mut *mut TrustedPointerTableEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_TurbofanCompilationJob_ptr_ptr(
    __p: *mut *mut *mut TurbofanCompilationJob,
) -> *mut *mut *mut TurbofanCompilationJob {
    __p
}

#[inline]
pub unsafe fn __to_address_TurbofanCompilationJob_ptr(
    __p: *mut *mut TurbofanCompilationJob,
) -> *mut *mut TurbofanCompilationJob {
    __p
}

#[inline]
pub unsafe fn __to_address_TypedSlot(__p: *mut TypedSlots_TypedSlot) -> *mut TypedSlots_TypedSlot { __p }

#[inline]
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_92395(
    __p: *mut Utf8ExternalStreamingStream_Chunk,
) -> *mut Utf8ExternalStreamingStream_Chunk {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7(__p: *mut *mut Variable) -> *mut *mut Variable {
    __p
}

#[inline]
pub unsafe fn __to_address_VirtualMemory(__p: *mut VirtualMemory) -> *mut VirtualMemory { __p }

#[inline]
pub unsafe fn __to_address_WasmCodePointer(__p: *mut WasmCodePointer) -> *mut WasmCodePointer { __p }

#[inline]
pub unsafe fn __to_address_WasmInliningPosition(__p: *mut WasmInliningPosition) -> *mut WasmInliningPosition { __p }

#[inline]
pub unsafe fn __to_address_MarkingItem(
    __p: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
    __p
}

#[inline]
pub unsafe fn __to_address_Zone_ptr(__p: *mut *mut Zone) -> *mut *mut Zone { __p }

#[inline]
pub unsafe fn __to_address_BaselineCompilerTask(__p: *mut BaselineCompilerTask) -> *mut BaselineCompilerTask { __p }

#[inline]
pub unsafe fn __to_address_BasicBlock_ptr_ptr(
    __p: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
) -> *mut *mut *mut crate::src::compiler::schedule::BasicBlock {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_ef8f3(
    __p: *mut *mut crate::src::compiler::schedule::BasicBlock,
) -> *mut *mut crate::src::compiler::schedule::BasicBlock {
    __p
}

#[inline]
pub unsafe fn __to_address_LoopStackEntry_ptr(
    __p: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_ExceptionHandler_ptr(
    __p: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __p
}

#[inline]
pub unsafe fn __to_address_IteratorsStates_ptr(
    __p: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __p
}

#[inline]
pub unsafe fn __to_address_CaseInfo(__p: *mut CaseInfo) -> *mut CaseInfo { __p }

#[inline]
pub unsafe fn __to_address_25a6(
    __p: *mut *mut CodeAssemblerExceptionHandlerLabel,
) -> *mut *mut CodeAssemblerExceptionHandlerLabel {
    __p
}

#[inline]
pub unsafe fn __to_address_DFSStackEntry_ptr(
    __p: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_DeoptimizationExit_ptr_ptr(
    __p: *mut *mut *mut DeoptimizationExit,
) -> *mut *mut *mut DeoptimizationExit {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Edge_Edge_ptr_141_b0d5f(__p: *mut Edge) -> *mut Edge { __p }

#[inline]
pub unsafe fn __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_6ab33(
    __p: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __p
}

#[inline]
pub unsafe fn __to_address_GraphDecorator_ptr(__p: *mut *mut GraphDecorator) -> *mut *mut GraphDecorator { __p }

#[inline]
pub unsafe fn __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_26254(
    __p: *mut *mut GraphReducer_NodeState,
) -> *mut *mut GraphReducer_NodeState {
    __p
}

#[inline]
pub unsafe fn __to_address_Instruction_ptr(
    __p: *mut *mut crate::src::compiler::backend::instruction::Instruction,
) -> *mut *mut crate::src::compiler::backend::instruction::Instruction {
    __p
}

#[inline]
pub unsafe fn __to_address_InstructionOperand(__p: *mut InstructionOperand) -> *mut InstructionOperand { __p }

#[inline]
pub unsafe fn __to_address_ScheduleGraphNode_ptr(
    __p: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __p
}

#[inline]
pub unsafe fn __to_address_LiveRange_ptr(__p: *mut *mut LiveRange) -> *mut *mut LiveRange { __p }

#[inline]
pub unsafe fn __to_address_LoopInfo(__p: *mut LoopInfo) -> *mut LoopInfo { __p }

#[inline]
pub unsafe fn __to_address_MapRef(__p: *mut MapRef) -> *mut MapRef { __p }

#[inline]
pub unsafe fn __to_address_MoveOperands_ptr(__p: *mut *mut MoveOperands) -> *mut *mut MoveOperands { __p }

#[inline]
pub unsafe fn __to_address_Node_ptr_ptr(__p: *mut *mut *mut Node) -> *mut *mut *mut Node { __p }

#[inline]
pub unsafe fn __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__p: *mut *mut Node) -> *mut *mut Node { __p }

#[inline]
pub unsafe fn __to_address_const_Node_ptr(__p: *const *mut Node) -> *const *mut Node { __p }

#[inline]
pub unsafe fn __to_address_ObjectData_ptr(__p: *mut *mut ObjectData) -> *mut *mut ObjectData { __p }

#[inline]
pub unsafe fn __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_1897c(
    __p: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __p
}

#[inline]
pub unsafe fn __to_address_RpoNumber_ptr(__p: *mut *mut RpoNumber) -> *mut *mut RpoNumber { __p }

#[inline]
pub unsafe fn __to_address_RpoNumber(__p: *mut RpoNumber) -> *mut RpoNumber { __p }

#[inline]
pub unsafe fn __to_address_SpillRange_ptr(__p: *mut *mut SpillRange) -> *mut *mut SpillRange { __p }

#[inline]
pub unsafe fn __to_address_TopLevelLiveRange_ptr(__p: *mut *mut TopLevelLiveRange) -> *mut *mut TopLevelLiveRange {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Type_Type_ptr_141_ab71a(__p: *mut Type) -> *mut Type { __p }

#[inline]
pub unsafe fn __to_address_UseInterval(__p: *mut UseInterval) -> *mut UseInterval { __p }

#[inline]
pub unsafe fn __to_address_UsePosition_ptr(__p: *mut *mut UsePosition) -> *mut *mut UsePosition { __p }

#[inline]
pub unsafe fn __to_address_const_UsePosition_ptr(__p: *const *mut UsePosition) -> *const *mut UsePosition { __p }

#[inline]
pub unsafe fn __to_address_StatsScope_ptr(__p: *mut *mut ZoneStats_StatsScope) -> *mut *mut ZoneStats_StatsScope { __p }

#[inline]
pub unsafe fn __to_address_Block_ptr(__p: *mut *mut Block) -> *mut *mut Block { __p }

#[inline]
pub unsafe fn __Cr___to_address_Block_Block_ptr_141_d9053(__p: *mut Block) -> *mut Block { __p }

#[inline]
pub unsafe fn __to_address_EffectHandler(__p: *mut EffectHandler) -> *mut EffectHandler { __p }

#[inline]
pub unsafe fn __to_address_Instr(__p: *mut FrameStateData_Instr) -> *mut FrameStateData_Instr { __p }

#[inline]
pub unsafe fn __to_address_GeneratorSplitEdge(
    __p: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
) -> *mut GraphBuildingNodeProcessor_GeneratorSplitEdge {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_575c2(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_ea4cd(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_19fe0(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    __p
}

#[inline]
pub unsafe fn __to_address_MaybeRegisterRepresentation(
    __p: *mut MaybeRegisterRepresentation,
) -> *mut MaybeRegisterRepresentation {
    __p
}

#[inline]
pub unsafe fn __to_address_OpIndex_ptr(__p: *mut *mut OpIndex) -> *mut *mut OpIndex { __p }

#[inline]
pub unsafe fn __to_address_OpIndex(__p: *mut OpIndex) -> *mut OpIndex { __p }

#[inline]
pub unsafe fn __to_address_RegisterRepresentation(__p: *mut RegisterRepresentation) -> *mut RegisterRepresentation {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_59d19(
    __p: *mut SnapshotTable_bool_LogEntry,
) -> *mut SnapshotTable_bool_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_62225(
    __p: *mut SnapshotTable_bool_Snapshot,
) -> *mut SnapshotTable_bool_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bcc5c(
    __p: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_828dd(
    __p: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_332df(
    __p: *mut SnapshotTable_const_ValueNode_ptr_Snapshot,
) -> *mut SnapshotTable_const_ValueNode_ptr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_228da(
    __p: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_e3793(
    __p: *mut SnapshotTable_MapMaskAndOr_LogEntry,
) -> *mut SnapshotTable_MapMaskAndOr_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_bd32c(
    __p: *mut SnapshotTable_MapMaskAndOr_Snapshot,
) -> *mut SnapshotTable_MapMaskAndOr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_75fc4(
    __p: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_d7676(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_e9639(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5305d(
    __p: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_90fa1(
    __p: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_882e8(
    __p: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) -> *mut SnapshotTable_OpIndex_VariableData_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5c9f2(
    __p: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_fd984(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_7ec4d(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_07b33(
    __p: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_ff9fd(
    __p: *mut SnapshotTable_8e6a_LogEntry,
) -> *mut SnapshotTable_8e6a_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_6f592(
    __p: *mut SnapshotTable_8e6a_Snapshot,
) -> *mut SnapshotTable_8e6a_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_48116(
    __p: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_411be(
    __p: *mut SnapshotTable_Type_LogEntry,
) -> *mut SnapshotTable_Type_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_f87e7(
    __p: *mut SnapshotTable_Type_Snapshot,
) -> *mut SnapshotTable_Type_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_84955(
    __p: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_75cb7(
    __p: *mut SnapshotTable_ValueNode_ptr_LogEntry,
) -> *mut SnapshotTable_ValueNode_ptr_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_7a29d(
    __p: *mut SnapshotTable_ValueNode_ptr_Snapshot,
) -> *mut SnapshotTable_ValueNode_ptr_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_d119d(
    __p: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_91060(
    __p: *mut FieldValuesTable_LogEntry,
) -> *mut FieldValuesTable_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_16b64(
    __p: *mut FieldValuesTable_Snapshot,
) -> *mut FieldValuesTable_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bd2e4(
    __p: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_23a6b(
    __p: *mut SnapshotTable_ValueType_LogEntry,
) -> *mut SnapshotTable_ValueType_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Snapshot_Snapshot_ptr_141_04913(
    __p: *mut SnapshotTable_ValueType_Snapshot,
) -> *mut SnapshotTable_ValueType_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_9d60c(
    __p: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __to_address_e542(
    __p: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_5ab7(
    __p: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_cf6c(
    __p: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_fc66(
    __p: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __p
}

#[inline]
pub unsafe fn __to_address_9222(
    __p: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __p
}

#[inline]
pub unsafe fn __to_address_0068(
    __p: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __p
}

#[inline]
pub unsafe fn __to_address_461a(__p: *mut *mut SnapshotTableEntry_9c35) -> *mut *mut SnapshotTableEntry_9c35 { __p }

#[inline]
pub unsafe fn __to_address_2236(
    __p: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_551c(
    __p: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_21e2(
    __p: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __p
}

#[inline]
pub unsafe fn __to_address_35bd(
    __p: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_Case(__p: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __p }

#[inline]
pub unsafe fn __Cr___to_address_Type_Type_ptr_141_4b5e6(
    __p: *mut crate::src::compiler::turboshaft::types::Type,
) -> *mut crate::src::compiler::turboshaft::types::Type {
    __p
}

#[inline]
pub unsafe fn __to_address_V_BigInt(__p: *mut V_BigInt) -> *mut V_BigInt { __p }

#[inline]
pub unsafe fn __to_address_V_Boolean(__p: *mut V_Boolean) -> *mut V_Boolean { __p }

#[inline]
pub unsafe fn __to_address_V_HeapObject(__p: *mut V_HeapObject) -> *mut V_HeapObject { __p }

#[inline]
pub unsafe fn __to_address_V_InternalizedString(__p: *mut V_InternalizedString) -> *mut V_InternalizedString { __p }

#[inline]
pub unsafe fn __to_address_V_Map(__p: *mut V_Map) -> *mut V_Map { __p }

#[inline]
pub unsafe fn __to_address_V_Object(__p: *mut V_Object) -> *mut V_Object { __p }

#[inline]
pub unsafe fn __to_address_V_Smi(__p: *mut V_Smi) -> *mut V_Smi { __p }

#[inline]
pub unsafe fn __to_address_V_String_(__p: *mut V_String_) -> *mut V_String_ { __p }

#[inline]
pub unsafe fn __to_address_a5a0(__p: *mut V_4d42) -> *mut V_4d42 { __p }

#[inline]
pub unsafe fn __to_address_V_Union_HeapNumber_Undefined(
    __p: *mut V_Union_HeapNumber_Undefined,
) -> *mut V_Union_HeapNumber_Undefined {
    __p
}

#[inline]
pub unsafe fn __to_address_V_Union_Smi_HeapNumber_Undefined(
    __p: *mut V_Union_Smi_HeapNumber_Undefined,
) -> *mut V_Union_Smi_HeapNumber_Undefined {
    __p
}

#[inline]
pub unsafe fn __to_address_V_Number(__p: *mut V_Number) -> *mut V_Number { __p }

#[inline]
pub unsafe fn __to_address_V_WasmFuncRef(__p: *mut V_WasmFuncRef) -> *mut V_WasmFuncRef { __p }

#[inline]
pub unsafe fn __to_address_V_Any(__p: *mut V_Any) -> *mut V_Any { __p }

#[inline]
pub unsafe fn __to_address_V_Float64(__p: *mut V_Float64) -> *mut V_Float64 { __p }

#[inline]
pub unsafe fn __to_address_V_Word32(__p: *mut V_Word32) -> *mut V_Word32 { __p }

#[inline]
pub unsafe fn __to_address_V_Word64(__p: *mut V_Word64) -> *mut V_Word64 { __p }

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_5b1e2(
    __p: *mut ValueNumberingReducer_ee82_Entry,
) -> *mut ValueNumberingReducer_ee82_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_693ed(
    __p: *mut ValueNumberingReducer_ed69_Entry,
) -> *mut ValueNumberingReducer_ed69_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_b7852(
    __p: *mut ValueNumberingReducer_d617_Entry,
) -> *mut ValueNumberingReducer_d617_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_37579(
    __p: *mut ValueNumberingReducer_584f_Entry,
) -> *mut ValueNumberingReducer_584f_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_27da0(
    __p: *mut ValueNumberingReducer_490a_Entry,
) -> *mut ValueNumberingReducer_490a_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_b2b4b(
    __p: *mut ValueNumberingReducer_60ea_Entry,
) -> *mut ValueNumberingReducer_60ea_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_c9fa3(
    __p: *mut ValueNumberingReducer_22df_Entry,
) -> *mut ValueNumberingReducer_22df_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_1b50c(
    __p: *mut ValueNumberingReducer_5969_Entry,
) -> *mut ValueNumberingReducer_5969_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_291eb(
    __p: *mut ValueNumberingReducer_d082_Entry,
) -> *mut ValueNumberingReducer_d082_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_3fc02(
    __p: *mut ValueNumberingReducer_6aca_Entry,
) -> *mut ValueNumberingReducer_6aca_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_7f30b(
    __p: *mut ValueNumberingReducer_dc90_Entry,
) -> *mut ValueNumberingReducer_dc90_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_9a301(
    __p: *mut ValueNumberingReducer_6f0a_Entry,
) -> *mut ValueNumberingReducer_6f0a_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_4ef20(
    __p: *mut ValueNumberingReducer_eec5_Entry,
) -> *mut ValueNumberingReducer_eec5_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_b7158(
    __p: *mut ValueNumberingReducer_8925_Entry,
) -> *mut ValueNumberingReducer_8925_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_a5e8c(
    __p: *mut ValueNumberingReducer_5545_Entry,
) -> *mut ValueNumberingReducer_5545_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_36fa9(
    __p: *mut ValueNumberingReducer_5f26_Entry,
) -> *mut ValueNumberingReducer_5f26_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_9dd99(
    __p: *mut ValueNumberingReducer_0d5c_Entry,
) -> *mut ValueNumberingReducer_0d5c_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_9dea5(
    __p: *mut ValueNumberingReducer_0cb1_Entry,
) -> *mut ValueNumberingReducer_0cb1_Entry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_af8e3(
    __p: *mut ValueNumberingReducer_40e2_Entry,
) -> *mut ValueNumberingReducer_40e2_Entry {
    __p
}

#[inline]
pub unsafe fn __to_address_ShuffleWindow(
    __p: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_8ad1d(__p: *mut Value) -> *mut Value { __p }

#[inline]
pub unsafe fn __to_address_RegisterInfo_ptr_ptr(
    __p: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(
    __p: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_2a18a(
    __p: *const *mut BasicBlock,
) -> *const *mut BasicBlock {
    __p
}

#[inline]
pub unsafe fn __to_address_ContextScopeInfo(__p: *mut ContextScopeInfo) -> *mut ContextScopeInfo { __p }

#[inline]
pub unsafe fn __to_address_ControlNode_ptr(__p: *mut *mut ControlNode) -> *mut *mut ControlNode { __p }

#[inline]
pub unsafe fn __to_address_DeferredCodeInfo_ptr(__p: *mut *mut DeferredCodeInfo) -> *mut *mut DeferredCodeInfo { __p }

#[inline]
pub unsafe fn __to_address_EagerDeoptInfo_ptr(__p: *mut *mut EagerDeoptInfo) -> *mut *mut EagerDeoptInfo { __p }

#[inline]
pub unsafe fn __to_address_StackEntry(
    __p: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
) -> *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_HAMT_ValueNode_ptr_Range(
    __p: *mut HAMT_ValueNode_ptr_Range,
) -> *mut HAMT_ValueNode_ptr_Range {
    __p
}

#[inline]
pub unsafe fn __to_address_LazyDeoptInfo_ptr(__p: *mut *mut LazyDeoptInfo) -> *mut *mut LazyDeoptInfo { __p }

#[inline]
pub unsafe fn __to_address_LoopUsedNodes(
    __p: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
    __p
}

#[inline]
pub unsafe fn __to_address_LoopEffects_ptr_ptr(__p: *mut *mut *mut LoopEffects) -> *mut *mut *mut LoopEffects { __p }

#[inline]
pub unsafe fn __to_address_HandlerTableEntry_ptr(
    __p: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_MaglevLoopPeelInfo(__p: *mut MaglevLoopPeelInfo) -> *mut MaglevLoopPeelInfo { __p }

#[inline]
pub unsafe fn __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(
    __p: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __p
}

#[inline]
pub unsafe fn __to_address_NodeBase_ptr(__p: *mut *mut NodeBase) -> *mut *mut NodeBase { __p }

#[inline]
pub unsafe fn __to_address_BlockState(__p: *mut NodeRanges_BlockState) -> *mut NodeRanges_BlockState { __p }

#[inline]
pub unsafe fn __to_address_SpillSlotInfo(
    __p: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_a2c48(
    __p: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Variable_ptr(
    __p: *const *mut SubgraphBase_3fd1_Variable,
) -> *const *mut SubgraphBase_3fd1_Variable {
    __p
}

#[inline]
pub unsafe fn __to_address_ValueNode_ptr(__p: *mut *mut ValueNode) -> *mut *mut ValueNode { __p }

#[inline]
pub unsafe fn __to_address_const_ValueNode_ptr(__p: *const *mut ValueNode) -> *const *mut ValueNode { __p }

#[inline]
pub unsafe fn __to_address_VirtualObject_ptr(__p: *mut *mut VirtualObject) -> *mut *mut VirtualObject { __p }

#[inline]
pub unsafe fn __to_address_BytecodeArgument(__p: *mut BytecodeArgument) -> *mut BytecodeArgument { __p }

#[inline]
pub unsafe fn __to_address_BytecodeArgumentCheck(__p: *mut BytecodeArgumentCheck) -> *mut BytecodeArgumentCheck { __p }

#[inline]
pub unsafe fn __to_address_BytecodeArgumentMapping(__p: *mut BytecodeArgumentMapping) -> *mut BytecodeArgumentMapping {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LastInputIndex_LastInputIndex_ptr_141_8ab03(
    __p: *mut NfaInterpreter_u8_LastInputIndex,
) -> *mut NfaInterpreter_u8_LastInputIndex {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LastInputIndex_LastInputIndex_ptr_141_0aa94(
    __p: *mut NfaInterpreter_u16_LastInputIndex,
) -> *mut NfaInterpreter_u16_LastInputIndex {
    __p
}

#[inline]
pub unsafe fn __to_address_Capture_ptr(__p: *mut *mut Capture) -> *mut *mut Capture { __p }

#[inline]
pub unsafe fn __to_address_CharacterRange(__p: *mut CharacterRange) -> *mut CharacterRange { __p }

#[inline]
pub unsafe fn __to_address_Instruction(__p: *mut Instruction) -> *mut Instruction { __p }

#[inline]
pub unsafe fn __to_address_Interval(__p: *mut Interval) -> *mut Interval { __p }

#[inline]
pub unsafe fn __to_address_Tree_ptr(__p: *mut *mut Tree) -> *mut *mut Tree { __p }

#[inline]
pub unsafe fn __to_address_const_Tree_ptr(__p: *const *mut Tree) -> *const *mut Tree { __p }

#[inline]
pub unsafe fn __to_address_TrappingInstructionData(__p: *mut TrappingInstructionData) -> *mut TrappingInstructionData {
    __p
}

#[inline]
pub unsafe fn __to_address_BigUnit(__p: *mut CompilationUnitQueues_BigUnit) -> *mut CompilationUnitQueues_BigUnit {
    __p
}

#[inline]
pub unsafe fn __to_address_NonblockingPriorityUnit(
    __p: *mut CompilationUnitQueues_NonblockingPriorityUnit,
) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
    __p
}

#[inline]
pub unsafe fn __to_address_EntryBuilder(
    __p: *mut DebugSideTableBuilder_EntryBuilder,
) -> *mut DebugSideTableBuilder_EntryBuilder {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_0897f(
    __p: *mut crate::src::wasm::turboshaft_graph_interface::Value,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    __p
}

#[inline]
pub unsafe fn __to_address_WeakScriptHandle(__p: *mut WeakScriptHandle) -> *mut WeakScriptHandle { __p }

#[inline]
pub unsafe fn __to_address_NameMap(__p: *mut NameMap) -> *mut NameMap { __p }

#[inline]
pub unsafe fn __to_address_CallSiteFeedback(__p: *mut CallSiteFeedback) -> *mut CallSiteFeedback { __p }

#[inline]
pub unsafe fn __to_address_CallTarget(__p: *mut CallTarget) -> *mut CallTarget { __p }

#[inline]
pub unsafe fn __to_address_CanonicalTypeIndex(__p: *mut CanonicalTypeIndex) -> *mut CanonicalTypeIndex { __p }

#[inline]
pub unsafe fn __Cr___to_address_CatchCase_CatchCase_ptr_141_159ae(__p: *mut CatchCase) -> *mut CatchCase { __p }

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_d0efb(
    __p: *mut ConstantExpressionInterface_Value,
) -> *mut ConstantExpressionInterface_Value {
    __p
}

#[inline]
pub unsafe fn __to_address_CustomSectionOffset(__p: *mut CustomSectionOffset) -> *mut CustomSectionOffset { __p }

#[inline]
pub unsafe fn __to_address_CachedDebuggingCode(
    __p: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_8056b(
    __p: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_2b1d2(__p: *mut DebugSideTable_Entry) -> *mut DebugSideTable_Entry {
    __p
}

#[inline]
pub unsafe fn __to_address_DeserializationUnit(__p: *mut DeserializationUnit) -> *mut DeserializationUnit { __p }

#[inline]
pub unsafe fn __to_address_GlobalTraceEntry(__p: *mut GlobalTraceEntry) -> *mut GlobalTraceEntry { __p }

#[inline]
pub unsafe fn __to_address_HandlerCase(__p: *mut HandlerCase) -> *mut HandlerCase { __p }

#[inline]
pub unsafe fn __to_address_InliningTree_ptr(__p: *mut *mut InliningTree) -> *mut *mut InliningTree { __p }

#[inline]
pub unsafe fn __to_address_LabelInfo(__p: *mut LabelInfo) -> *mut LabelInfo { __p }

#[inline]
pub unsafe fn __to_address_Slot(__p: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot { __p }

#[inline]
pub unsafe fn __to_address_LiftoffVarState(__p: *mut LiftoffVarState) -> *mut LiftoffVarState { __p }

#[inline]
pub unsafe fn __to_address_MemoryTraceEntry(__p: *mut MemoryTraceEntry) -> *mut MemoryTraceEntry { __p }

#[inline]
pub unsafe fn __to_address_ModuleTypeIndex(__p: *mut ModuleTypeIndex) -> *mut ModuleTypeIndex { __p }

#[inline]
pub unsafe fn __to_address_Line(__p: *mut MultiLineStringBuilder_Line) -> *mut MultiLineStringBuilder_Line { __p }

#[inline]
pub unsafe fn __to_address_CodeSpaceData(__p: *mut NativeModule_CodeSpaceData) -> *mut NativeModule_CodeSpaceData {
    __p
}

#[inline]
pub unsafe fn __to_address_RecGroup(__p: *mut OffsetsProvider_RecGroup) -> *mut OffsetsProvider_RecGroup { __p }

#[inline]
pub unsafe fn __to_address_RefTypeKind(__p: *mut RefTypeKind) -> *mut RefTypeKind { __p }

#[inline]
pub unsafe fn __to_address_CanonicalType(
    __p: *mut TypeCanonicalizer_CanonicalType,
) -> *mut TypeCanonicalizer_CanonicalType {
    __p
}

#[inline]
pub unsafe fn __to_address_TypeDefinition(__p: *mut TypeDefinition) -> *mut TypeDefinition { __p }

#[inline]
pub unsafe fn __to_address_UnpublishedWasmCode(__p: *mut UnpublishedWasmCode) -> *mut UnpublishedWasmCode { __p }

#[inline]
pub unsafe fn __to_address_ValueBase_FullValidationTag(
    __p: *mut ValueBase_FullValidationTag,
) -> *mut ValueBase_FullValidationTag {
    __p
}

#[inline]
pub unsafe fn __to_address_ValueBase_NoValidationTag(
    __p: *mut ValueBase_NoValidationTag,
) -> *mut ValueBase_NoValidationTag {
    __p
}

#[inline]
pub unsafe fn __to_address_ValueKind(__p: *mut ValueKind) -> *mut ValueKind { __p }

#[inline]
pub unsafe fn __to_address_ValueType(__p: *mut ValueType) -> *mut ValueType { __p }

#[inline]
pub unsafe fn __to_address_WasmCode_ptr(__p: *mut *mut WasmCode) -> *mut *mut WasmCode { __p }

#[inline]
pub unsafe fn __to_address_const_WasmCode_ptr(__p: *const *mut WasmCode) -> *const *mut WasmCode { __p }

#[inline]
pub unsafe fn __to_address_WasmCodeRange(__p: *mut WasmCodeRange) -> *mut WasmCodeRange { __p }

#[inline]
pub unsafe fn __to_address_WasmCompilationResult(__p: *mut WasmCompilationResult) -> *mut WasmCompilationResult { __p }

#[inline]
pub unsafe fn __to_address_WasmCompilationUnit(__p: *mut WasmCompilationUnit) -> *mut WasmCompilationUnit { __p }

#[inline]
pub unsafe fn __to_address_WasmDataSegment(__p: *mut WasmDataSegment) -> *mut WasmDataSegment { __p }

#[inline]
pub unsafe fn __to_address_WasmDeoptEntry(__p: *mut WasmDeoptEntry) -> *mut WasmDeoptEntry { __p }

#[inline]
pub unsafe fn __to_address_WasmElemSegment(__p: *mut WasmElemSegment) -> *mut WasmElemSegment { __p }

#[inline]
pub unsafe fn __to_address_WasmExport(__p: *mut WasmExport) -> *mut WasmExport { __p }

#[inline]
pub unsafe fn __to_address_WasmFunction(__p: *mut WasmFunction) -> *mut WasmFunction { __p }

#[inline]
pub unsafe fn __to_address_WasmFunctionBuilder_ptr(
    __p: *mut *mut WasmFunctionBuilder,
) -> *mut *mut WasmFunctionBuilder {
    __p
}

#[inline]
pub unsafe fn __to_address_WasmGlobal(__p: *mut WasmGlobal) -> *mut WasmGlobal { __p }

#[inline]
pub unsafe fn __to_address_WasmImport(__p: *mut WasmImport) -> *mut WasmImport { __p }

#[inline]
pub unsafe fn __to_address_WasmInitExpr(__p: *mut WasmInitExpr) -> *mut WasmInitExpr { __p }

#[inline]
pub unsafe fn __to_address_WasmMemory(__p: *mut WasmMemory) -> *mut WasmMemory { __p }

#[inline]
pub unsafe fn __to_address_WasmStringRefLiteral(__p: *mut WasmStringRefLiteral) -> *mut WasmStringRefLiteral { __p }

#[inline]
pub unsafe fn __to_address_WasmTable(__p: *mut WasmTable) -> *mut WasmTable { __p }

#[inline]
pub unsafe fn __to_address_WasmTag(__p: *mut WasmTag) -> *mut WasmTag { __p }

#[inline]
pub unsafe fn __to_address_WasmValue(__p: *mut WasmValue) -> *mut WasmValue { __p }

#[inline]
pub unsafe fn __to_address_WellKnownImport(__p: *mut WellKnownImport) -> *mut WellKnownImport { __p }

#[inline]
pub unsafe fn __to_address_WireBytesRef(__p: *mut WireBytesRef) -> *mut WireBytesRef { __p }

#[inline]
pub unsafe fn __Cr___to_address_CatchCase_CatchCase_ptr_141_400c6(
    __p: *mut BodyGen_CatchCase,
) -> *mut BodyGen_CatchCase {
    __p
}

#[inline]
pub unsafe fn __to_address_ExportData(__p: *mut ExportData) -> *mut ExportData { __p }

#[inline]
pub unsafe fn __to_address_a20a(
    __p: *mut GarbageCollectionFullMainThreadIncrementalMark,
) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
    __p
}

#[inline]
pub unsafe fn __to_address_8f36(
    __p: *mut GarbageCollectionFullMainThreadIncrementalSweep,
) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
    __p
}

#[inline]
pub unsafe fn __to_address_DelayedEntry(
    __p: *mut DefaultForegroundTaskRunner_DelayedEntry,
) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_WorkerThread_ptr(
    __p: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
) -> *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread {
    __p
}

#[inline]
pub unsafe fn __to_address_Sampler_ptr(__p: *mut *mut Sampler) -> *mut *mut Sampler { __p }

#[inline]
pub unsafe fn __Cr___to_address_Segment_Segment_ptr_141_3c0c2(
    __p: *mut ErrorSupport_Segment,
) -> *mut ErrorSupport_Segment {
    __p
}

#[inline]
pub unsafe fn __to_address_EnvelopeEncoder(__p: *mut EnvelopeEncoder) -> *mut EnvelopeEncoder { __p }

#[inline]
pub unsafe fn __Cr___to_address_State_ptr_State_ptr_ptr_141_6db37(__p: *mut *mut State) -> *mut *mut State { __p }

#[inline]
pub unsafe fn __to_address_EntryMirror(__p: *mut EntryMirror) -> *mut EntryMirror { __p }

#[inline]
pub unsafe fn __to_address_DisassemblyChunk(__p: *mut DisassemblyChunk) -> *mut DisassemblyChunk { __p }

#[inline]
pub unsafe fn __to_address_InternalPropertyMirror(__p: *mut InternalPropertyMirror) -> *mut InternalPropertyMirror {
    __p
}

#[inline]
pub unsafe fn __to_address_PrivatePropertyMirror(__p: *mut PrivatePropertyMirror) -> *mut PrivatePropertyMirror { __p }

#[inline]
pub unsafe fn __to_address_PropertyMirror(__p: *mut PropertyMirror) -> *mut PropertyMirror { __p }

#[inline]
pub unsafe fn __to_address_String16(__p: *mut String16) -> *mut String16 { __p }

#[inline]
pub unsafe fn __to_address_CachedScript_ptr(
    __p: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __p
}

#[inline]
pub unsafe fn __to_address_CachedScript(
    __p: *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut V8DebuggerAgentImpl_CachedScript {
    __p
}

#[inline]
pub unsafe fn __to_address_HeapSnapshotTask_ptr(
    __p: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __p
}

#[inline]
pub unsafe fn __to_address_ProfileDescriptor(
    __p: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __p
}

#[inline]
pub unsafe fn __to_address_V8StackFrame(__p: *mut V8StackFrame) -> *mut V8StackFrame { __p }

#[inline]
pub unsafe fn __to_address_V8StackTraceId(__p: *mut V8StackTraceId) -> *mut V8StackTraceId { __p }

#[inline]
pub unsafe fn __to_address_ContainerState(
    __p: *mut ValueParserHandler_ContainerState,
) -> *mut ValueParserHandler_ContainerState {
    __p
}

#[inline]
pub unsafe fn __to_address_DictionaryValue_ptr(__p: *mut *mut DictionaryValue) -> *mut *mut DictionaryValue { __p }

#[inline]
pub unsafe fn __to_address_fn(
    __p: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __p
}

#[inline]
pub unsafe fn __to_address_const_fn(
    __p: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __p
}

#[inline]
pub unsafe fn __to_address_const_member(__p: *const rt::MemberFn) -> *const rt::MemberFn { __p }

#[inline]
pub unsafe fn __to_address_void_ptr(__p: *mut *mut rt::c_void) -> *mut *mut rt::c_void { __p }

#[inline]
pub unsafe fn __to_address___wrap_iter_Entry_ptr_0(
    __p: __Cr___wrap_iter_Entry_ptr_8e023,
) -> *mut FastIterateArray_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_3e5c4(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_i8_ptr_0(__p: __wrap_iter_i8_ptr) -> *mut i8 {
    __Cr___to_address_i8_i8_ptr_141_45058(__p.__Cr_op_arrow_const_d15b7())
}

#[inline]
pub unsafe fn __to_address_7c1a(__p: __wrap_iter_const_HeapObjectHeader_ptr_ptr) -> *const *const HeapObjectHeader {
    __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i32_ptr_0(__p: __wrap_iter_const_i32_ptr) -> *const i32 {
    __to_address_const_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_4be7(__p: __wrap_iter_6549) -> *const pair_span_const_u8_span_const_u8 {
    __to_address_1ae0(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_string_ptr_0(__p: __wrap_iter_const_string_ptr) -> *const string {
    __to_address_const_string(__p.__Cr_op_arrow_const_19336())
}

#[inline]
pub unsafe fn __to_address_2588(__p: __wrap_iter_const_string_view_ptr) -> *const string_view {
    __to_address_const_string_view(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u8_ptr_0(__p: __wrap_iter_const_u8_ptr) -> *const u8 {
    __to_address_const_u8(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u32_ptr_0(__p: __wrap_iter_const_u32_ptr) -> *const u32 {
    __to_address_const_u32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_usize_ptr_0(__p: __wrap_iter_const_usize_ptr) -> *const usize {
    __to_address_const_usize(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u16_ptr_0(__p: __Cr___wrap_iter_const_u16_ptr_b8fd7) -> *const u16 {
    __Cr___to_address_const_u16_u16_ptr_141_a1ae0(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_bc04(__p: __wrap_iter_769d) -> *const DiscriminatedUnion_f0d8 {
    __to_address_16f2(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5cfb(__p: __wrap_iter_e13a) -> *mut *const TemplateHashMapEntry_d008 {
    __to_address_58d2(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_34b7(__p: __wrap_iter_const_ContextWorklistPair_ptr) -> *const ContextWorklistPair {
    __to_address_const_ContextWorklistPair(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_7c9d(__p: __wrap_iter_const_ExternalPointerTag_ptr) -> *const ExternalPointerTag {
    __to_address_const_ExternalPointerTag(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_b009(__p: __wrap_iter_CompilationDependency_ptr_ptr) -> *mut *const CompilationDependency {
    __to_address_const_CompilationDependency_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_fe8d2(
    __p: __Cr___wrap_iter_const_Kind_ptr_15281,
) -> *const Simd128BinopOp_Kind {
    __Cr___to_address_const_Kind_Kind_ptr_141_2ac3f(__p.op_arrow())
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_61957(
    __p: __Cr___wrap_iter_const_Kind_ptr_d300a,
) -> *const Simd128UnaryOp_Kind {
    __Cr___to_address_const_Kind_Kind_ptr_141_f246f(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_db0e(__p: __wrap_iter_const_WasmMemory_ptr) -> *const WasmMemory {
    __to_address_const_WasmMemory(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_SweepingState_ptr_0(__p: __wrap_iter_SweepingState_ptr) -> *mut SweepingState {
    __to_address_SweepingState(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_BasePage_ptr_ptr_0(__p: __wrap_iter_BasePage_ptr_ptr) -> *mut *mut BasePage {
    __to_address_BasePage_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_4678(__p: __wrap_iter_const_BasePage_ptr_ptr) -> *const *mut BasePage {
    __to_address_const_BasePage_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_6ddd(__p: __wrap_iter_eba5) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __to_address_9a5c(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_bcc0(__p: __wrap_iter_const_Entry_ptr_ptr) -> *const *mut FreeList_Entry {
    __to_address_const_Entry_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_HeapBase_ptr_ptr_0(__p: __wrap_iter_HeapBase_ptr_ptr) -> *mut *mut HeapBase {
    __to_address_HeapBase_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_70fc(__p: __wrap_iter_MoveListener_ptr_ptr) -> *mut *mut MoveListener {
    __to_address_MoveListener_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1ae3(
    __p: __wrap_iter_AllocationObserver_ptr_ptr,
) -> *mut *mut StatsCollector_AllocationObserver {
    __to_address_AllocationObserver_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0074(__p: __wrap_iter_9cd7) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __to_address_0892(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_f64_ptr_0(__p: __wrap_iter_f64_ptr) -> *mut f64 {
    __to_address_f64(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_f32_ptr_0(__p: __wrap_iter_f32_ptr) -> *mut f32 {
    __to_address_f32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_i32_ptr_0(__p: __wrap_iter_i32_ptr) -> *mut i32 {
    __to_address_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_a4cd(__p: __wrap_iter_14cf) -> *mut pair_const_void_ptr_const_void_ptr {
    __to_address_f35d(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_e34e(__p: __wrap_iter_0d59) -> *mut pair_span_const_u8_span_const_u8 {
    __to_address_pair_span_const_u8_span_const_u8(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_d090(__p: __wrap_iter_ed40) -> *mut pair_span_const_u8_f2cd {
    __to_address_7d77(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_usize_u32_ptr_0(
    __p: __wrap_iter_pair_usize_u32_ptr,
) -> *mut pair_usize_u32 {
    __to_address_pair_usize_u32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_2a6a(__p: __wrap_iter_pair_usize_usize_ptr) -> *mut pair_usize_usize {
    __to_address_pair_usize_usize(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0a16(__p: __wrap_iter_pair_usize_NormalPage_ptr_ptr) -> *mut pair_usize_NormalPage_ptr {
    __to_address_pair_usize_NormalPage_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_fca1(__p: __wrap_iter_2cb0) -> *mut pair_String16_5977 { __to_address_3615(__p.op_arrow()) }

#[inline]
pub unsafe fn __to_address_6c2f(__p: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_cdd5(__p: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_43e8(
    __p: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_string_ptr_0(__p: __wrap_iter_string_ptr) -> *mut string {
    __to_address_string(__p.__Cr_op_arrow_const_88e19())
}

#[inline]
pub unsafe fn __to_address_0186(__p: __wrap_iter_2ed5) -> *mut unique_ptr_array_PersistentNode_256 {
    __to_address_0238(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_33bb(__p: __wrap_iter_unique_ptr_CpuProfile_ptr) -> *mut unique_ptr_CpuProfile {
    __to_address_unique_ptr_CpuProfile(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1337(__p: __wrap_iter_unique_ptr_HeapSnapshot_ptr) -> *mut unique_ptr_HeapSnapshot {
    __to_address_unique_ptr_HeapSnapshot(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_51cf(__p: __wrap_iter_a013) -> *mut unique_ptr_CompilationEventCallback {
    __to_address_276a(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_e772(__p: __wrap_iter_unique_ptr_WasmCode_ptr) -> *mut unique_ptr_WasmCode {
    __to_address_unique_ptr_WasmCode(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5253(__p: __wrap_iter_545b) -> *mut variant_HistogramUpdate_4b84 {
    __to_address_f272(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_u8_ptr_0(__p: __wrap_iter_u8_ptr) -> *mut u8 { __to_address_u8(__p.op_arrow()) }

#[inline]
pub unsafe fn __to_address___wrap_iter_u32_ptr_0(__p: __wrap_iter_u32_ptr) -> *mut u32 {
    __to_address_u32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_usize_ptr_0(__p: __wrap_iter_usize_ptr) -> *mut usize {
    __to_address_usize(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_MemoryRange_ptr_0(__p: __wrap_iter_MemoryRange_ptr) -> *mut MemoryRange {
    __to_address_MemoryRange(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_AddressRegion_ptr_0(__p: __wrap_iter_AddressRegion_ptr) -> *mut AddressRegion {
    __to_address_AddressRegion(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5361(__p: __wrap_iter_SharedFunctionInfoAndCount_ptr) -> *mut SharedFunctionInfoAndCount {
    __to_address_SharedFunctionInfoAndCount(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_a628(
    __p: __wrap_iter_AllocationObserverCounter_ptr,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __to_address_AllocationObserverCounter(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_BreakLocation_ptr_0(
    __p: __Cr___wrap_iter_BreakLocation_ptr_0e1bb,
) -> *mut crate::src::debug::debug::BreakLocation {
    __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_871a(__p: __wrap_iter_BuiltinDensitySlot_ptr) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    __to_address_BuiltinDensitySlot(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Cluster_ptr_ptr_0(__p: __wrap_iter_Cluster_ptr_ptr) -> *mut *mut Cluster {
    __to_address_Cluster_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_CoverageBlock_ptr_0(__p: __wrap_iter_CoverageBlock_ptr) -> *mut CoverageBlock {
    __to_address_CoverageBlock(__p.op_arrow())
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_47c2e(
    __p: __Cr___wrap_iter_CallbackData_ptr_855c7,
) -> *mut GCCallbacks_CallbackData {
    __Cr___to_address_CallbackData_CallbackData_ptr_141_06675(__p.op_arrow())
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_3b8a7(
    __p: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    __Cr___to_address_CallbackData_CallbackData_ptr_141_72738(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5bdd(__p: __wrap_iter_dceb) -> *mut *mut HeapObjectAllocationTracker {
    __to_address_HeapObjectAllocationTracker_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Isolate_ptr_ptr_0(__p: __wrap_iter_Isolate_ptr_ptr) -> *mut *mut Isolate {
    __to_address_Isolate_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_LargePage_ptr_ptr_0(__p: __wrap_iter_LargePage_ptr_ptr) -> *mut *mut LargePage {
    __to_address_LargePage_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Job_ptr_ptr_0(
    __p: __wrap_iter_Job_ptr_ptr,
) -> *mut *mut LazyCompileDispatcher_Job {
    __to_address_Job_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_c26c(__p: __wrap_iter_LogEventListener_ptr_ptr) -> *mut *mut LogEventListener {
    __to_address_LogEventListener_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_6a1a(__p: __wrap_iter_PooledVirtualMemory_ptr) -> *mut MemoryPool_PooledVirtualMemory {
    __to_address_PooledVirtualMemory(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_f530(__p: __wrap_iter_MutablePage_ptr_ptr) -> *mut *mut MutablePage {
    __to_address_MutablePage_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_NormalPage_ptr_ptr_0(
    __p: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
) -> *mut *mut crate::src::heap::normal_page::NormalPage {
    __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_d8f7(__p: __wrap_iter_NumberFormatSpan_ptr) -> *mut NumberFormatSpan {
    __to_address_NumberFormatSpan(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_ObjectData_ptr_0(
    __p: __wrap_iter_ObjectData_ptr,
) -> *mut ObjectStats_ObjectData {
    __to_address_ObjectData(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_PooledPage_ptr_0(__p: __wrap_iter_PooledPage_ptr) -> *mut PooledPage {
    __to_address_PooledPage(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_cfb2(__p: __wrap_iter_Tagged_HeapObject_ptr) -> *mut Tagged_HeapObject {
    __to_address_Tagged_HeapObject(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Variable_ptr_ptr_0(__p: __wrap_iter_Variable_ptr_ptr) -> *mut *mut Variable {
    __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Zone_ptr_ptr_0(__p: __wrap_iter_Zone_ptr_ptr) -> *mut *mut Zone {
    __to_address_Zone_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_CaseInfo_ptr_0(__p: __wrap_iter_CaseInfo_ptr) -> *mut CaseInfo {
    __to_address_CaseInfo(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_587b(__p: __wrap_iter_const_ValueNode_ptr_ptr) -> *const *mut ValueNode {
    __to_address_const_ValueNode_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_3895(__p: __wrap_iter_WeakScriptHandle_ptr) -> *mut WeakScriptHandle {
    __to_address_WeakScriptHandle(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmCode_ptr_ptr_0(__p: __wrap_iter_WasmCode_ptr_ptr) -> *mut *mut WasmCode {
    __to_address_WasmCode_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_ea75(__p: __wrap_iter_WasmCompilationUnit_ptr) -> *mut WasmCompilationUnit {
    __to_address_WasmCompilationUnit(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmExport_ptr_0(__p: __wrap_iter_WasmExport_ptr) -> *mut WasmExport {
    __to_address_WasmExport(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Sampler_ptr_ptr_0(__p: __wrap_iter_Sampler_ptr_ptr) -> *mut *mut Sampler {
    __to_address_Sampler_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_String16_ptr_0(__p: __wrap_iter_String16_ptr) -> *mut String16 {
    __to_address_String16(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_9792(
    __p: __wrap_iter_HeapSnapshotTask_ptr_ptr,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __to_address_HeapSnapshotTask_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_fn_ptr_0(
    __p: __wrap_iter_fn_ptr,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __to_address_fn(__p.op_arrow())
}

#[inline]
pub unsafe fn to_address_bool(__p: *mut bool) -> *mut bool { __to_address_bool(__p) }

#[inline]
pub unsafe fn to_address_i8(__p: *mut i8) -> *mut i8 { __Cr___to_address_i8_i8_ptr_141_45058(__p) }

#[inline]
pub unsafe fn to_address_const_bool(__p: *const bool) -> *const bool { __to_address_const_bool(__p) }

#[inline]
pub unsafe fn to_address_const_i8(__p: *const i8) -> *const i8 { __Cr___to_address_const_i8_i8_ptr_141_8dbbd(__p) }

#[inline]
pub unsafe fn to_address_const_f64(__p: *const f64) -> *const f64 { __to_address_const_f64(__p) }

#[inline]
pub unsafe fn to_address_const_f32(__p: *const f32) -> *const f32 { __to_address_const_f32(__p) }

#[inline]
pub unsafe fn to_address_const_i32(__p: *const i32) -> *const i32 { __to_address_const_i32(__p) }

#[inline]
pub unsafe fn to_address_const_u8(__p: *const u8) -> *const u8 { __to_address_const_u8(__p) }

#[inline]
pub unsafe fn to_address_const_u32(__p: *const u32) -> *const u32 { __to_address_const_u32(__p) }

#[inline]
pub unsafe fn to_address_const_usize(__p: *const usize) -> *const usize { __to_address_const_usize(__p) }

#[inline]
pub unsafe fn to_address_const_u16(__p: *const u16) -> *const u16 { __Cr___to_address_const_u16_u16_ptr_141_a1ae0(__p) }

#[inline]
pub unsafe fn to_address_const_CFunction(__p: *const CFunction) -> *const CFunction {
    __to_address_const_CFunction(__p)
}

#[inline]
pub unsafe fn to_address_const_UseCounterFeature(
    __p: *const Isolate_UseCounterFeature,
) -> *const Isolate_UseCounterFeature {
    __to_address_const_UseCounterFeature(__p)
}

#[inline]
pub unsafe fn to_address_0ee5(__p: *const DiscriminatedUnion_f0d8) -> *const DiscriminatedUnion_f0d8 {
    __to_address_16f2(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_56ad3(
    __p: *mut *const AstRawString,
) -> *mut *const AstRawString {
    __Cr___to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_141_3515a(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_e25f2(
    __p: *const *const AstRawString,
) -> *const *const AstRawString {
    __Cr___to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_141_367ae(__p)
}

#[inline]
pub unsafe fn to_address_const_DirectHandle_AccessorInfo(
    __p: *const DirectHandle_AccessorInfo,
) -> *const DirectHandle_AccessorInfo {
    __to_address_const_DirectHandle_AccessorInfo(__p)
}

#[inline]
pub unsafe fn to_address_11ff(
    __p: *const DirectHandle_ExposedTrustedObject,
) -> *const DirectHandle_ExposedTrustedObject {
    __to_address_3a75(__p)
}

#[inline]
pub unsafe fn to_address_478a(
    __p: *const DirectHandle_FunctionTemplateInfo,
) -> *const DirectHandle_FunctionTemplateInfo {
    __to_address_2805(__p)
}

#[inline]
pub unsafe fn to_address_b02c(__p: *const DirectHandle_InstructionStream) -> *const DirectHandle_InstructionStream {
    __to_address_8582(__p)
}

#[inline]
pub unsafe fn to_address_cf52(__p: *const DirectHandle_InterceptorInfo) -> *const DirectHandle_InterceptorInfo {
    __to_address_0702(__p)
}

#[inline]
pub unsafe fn to_address_const_DirectHandle_Map(__p: *const DirectHandle_Map) -> *const DirectHandle_Map {
    __to_address_const_DirectHandle_Map(__p)
}

#[inline]
pub unsafe fn to_address_const_DirectHandle_Object(__p: *const DirectHandle_Object) -> *const DirectHandle_Object {
    __to_address_const_DirectHandle_Object(__p)
}

#[inline]
pub unsafe fn to_address_const_DirectHandle_Script(__p: *const DirectHandle_Script) -> *const DirectHandle_Script {
    __to_address_const_DirectHandle_Script(__p)
}

#[inline]
pub unsafe fn to_address_const_DirectHandle_String_(__p: *const DirectHandle_String_) -> *const DirectHandle_String_ {
    __to_address_const_DirectHandle_String_(__p)
}

#[inline]
pub unsafe fn to_address_const_Handle_Map(__p: *const Handle_Map) -> *const Handle_Map {
    __to_address_const_Handle_Map(__p)
}

#[inline]
pub unsafe fn to_address_const_MachineType(__p: *const MachineType) -> *const MachineType {
    __to_address_const_MachineType(__p)
}

#[inline]
pub unsafe fn to_address_const_LoopInfo(__p: *const LoopInfo) -> *const LoopInfo { __to_address_const_LoopInfo(__p) }

#[inline]
pub unsafe fn to_address_const_MapRef(__p: *const MapRef) -> *const MapRef { __to_address_const_MapRef(__p) }

#[inline]
pub unsafe fn to_address_const_UseInterval(__p: *const UseInterval) -> *const UseInterval {
    __to_address_const_UseInterval(__p)
}

#[inline]
pub unsafe fn to_address_const_Instr(__p: *const FrameStateData_Instr) -> *const FrameStateData_Instr {
    __to_address_const_Instr(__p)
}

#[inline]
pub unsafe fn to_address_const_MapMaskAndOr(__p: *const MapMaskAndOr) -> *const MapMaskAndOr {
    __to_address_const_MapMaskAndOr(__p)
}

#[inline]
pub unsafe fn to_address_e198(__p: *const MaybeRegisterRepresentation) -> *const MaybeRegisterRepresentation {
    __to_address_f388(__p)
}

#[inline]
pub unsafe fn to_address_const_OpIndex(__p: *const OpIndex) -> *const OpIndex { __to_address_const_OpIndex(__p) }

#[inline]
pub unsafe fn to_address_const_RegisterRepresentation(
    __p: *const RegisterRepresentation,
) -> *const RegisterRepresentation {
    __to_address_const_RegisterRepresentation(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_4697a(
    __p: *const SnapshotTable_bool_Snapshot,
) -> *const SnapshotTable_bool_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_a4b8a(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_734ee(
    __p: *const SnapshotTable_const_ValueNode_ptr_Snapshot,
) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f2414(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_62b81(
    __p: *const SnapshotTable_MapMaskAndOr_Snapshot,
) -> *const SnapshotTable_MapMaskAndOr_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_bd470(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_14610(
    __p: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_5fd30(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_27f3e(
    __p: *const SnapshotTable_OpIndex_VariableData_Snapshot,
) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f9f65(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d8a92(
    __p: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_76255(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_3d052(
    __p: *const SnapshotTable_8e6a_Snapshot,
) -> *const SnapshotTable_8e6a_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_2a93c(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_e43d5(
    __p: *const SnapshotTable_Type_Snapshot,
) -> *const SnapshotTable_Type_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_efe47(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_26eba(
    __p: *const SnapshotTable_ValueNode_ptr_Snapshot,
) -> *const SnapshotTable_ValueNode_ptr_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_658d8(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_87bbf(
    __p: *const FieldValuesTable_Snapshot,
) -> *const FieldValuesTable_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_ab950(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_72798(
    __p: *const SnapshotTable_ValueType_Snapshot,
) -> *const SnapshotTable_ValueType_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f1832(__p)
}

#[inline]
pub unsafe fn to_address_const_StoreObservability(__p: *const StoreObservability) -> *const StoreObservability {
    __to_address_const_StoreObservability(__p)
}

#[inline]
pub unsafe fn to_address_const_Type(
    __p: *const crate::src::compiler::turboshaft::types::Type,
) -> *const crate::src::compiler::turboshaft::types::Type {
    __Cr___to_address_const_Type_Type_ptr_141_27408(__p)
}

#[inline]
pub unsafe fn to_address_const_V_Any(__p: *const V_Any) -> *const V_Any { __to_address_const_V_Any(__p) }

#[inline]
pub unsafe fn __Cr_to_address_const_Value_Value_ptr_183_195eb(__p: *const Value) -> *const Value {
    __Cr___to_address_const_Value_Value_ptr_141_beff8(__p)
}

#[inline]
pub unsafe fn to_address_const_CharacterRange(__p: *const CharacterRange) -> *const CharacterRange {
    __to_address_const_CharacterRange(__p)
}

#[inline]
pub unsafe fn to_address_const_Instruction(__p: *const Instruction) -> *const Instruction {
    __to_address_const_Instruction(__p)
}

#[inline]
pub unsafe fn to_address_const_TrappingInstructionData(
    __p: *const TrappingInstructionData,
) -> *const TrappingInstructionData {
    __to_address_const_TrappingInstructionData(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Value_Value_ptr_183_870e4(
    __p: *const crate::src::wasm::turboshaft_graph_interface::Value,
) -> *const crate::src::wasm::turboshaft_graph_interface::Value {
    __Cr___to_address_const_Value_Value_ptr_141_7d7e5(__p)
}

#[inline]
pub unsafe fn to_address_const_CanonicalValueType(__p: *const CanonicalValueType) -> *const CanonicalValueType {
    __to_address_const_CanonicalValueType(__p)
}

#[inline]
pub unsafe fn to_address_const_LiftoffVarState(__p: *const LiftoffVarState) -> *const LiftoffVarState {
    __to_address_const_LiftoffVarState(__p)
}

#[inline]
pub unsafe fn to_address_const_CanonicalType(
    __p: *const TypeCanonicalizer_CanonicalType,
) -> *const TypeCanonicalizer_CanonicalType {
    __to_address_const_CanonicalType(__p)
}

#[inline]
pub unsafe fn to_address_c1dd(__p: *const ValueBase_FullValidationTag) -> *const ValueBase_FullValidationTag {
    __to_address_b65d(__p)
}

#[inline]
pub unsafe fn to_address_const_ValueBase_NoValidationTag(
    __p: *const ValueBase_NoValidationTag,
) -> *const ValueBase_NoValidationTag {
    __to_address_const_ValueBase_NoValidationTag(__p)
}

#[inline]
pub unsafe fn to_address_const_ValueKind(__p: *const ValueKind) -> *const ValueKind {
    __to_address_const_ValueKind(__p)
}

#[inline]
pub unsafe fn to_address_const_ValueType(__p: *const ValueType) -> *const ValueType {
    __to_address_const_ValueType(__p)
}

#[inline]
pub unsafe fn to_address_const_WasmCodeRange(__p: *const WasmCodeRange) -> *const WasmCodeRange {
    __to_address_const_WasmCodeRange(__p)
}

#[inline]
pub unsafe fn to_address_const_WellKnownImport(__p: *const WellKnownImport) -> *const WellKnownImport {
    __to_address_const_WellKnownImport(__p)
}

#[inline]
pub unsafe fn to_address_i32(__p: *mut i32) -> *mut i32 { __to_address_i32(__p) }

#[inline]
pub unsafe fn to_address_pair_ValueNode_ptr_InputLocation(
    __p: *mut pair_ValueNode_ptr_InputLocation,
) -> *mut pair_ValueNode_ptr_InputLocation {
    __to_address_pair_ValueNode_ptr_InputLocation(__p)
}

#[inline]
pub unsafe fn to_address_u8(__p: *mut u8) -> *mut u8 { __to_address_u8(__p) }

#[inline]
pub unsafe fn to_address_u32(__p: *mut u32) -> *mut u32 { __to_address_u32(__p) }

#[inline]
pub unsafe fn to_address_usize(__p: *mut usize) -> *mut usize { __to_address_usize(__p) }

#[inline]
pub unsafe fn to_address_u16(__p: *mut u16) -> *mut u16 { __Cr___to_address_u16_u16_ptr_141_82f08(__p) }

#[inline]
pub unsafe fn to_address_UseCounterFeature(__p: *mut Isolate_UseCounterFeature) -> *mut Isolate_UseCounterFeature {
    __to_address_UseCounterFeature(__p)
}

#[inline]
pub unsafe fn to_address_Local_Value(__p: *mut Local_Value) -> *mut Local_Value { __to_address_Local_Value(__p) }

#[inline]
pub unsafe fn to_address_ScriptData(__p: *mut StackTrace_ScriptData) -> *mut StackTrace_ScriptData {
    __to_address_ScriptData(__p)
}

#[inline]
pub unsafe fn to_address_ScriptIdAndContext(
    __p: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    __to_address_ScriptIdAndContext(__p)
}

#[inline]
pub unsafe fn to_address_8012(
    __p: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    __to_address_8051(__p)
}

#[inline]
pub unsafe fn to_address_Vector_InliningTree_ptr(__p: *mut Vector_InliningTree_ptr) -> *mut Vector_InliningTree_ptr {
    __to_address_Vector_InliningTree_ptr(__p)
}

#[inline]
pub unsafe fn to_address_DirectHandle_InternalizedString(
    __p: *mut DirectHandle_InternalizedString,
) -> *mut DirectHandle_InternalizedString {
    __to_address_DirectHandle_InternalizedString(__p)
}

#[inline]
pub unsafe fn to_address_DirectHandle_Map(__p: *mut DirectHandle_Map) -> *mut DirectHandle_Map {
    __to_address_DirectHandle_Map(__p)
}

#[inline]
pub unsafe fn to_address_DirectHandle_Object(__p: *mut DirectHandle_Object) -> *mut DirectHandle_Object {
    __to_address_DirectHandle_Object(__p)
}

#[inline]
pub unsafe fn to_address_DirectHandle_String_(__p: *mut DirectHandle_String_) -> *mut DirectHandle_String_ {
    __to_address_DirectHandle_String_(__p)
}

#[inline]
pub unsafe fn to_address_const_Expression_ptr(__p: *const *mut Expression) -> *const *mut Expression {
    __to_address_const_Expression_ptr(__p)
}

#[inline]
pub unsafe fn to_address_Flag(__p: *mut Flag) -> *mut Flag { __to_address_Flag(__p) }

#[inline]
pub unsafe fn to_address_Handle_Map(__p: *mut Handle_Map) -> *mut Handle_Map { __to_address_Handle_Map(__p) }

#[inline]
pub unsafe fn to_address_Label_ptr(__p: *mut *mut Label) -> *mut *mut Label { __to_address_Label_ptr(__p) }

#[inline]
pub unsafe fn to_address_const_Label_ptr(__p: *const *mut Label) -> *const *mut Label {
    __to_address_const_Label_ptr(__p)
}

#[inline]
pub unsafe fn to_address_MachineType(__p: *mut MachineType) -> *mut MachineType { __to_address_MachineType(__p) }

#[inline]
pub unsafe fn to_address_const_ObjectLiteralProperty_ptr(
    __p: *const *mut ObjectLiteralProperty,
) -> *const *mut ObjectLiteralProperty {
    __to_address_const_ObjectLiteralProperty_ptr(__p)
}

#[inline]
pub unsafe fn to_address_PreparseDataBuilder_ptr(__p: *mut *mut PreparseDataBuilder) -> *mut *mut PreparseDataBuilder {
    __to_address_PreparseDataBuilder_ptr(__p)
}

#[inline]
pub unsafe fn to_address_const_PreparseDataBuilder_ptr(
    __p: *const *mut PreparseDataBuilder,
) -> *const *mut PreparseDataBuilder {
    __to_address_const_PreparseDataBuilder_ptr(__p)
}

#[inline]
pub unsafe fn to_address_const_Statement_ptr(__p: *const *mut Statement) -> *const *mut Statement {
    __to_address_const_Statement_ptr(__p)
}

#[inline]
pub unsafe fn to_address_VirtualMemory(__p: *mut VirtualMemory) -> *mut VirtualMemory {
    __to_address_VirtualMemory(__p)
}

#[inline]
pub unsafe fn to_address_WasmInliningPosition(__p: *mut WasmInliningPosition) -> *mut WasmInliningPosition {
    __to_address_WasmInliningPosition(__p)
}

#[inline]
pub unsafe fn to_address_LoopInfo(__p: *mut LoopInfo) -> *mut LoopInfo { __to_address_LoopInfo(__p) }

#[inline]
pub unsafe fn to_address_MapRef(__p: *mut MapRef) -> *mut MapRef { __to_address_MapRef(__p) }

#[inline]
pub unsafe fn to_address_Node_ptr(__p: *mut *mut Node) -> *mut *mut Node {
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__p)
}

#[inline]
pub unsafe fn to_address_ObjectData_ptr(__p: *mut *mut ObjectData) -> *mut *mut ObjectData {
    __to_address_ObjectData_ptr(__p)
}

#[inline]
pub unsafe fn to_address_UsePosition_ptr(__p: *mut *mut UsePosition) -> *mut *mut UsePosition {
    __to_address_UsePosition_ptr(__p)
}

#[inline]
pub unsafe fn to_address_Block_ptr(__p: *mut *mut Block) -> *mut *mut Block { __to_address_Block_ptr(__p) }

#[inline]
pub unsafe fn to_address_Block(__p: *mut Block) -> *mut Block { __Cr___to_address_Block_Block_ptr_141_d9053(__p) }

#[inline]
pub unsafe fn to_address_EffectHandler(__p: *mut EffectHandler) -> *mut EffectHandler {
    __to_address_EffectHandler(__p)
}

#[inline]
pub unsafe fn to_address_Instr(__p: *mut FrameStateData_Instr) -> *mut FrameStateData_Instr { __to_address_Instr(__p) }

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_1c053(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    __Cr___to_address_Entry_Entry_ptr_141_575c2(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_35bc6(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    __Cr___to_address_Entry_Entry_ptr_141_ea4cd(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_d4835(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    __Cr___to_address_Entry_Entry_ptr_141_19fe0(__p)
}

#[inline]
pub unsafe fn to_address_MaybeRegisterRepresentation(
    __p: *mut MaybeRegisterRepresentation,
) -> *mut MaybeRegisterRepresentation {
    __to_address_MaybeRegisterRepresentation(__p)
}

#[inline]
pub unsafe fn to_address_OpIndex(__p: *mut OpIndex) -> *mut OpIndex { __to_address_OpIndex(__p) }

#[inline]
pub unsafe fn to_address_RegisterRepresentation(__p: *mut RegisterRepresentation) -> *mut RegisterRepresentation {
    __to_address_RegisterRepresentation(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_8304b(
    __p: *mut SnapshotTable_bool_LogEntry,
) -> *mut SnapshotTable_bool_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_59d19(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_f0c2d(
    __p: *mut SnapshotTable_bool_Snapshot,
) -> *mut SnapshotTable_bool_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_62225(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_3c8c5(
    __p: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_828dd(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_1278b(
    __p: *mut SnapshotTable_const_ValueNode_ptr_Snapshot,
) -> *mut SnapshotTable_const_ValueNode_ptr_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_332df(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_b053e(
    __p: *mut SnapshotTable_MapMaskAndOr_LogEntry,
) -> *mut SnapshotTable_MapMaskAndOr_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_e3793(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_25c0d(
    __p: *mut SnapshotTable_MapMaskAndOr_Snapshot,
) -> *mut SnapshotTable_MapMaskAndOr_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_bd32c(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_c4736(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_d7676(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_14c0c(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_e9639(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_0133e(
    __p: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_90fa1(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_b592a(
    __p: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) -> *mut SnapshotTable_OpIndex_VariableData_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_882e8(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_c806e(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_fd984(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_6acb8(
    __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_7ec4d(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_cb236(
    __p: *mut SnapshotTable_8e6a_LogEntry,
) -> *mut SnapshotTable_8e6a_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_ff9fd(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_7b176(
    __p: *mut SnapshotTable_8e6a_Snapshot,
) -> *mut SnapshotTable_8e6a_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_6f592(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_08e7f(
    __p: *mut SnapshotTable_Type_LogEntry,
) -> *mut SnapshotTable_Type_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_411be(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_55a13(
    __p: *mut SnapshotTable_Type_Snapshot,
) -> *mut SnapshotTable_Type_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_f87e7(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_5efa0(
    __p: *mut SnapshotTable_ValueNode_ptr_LogEntry,
) -> *mut SnapshotTable_ValueNode_ptr_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_75cb7(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_e786c(
    __p: *mut SnapshotTable_ValueNode_ptr_Snapshot,
) -> *mut SnapshotTable_ValueNode_ptr_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_7a29d(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_e9de3(
    __p: *mut FieldValuesTable_LogEntry,
) -> *mut FieldValuesTable_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_91060(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_f9423(
    __p: *mut FieldValuesTable_Snapshot,
) -> *mut FieldValuesTable_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_16b64(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_53583(
    __p: *mut SnapshotTable_ValueType_LogEntry,
) -> *mut SnapshotTable_ValueType_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_23a6b(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Snapshot_Snapshot_ptr_183_07158(
    __p: *mut SnapshotTable_ValueType_Snapshot,
) -> *mut SnapshotTable_ValueType_Snapshot {
    __Cr___to_address_Snapshot_Snapshot_ptr_141_04913(__p)
}

#[inline]
pub unsafe fn to_address_Case(__p: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __to_address_Case(__p) }

#[inline]
pub unsafe fn to_address_Type(
    __p: *mut crate::src::compiler::turboshaft::types::Type,
) -> *mut crate::src::compiler::turboshaft::types::Type {
    __Cr___to_address_Type_Type_ptr_141_4b5e6(__p)
}

#[inline]
pub unsafe fn to_address_V_BigInt(__p: *mut V_BigInt) -> *mut V_BigInt { __to_address_V_BigInt(__p) }

#[inline]
pub unsafe fn to_address_V_Boolean(__p: *mut V_Boolean) -> *mut V_Boolean { __to_address_V_Boolean(__p) }

#[inline]
pub unsafe fn to_address_V_HeapObject(__p: *mut V_HeapObject) -> *mut V_HeapObject { __to_address_V_HeapObject(__p) }

#[inline]
pub unsafe fn to_address_V_InternalizedString(__p: *mut V_InternalizedString) -> *mut V_InternalizedString {
    __to_address_V_InternalizedString(__p)
}

#[inline]
pub unsafe fn to_address_V_Map(__p: *mut V_Map) -> *mut V_Map { __to_address_V_Map(__p) }

#[inline]
pub unsafe fn to_address_V_Object(__p: *mut V_Object) -> *mut V_Object { __to_address_V_Object(__p) }

#[inline]
pub unsafe fn to_address_V_Smi(__p: *mut V_Smi) -> *mut V_Smi { __to_address_V_Smi(__p) }

#[inline]
pub unsafe fn to_address_V_String_(__p: *mut V_String_) -> *mut V_String_ { __to_address_V_String_(__p) }

#[inline]
pub unsafe fn to_address_3bde(__p: *mut V_4d42) -> *mut V_4d42 { __to_address_a5a0(__p) }

#[inline]
pub unsafe fn to_address_V_Union_HeapNumber_Undefined(
    __p: *mut V_Union_HeapNumber_Undefined,
) -> *mut V_Union_HeapNumber_Undefined {
    __to_address_V_Union_HeapNumber_Undefined(__p)
}

#[inline]
pub unsafe fn to_address_V_Union_Smi_HeapNumber_Undefined(
    __p: *mut V_Union_Smi_HeapNumber_Undefined,
) -> *mut V_Union_Smi_HeapNumber_Undefined {
    __to_address_V_Union_Smi_HeapNumber_Undefined(__p)
}

#[inline]
pub unsafe fn to_address_V_Number(__p: *mut V_Number) -> *mut V_Number { __to_address_V_Number(__p) }

#[inline]
pub unsafe fn to_address_V_WasmFuncRef(__p: *mut V_WasmFuncRef) -> *mut V_WasmFuncRef {
    __to_address_V_WasmFuncRef(__p)
}

#[inline]
pub unsafe fn to_address_V_Any(__p: *mut V_Any) -> *mut V_Any { __to_address_V_Any(__p) }

#[inline]
pub unsafe fn to_address_V_Float64(__p: *mut V_Float64) -> *mut V_Float64 { __to_address_V_Float64(__p) }

#[inline]
pub unsafe fn to_address_V_Word32(__p: *mut V_Word32) -> *mut V_Word32 { __to_address_V_Word32(__p) }

#[inline]
pub unsafe fn to_address_V_Word64(__p: *mut V_Word64) -> *mut V_Word64 { __to_address_V_Word64(__p) }

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_8d321(
    __p: *mut ValueNumberingReducer_ee82_Entry,
) -> *mut ValueNumberingReducer_ee82_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_5b1e2(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_3066a(
    __p: *mut ValueNumberingReducer_ed69_Entry,
) -> *mut ValueNumberingReducer_ed69_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_693ed(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_53399(
    __p: *mut ValueNumberingReducer_d617_Entry,
) -> *mut ValueNumberingReducer_d617_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_b7852(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_0f839(
    __p: *mut ValueNumberingReducer_584f_Entry,
) -> *mut ValueNumberingReducer_584f_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_37579(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_fb4ac(
    __p: *mut ValueNumberingReducer_490a_Entry,
) -> *mut ValueNumberingReducer_490a_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_27da0(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_dbbd9(
    __p: *mut ValueNumberingReducer_60ea_Entry,
) -> *mut ValueNumberingReducer_60ea_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_b2b4b(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_ed610(
    __p: *mut ValueNumberingReducer_22df_Entry,
) -> *mut ValueNumberingReducer_22df_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_c9fa3(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_d6b68(
    __p: *mut ValueNumberingReducer_5969_Entry,
) -> *mut ValueNumberingReducer_5969_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_1b50c(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_6cb2f(
    __p: *mut ValueNumberingReducer_d082_Entry,
) -> *mut ValueNumberingReducer_d082_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_291eb(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_06c20(
    __p: *mut ValueNumberingReducer_6aca_Entry,
) -> *mut ValueNumberingReducer_6aca_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_3fc02(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_dbe26(
    __p: *mut ValueNumberingReducer_dc90_Entry,
) -> *mut ValueNumberingReducer_dc90_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_7f30b(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_0e4b1(
    __p: *mut ValueNumberingReducer_6f0a_Entry,
) -> *mut ValueNumberingReducer_6f0a_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_9a301(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_19696(
    __p: *mut ValueNumberingReducer_eec5_Entry,
) -> *mut ValueNumberingReducer_eec5_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_4ef20(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_7d6e2(
    __p: *mut ValueNumberingReducer_8925_Entry,
) -> *mut ValueNumberingReducer_8925_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_b7158(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_d7c4f(
    __p: *mut ValueNumberingReducer_5545_Entry,
) -> *mut ValueNumberingReducer_5545_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_a5e8c(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_50ece(
    __p: *mut ValueNumberingReducer_5f26_Entry,
) -> *mut ValueNumberingReducer_5f26_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_36fa9(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_ed7b9(
    __p: *mut ValueNumberingReducer_0d5c_Entry,
) -> *mut ValueNumberingReducer_0d5c_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_9dd99(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_e12e4(
    __p: *mut ValueNumberingReducer_0cb1_Entry,
) -> *mut ValueNumberingReducer_0cb1_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_9dea5(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_fbf29(
    __p: *mut ValueNumberingReducer_40e2_Entry,
) -> *mut ValueNumberingReducer_40e2_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_af8e3(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Value_Value_ptr_183_1ba11(__p: *mut Value) -> *mut Value {
    __Cr___to_address_Value_Value_ptr_141_8ad1d(__p)
}

#[inline]
pub unsafe fn to_address_ContextScopeInfo(__p: *mut ContextScopeInfo) -> *mut ContextScopeInfo {
    __to_address_ContextScopeInfo(__p)
}

#[inline]
pub unsafe fn to_address_HAMT_ValueNode_ptr_Range(__p: *mut HAMT_ValueNode_ptr_Range) -> *mut HAMT_ValueNode_ptr_Range {
    __to_address_HAMT_ValueNode_ptr_Range(__p)
}

#[inline]
pub unsafe fn to_address_BlockState(__p: *mut NodeRanges_BlockState) -> *mut NodeRanges_BlockState {
    __to_address_BlockState(__p)
}

#[inline]
pub unsafe fn to_address_ValueNode_ptr(__p: *mut *mut ValueNode) -> *mut *mut ValueNode {
    __to_address_ValueNode_ptr(__p)
}

#[inline]
pub unsafe fn to_address_const_ValueNode_ptr(__p: *const *mut ValueNode) -> *const *mut ValueNode {
    __to_address_const_ValueNode_ptr(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_eb6b2(
    __p: *mut NfaInterpreter_u8_LastInputIndex,
) -> *mut NfaInterpreter_u8_LastInputIndex {
    __Cr___to_address_LastInputIndex_LastInputIndex_ptr_141_8ab03(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_c0ec3(
    __p: *mut NfaInterpreter_u16_LastInputIndex,
) -> *mut NfaInterpreter_u16_LastInputIndex {
    __Cr___to_address_LastInputIndex_LastInputIndex_ptr_141_0aa94(__p)
}

#[inline]
pub unsafe fn to_address_CharacterRange(__p: *mut CharacterRange) -> *mut CharacterRange {
    __to_address_CharacterRange(__p)
}

#[inline]
pub unsafe fn to_address_Instruction(__p: *mut Instruction) -> *mut Instruction { __to_address_Instruction(__p) }

#[inline]
pub unsafe fn to_address_Tree_ptr(__p: *mut *mut Tree) -> *mut *mut Tree { __to_address_Tree_ptr(__p) }

#[inline]
pub unsafe fn to_address_const_Tree_ptr(__p: *const *mut Tree) -> *const *mut Tree { __to_address_const_Tree_ptr(__p) }

#[inline]
pub unsafe fn to_address_TrappingInstructionData(__p: *mut TrappingInstructionData) -> *mut TrappingInstructionData {
    __to_address_TrappingInstructionData(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Value_Value_ptr_183_f8cf0(
    __p: *mut crate::src::wasm::turboshaft_graph_interface::Value,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    __Cr___to_address_Value_Value_ptr_141_0897f(__p)
}

#[inline]
pub unsafe fn to_address_CallSiteFeedback(__p: *mut CallSiteFeedback) -> *mut CallSiteFeedback {
    __to_address_CallSiteFeedback(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_CatchCase_CatchCase_ptr_183_ed6ca(__p: *mut CatchCase) -> *mut CatchCase {
    __Cr___to_address_CatchCase_CatchCase_ptr_141_159ae(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Value_Value_ptr_183_69ab0(
    __p: *mut ConstantExpressionInterface_Value,
) -> *mut ConstantExpressionInterface_Value {
    __Cr___to_address_Value_Value_ptr_141_d0efb(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Value_Value_ptr_183_00bb2(
    __p: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __Cr___to_address_Value_Value_ptr_141_8056b(__p)
}

#[inline]
pub unsafe fn to_address_HandlerCase(__p: *mut HandlerCase) -> *mut HandlerCase { __to_address_HandlerCase(__p) }

#[inline]
pub unsafe fn to_address_InliningTree_ptr(__p: *mut *mut InliningTree) -> *mut *mut InliningTree {
    __to_address_InliningTree_ptr(__p)
}

#[inline]
pub unsafe fn to_address_LiftoffVarState(__p: *mut LiftoffVarState) -> *mut LiftoffVarState {
    __to_address_LiftoffVarState(__p)
}

#[inline]
pub unsafe fn to_address_CanonicalType(
    __p: *mut TypeCanonicalizer_CanonicalType,
) -> *mut TypeCanonicalizer_CanonicalType {
    __to_address_CanonicalType(__p)
}

#[inline]
pub unsafe fn to_address_UnpublishedWasmCode(__p: *mut UnpublishedWasmCode) -> *mut UnpublishedWasmCode {
    __to_address_UnpublishedWasmCode(__p)
}

#[inline]
pub unsafe fn to_address_ValueBase_FullValidationTag(
    __p: *mut ValueBase_FullValidationTag,
) -> *mut ValueBase_FullValidationTag {
    __to_address_ValueBase_FullValidationTag(__p)
}

#[inline]
pub unsafe fn to_address_ValueBase_NoValidationTag(
    __p: *mut ValueBase_NoValidationTag,
) -> *mut ValueBase_NoValidationTag {
    __to_address_ValueBase_NoValidationTag(__p)
}

#[inline]
pub unsafe fn to_address_ValueType(__p: *mut ValueType) -> *mut ValueType { __to_address_ValueType(__p) }

#[inline]
pub unsafe fn to_address_WasmCode_ptr(__p: *mut *mut WasmCode) -> *mut *mut WasmCode { __to_address_WasmCode_ptr(__p) }

#[inline]
pub unsafe fn to_address_const_WasmCode_ptr(__p: *const *mut WasmCode) -> *const *mut WasmCode {
    __to_address_const_WasmCode_ptr(__p)
}

#[inline]
pub unsafe fn to_address_WasmCodeRange(__p: *mut WasmCodeRange) -> *mut WasmCodeRange {
    __to_address_WasmCodeRange(__p)
}

#[inline]
pub unsafe fn to_address_WasmCompilationResult(__p: *mut WasmCompilationResult) -> *mut WasmCompilationResult {
    __to_address_WasmCompilationResult(__p)
}

#[inline]
pub unsafe fn to_address_WasmCompilationUnit(__p: *mut WasmCompilationUnit) -> *mut WasmCompilationUnit {
    __to_address_WasmCompilationUnit(__p)
}

#[inline]
pub unsafe fn to_address_WasmDeoptEntry(__p: *mut WasmDeoptEntry) -> *mut WasmDeoptEntry {
    __to_address_WasmDeoptEntry(__p)
}

#[inline]
pub unsafe fn to_address_WasmValue(__p: *mut WasmValue) -> *mut WasmValue { __to_address_WasmValue(__p) }

#[inline]
pub unsafe fn to_address_WellKnownImport(__p: *mut WellKnownImport) -> *mut WellKnownImport {
    __to_address_WellKnownImport(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_CatchCase_CatchCase_ptr_183_6be12(__p: *mut BodyGen_CatchCase) -> *mut BodyGen_CatchCase {
    __Cr___to_address_CatchCase_CatchCase_ptr_141_400c6(__p)
}

#[inline]
pub unsafe fn to_address_const_member(__p: *const rt::MemberFn) -> *const rt::MemberFn {
    __to_address_const_member(__p)
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_e3f8(
    __p: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
) -> *mut __forward_begin_node_2fe8 {
    if !__p.is_null() {
        pointer_traits_b7b7::pointer_to(__p as *mut __forward_begin_node_2fe8)
    } else {
        std::ptr::null_mut::<__forward_begin_node_2fe8>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6de2(__p: *mut __forward_list_node_399f) -> *mut __forward_begin_node_9703 {
    if !__p.is_null() {
        pointer_traits_c478::pointer_to(__p as *mut __forward_begin_node_9703)
    } else {
        std::ptr::null_mut::<__forward_begin_node_9703>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d957(__p: *mut __forward_list_node_564b) -> *mut __forward_begin_node_a489 {
    if !__p.is_null() {
        pointer_traits_8956::pointer_to(__p as *mut __forward_begin_node_a489)
    } else {
        std::ptr::null_mut::<__forward_begin_node_a489>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6beb(
    __p: *mut __forward_list_node_HeapNumberRequest_void_ptr,
) -> *mut __forward_begin_node_d2f0 {
    if !__p.is_null() {
        pointer_traits_406f::pointer_to(__p as *mut __forward_begin_node_d2f0)
    } else {
        std::ptr::null_mut::<__forward_begin_node_d2f0>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b602(
    __p: *mut __forward_list_node_MessageDetails_void_ptr,
) -> *mut __forward_begin_node_ffaf {
    if !__p.is_null() {
        pointer_traits_3c31::pointer_to(__p as *mut __forward_begin_node_ffaf)
    } else {
        std::ptr::null_mut::<__forward_begin_node_ffaf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f788(
    __p: *mut __forward_begin_node_2fe8,
) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_c6d8::pointer_to(__p as *mut __forward_list_node_const_AstRawString_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_const_AstRawString_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4164(__p: *mut __forward_begin_node_9703) -> *mut __forward_list_node_399f {
    if !__p.is_null() {
        pointer_traits_a2b9::pointer_to(__p as *mut __forward_list_node_399f)
    } else {
        std::ptr::null_mut::<__forward_list_node_399f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ec7(__p: *mut __forward_begin_node_a489) -> *mut __forward_list_node_564b {
    if !__p.is_null() {
        pointer_traits_b2e9::pointer_to(__p as *mut __forward_list_node_564b)
    } else {
        std::ptr::null_mut::<__forward_list_node_564b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9d2(
    __p: *mut __forward_begin_node_d2f0,
) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
    if !__p.is_null() {
        pointer_traits_6ee9::pointer_to(__p as *mut __forward_list_node_HeapNumberRequest_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_HeapNumberRequest_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d6d(
    __p: *mut __forward_begin_node_ffaf,
) -> *mut __forward_list_node_MessageDetails_void_ptr {
    if !__p.is_null() {
        pointer_traits_a985::pointer_to(__p as *mut __forward_list_node_MessageDetails_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_MessageDetails_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74d2(
    __p: *mut __tree_node_u16_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2c47(
    __p: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_001e(
    __p: *mut __tree_node_3144,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a8c(
    __p: *mut __tree_node_const_Block_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c587(
    __p: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e521(
    __p: *mut __tree_node_WeakCallbackItem_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_93c2(
    __p: *mut __tree_node_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c5c(
    __p: *mut __tree_node_1f21,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_761f(
    __p: *mut __tree_node_8e2d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c2d8(
    __p: *mut __tree_node_b1f7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9791(
    __p: *mut __tree_node_c9a1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ee2(
    __p: *mut __tree_node_b6f5,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed88(
    __p: *mut __tree_node_a337,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bec9(
    __p: *mut __tree_node_a66a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2770(
    __p: *mut __tree_node_d3eb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9b8(
    __p: *mut __tree_node___value_type_f64_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8f83(
    __p: *mut __tree_node_53ab,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_38bb(
    __p: *mut __tree_node_cc8f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f246(
    __p: *mut __tree_node___value_type_i32_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d30(
    __p: *mut __tree_node_84b9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dfdd(
    __p: *mut __tree_node_11e7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cd3e(
    __p: *mut __tree_node_6134,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddcf(
    __p: *mut __tree_node_f713,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c3c(
    __p: *mut __tree_node_59ea,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6370(
    __p: *mut __tree_node_ebeb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4a8b(
    __p: *mut __tree_node_b798,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed31(
    __p: *mut __tree_node_3004,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1604(
    __p: *mut __tree_node_d1ff,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d40(
    __p: *mut __tree_node_48d6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e645(
    __p: *mut __tree_node_732c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe49(
    __p: *mut __tree_node_5666,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d04(
    __p: *mut __tree_node_24fd,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3481(
    __p: *mut __tree_node_8be6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c11e(
    __p: *mut __tree_node_1ad7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ce7(
    __p: *mut __tree_node_9c0f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fc6(
    __p: *mut __tree_node_05fb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4777(
    __p: *mut __tree_node_4ae9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5b72(
    __p: *mut __tree_node_b17c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_03a5(
    __p: *mut __tree_node_7b5e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c035(
    __p: *mut __tree_node_8aee,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0f53(
    __p: *mut __tree_node_0dde,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_089e(
    __p: *mut __tree_node_3008,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_303a(
    __p: *mut __tree_node_5333,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d53b(
    __p: *mut __tree_node_6ae1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e685(
    __p: *mut __tree_node_a56f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d57(
    __p: *mut __tree_node_b63b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3c9d(
    __p: *mut __tree_node_7f6d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4955(
    __p: *mut __tree_node_dafc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9b0b(
    __p: *mut __tree_node_efc7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6309(
    __p: *mut __tree_node_8f77,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8586(
    __p: *mut __tree_node_2ade,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_697a(
    __p: *mut __tree_node_8b9f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a155(
    __p: *mut __tree_node_a0cb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aec9(
    __p: *mut __tree_node_73e4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_57dd(
    __p: *mut __tree_node___value_type_u8_u8_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ab9e(
    __p: *mut __tree_node___value_type_u32_bool_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5da7(
    __p: *mut __tree_node___value_type_u32_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_df8f(
    __p: *mut __tree_node___value_type_u32_string_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_28a4(
    __p: *mut __tree_node_0184,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9787(
    __p: *mut __tree_node_9f1a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d9e(
    __p: *mut __tree_node_0f1e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b8d(
    __p: *mut __tree_node___value_type_u32_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2f68(
    __p: *mut __tree_node_ae1d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_518d(
    __p: *mut __tree_node_3baf,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4ea(
    __p: *mut __tree_node_6d9e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96df(
    __p: *mut __tree_node_36ca,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_409e(
    __p: *mut __tree_node_97ae,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a45d(
    __p: *mut __tree_node_6a12,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a23(
    __p: *mut __tree_node_fa79,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0f96(
    __p: *mut __tree_node_e1ab,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ecb4(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_557c(
    __p: *mut __tree_node_9cf2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0368(
    __p: *mut __tree_node_43a7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_124f(
    __p: *mut __tree_node_f73a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee77(
    __p: *mut __tree_node___value_type_usize_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b0a(
    __p: *mut __tree_node_5714,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9e1(
    __p: *mut __tree_node_66eb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a865(
    __p: *mut __tree_node_b2bc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a139(
    __p: *mut __tree_node_8e5b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0195(
    __p: *mut __tree_node_93b1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_09c1(
    __p: *mut __tree_node_c255,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_669e(
    __p: *mut __tree_node_bafa,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eb5a(
    __p: *mut __tree_node_117c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8e2c(
    __p: *mut __tree_node_6270,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4d73(
    __p: *mut __tree_node_77c2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b81b(
    __p: *mut __tree_node_81d7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d4f(
    __p: *mut __tree_node_adf4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64b9(
    __p: *mut __tree_node_5033,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c6a6(
    __p: *mut __tree_node_eb0c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bbeb(
    __p: *mut __tree_node_651f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_815b(
    __p: *mut __tree_node_44d3,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1532(
    __p: *mut __tree_node_954c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e51b(
    __p: *mut __tree_node_73f1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_af92(
    __p: *mut __tree_node_3bdf,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_47f1(
    __p: *mut __tree_node_ba8e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_093c(
    __p: *mut __tree_node_5e68,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_07bf(
    __p: *mut __tree_node_a021,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_30e5(
    __p: *mut __tree_node_3428,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5dd1(
    __p: *mut __tree_node_bd7b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_27b9(
    __p: *mut __tree_node_47e4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c37c(
    __p: *mut __tree_node_2807,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_961c(
    __p: *mut __tree_node_d1cc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf24(
    __p: *mut __tree_node_2cbb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7089(
    __p: *mut __tree_node_084e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7ae6(
    __p: *mut __tree_node_384f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8855(
    __p: *mut __tree_node_967c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_211f(
    __p: *mut __tree_node_685b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa7d(
    __p: *mut __tree_node_00c2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b48c(
    __p: *mut __tree_node_f711,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6f22(
    __p: *mut __tree_node_e44b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2180(
    __p: *mut __tree_node_47d6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a0b(
    __p: *mut __tree_node_d317,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6849(
    __p: *mut __tree_node_d506,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e9d5(
    __p: *mut __tree_node_8291,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf97(
    __p: *mut __tree_node_b09d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_79c7(
    __p: *mut __tree_node_bb96,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_abb0(
    __p: *mut __tree_node_8293,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b41e(
    __p: *mut __tree_node_1af7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6e65(
    __p: *mut __tree_node_817c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_48cb(
    __p: *mut __tree_node_97bc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8318(
    __p: *mut __tree_node_bc6c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8fce(
    __p: *mut __tree_node_4a0d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b592(
    __p: *mut __tree_node_daaa,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5fb3(
    __p: *mut __tree_node_d314,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb5f(
    __p: *mut __tree_node_a2d9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6229(
    __p: *mut __tree_node_9127,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee44(
    __p: *mut __tree_node_e851,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c70(
    __p: *mut __tree_node_b6a4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8cb(
    __p: *mut __tree_node_2b94,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2574(
    __p: *mut __tree_node_3e1f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1f6c(
    __p: *mut __tree_node_020e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad61(
    __p: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c49(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6306(
    __p: *mut __tree_node_string_view_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_be09(
    __p: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_519b(
    __p: *mut __tree_node_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d61(
    __p: *mut __tree_node_usize_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_597a(
    __p: *mut __tree_node_AddressRegion_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4444(
    __p: *mut __tree_node_Builtin_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_644b(
    __p: *mut __tree_node_ElementsKind_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3746(
    __p: *mut __tree_node_Handle_SourceTextModule_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b7de(
    __p: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cf2c(
    __p: *mut __Cr___tree_node_Segment_void_ptr_b157e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_21ad(
    __p: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4bd9(
    __p: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d013(
    __p: *mut __tree_node_Tagged_AccessorPair_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5e5a(
    __p: *mut __tree_node_Variable_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9e5(
    __p: *mut __tree_node_Impl_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3cfd(
    __p: *mut __tree_node_InstructionOperand_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e19f(
    __p: *mut __tree_node_Candidate_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c918(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0550(
    __p: *mut __tree_node_Node_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c502(
    __p: *mut __tree_node_RpoNumber_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4428(
    __p: *mut __tree_node_OpIndex_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0ffe(
    __p: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2153(
    __p: *mut __tree_node_BasicBlock_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9a66(
    __p: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1e9(
    __p: *mut __tree_node_PropertyKey_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_66c5(
    __p: *mut __tree_node_ValueNode_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe13(
    __p: *mut __tree_node_String16_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_69e8(
    __p: *mut __tree_node_void_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4694(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ff57(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_586c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d724::pointer_to(__p as *mut __tree_node_const_MemoryChunk_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_MemoryChunk_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ed4(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d724::pointer_to(__p as *mut __tree_node_const_MemoryChunk_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_MemoryChunk_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4e3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3144 {
    if !__p.is_null() {
        pointer_traits_62cf::pointer_to(__p as *mut __tree_node_3144)
    } else {
        std::ptr::null_mut::<__tree_node_3144>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d4d4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3144 {
    if !__p.is_null() {
        pointer_traits_62cf::pointer_to(__p as *mut __tree_node_3144)
    } else {
        std::ptr::null_mut::<__tree_node_3144>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1935(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_Block_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_0941::pointer_to(__p as *mut __tree_node_const_Block_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Block_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_94e6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_Block_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_0941::pointer_to(__p as *mut __tree_node_const_Block_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Block_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7fd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8395::pointer_to(__p as *mut __tree_node_HeapObjectHeader_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_HeapObjectHeader_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3c5f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8395::pointer_to(__p as *mut __tree_node_HeapObjectHeader_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_HeapObjectHeader_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ef7f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_WeakCallbackItem_void_ptr {
    if !__p.is_null() {
        pointer_traits_9a39::pointer_to(__p as *mut __tree_node_WeakCallbackItem_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_WeakCallbackItem_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_46d6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_WeakCallbackItem_void_ptr {
    if !__p.is_null() {
        pointer_traits_9a39::pointer_to(__p as *mut __tree_node_WeakCallbackItem_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_WeakCallbackItem_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d8f7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f4e0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b3f6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1f21 {
    if !__p.is_null() {
        pointer_traits_6a5b::pointer_to(__p as *mut __tree_node_1f21)
    } else {
        std::ptr::null_mut::<__tree_node_1f21>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_922b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1f21 {
    if !__p.is_null() {
        pointer_traits_6a5b::pointer_to(__p as *mut __tree_node_1f21)
    } else {
        std::ptr::null_mut::<__tree_node_1f21>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_340f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8e2d {
    if !__p.is_null() {
        pointer_traits_106e::pointer_to(__p as *mut __tree_node_8e2d)
    } else {
        std::ptr::null_mut::<__tree_node_8e2d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_02fd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8e2d {
    if !__p.is_null() {
        pointer_traits_106e::pointer_to(__p as *mut __tree_node_8e2d)
    } else {
        std::ptr::null_mut::<__tree_node_8e2d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c223(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b1f7 {
    if !__p.is_null() {
        pointer_traits_d919::pointer_to(__p as *mut __tree_node_b1f7)
    } else {
        std::ptr::null_mut::<__tree_node_b1f7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1524(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b1f7 {
    if !__p.is_null() {
        pointer_traits_d919::pointer_to(__p as *mut __tree_node_b1f7)
    } else {
        std::ptr::null_mut::<__tree_node_b1f7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3671(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c9a1 {
    if !__p.is_null() {
        pointer_traits_722d::pointer_to(__p as *mut __tree_node_c9a1)
    } else {
        std::ptr::null_mut::<__tree_node_c9a1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a9a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c9a1 {
    if !__p.is_null() {
        pointer_traits_722d::pointer_to(__p as *mut __tree_node_c9a1)
    } else {
        std::ptr::null_mut::<__tree_node_c9a1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a20(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b6f5 {
    if !__p.is_null() {
        pointer_traits_49f1::pointer_to(__p as *mut __tree_node_b6f5)
    } else {
        std::ptr::null_mut::<__tree_node_b6f5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c791(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b6f5 {
    if !__p.is_null() {
        pointer_traits_49f1::pointer_to(__p as *mut __tree_node_b6f5)
    } else {
        std::ptr::null_mut::<__tree_node_b6f5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd3b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a337 {
    if !__p.is_null() {
        pointer_traits_8e42::pointer_to(__p as *mut __tree_node_a337)
    } else {
        std::ptr::null_mut::<__tree_node_a337>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f9c(__p: *mut __tree_node_a337) -> *mut __tree_node_a337 {
    if !__p.is_null() { pointer_traits_8e42::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_a337>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c04(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a337 {
    if !__p.is_null() {
        pointer_traits_8e42::pointer_to(__p as *mut __tree_node_a337)
    } else {
        std::ptr::null_mut::<__tree_node_a337>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_13a8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a66a {
    if !__p.is_null() {
        pointer_traits_cdf1::pointer_to(__p as *mut __tree_node_a66a)
    } else {
        std::ptr::null_mut::<__tree_node_a66a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6311(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a66a {
    if !__p.is_null() {
        pointer_traits_cdf1::pointer_to(__p as *mut __tree_node_a66a)
    } else {
        std::ptr::null_mut::<__tree_node_a66a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4deb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p as *mut __tree_node_d3eb)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_53f8(__p: *mut __tree_node_d3eb) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d80(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p as *mut __tree_node_d3eb)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a2b3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_f64_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed28::pointer_to(__p as *mut __tree_node___value_type_f64_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_f64_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_31ca(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_f64_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed28::pointer_to(__p as *mut __tree_node___value_type_f64_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_f64_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a933(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_53ab {
    if !__p.is_null() {
        pointer_traits_74fc::pointer_to(__p as *mut __tree_node_53ab)
    } else {
        std::ptr::null_mut::<__tree_node_53ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_86f7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_53ab {
    if !__p.is_null() {
        pointer_traits_74fc::pointer_to(__p as *mut __tree_node_53ab)
    } else {
        std::ptr::null_mut::<__tree_node_53ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9425(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_cc8f {
    if !__p.is_null() {
        pointer_traits_f440::pointer_to(__p as *mut __tree_node_cc8f)
    } else {
        std::ptr::null_mut::<__tree_node_cc8f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d44a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_cc8f {
    if !__p.is_null() {
        pointer_traits_f440::pointer_to(__p as *mut __tree_node_cc8f)
    } else {
        std::ptr::null_mut::<__tree_node_cc8f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0553(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_18b7::pointer_to(__p as *mut __tree_node___value_type_i32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_26c9(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_18b7::pointer_to(__p as *mut __tree_node___value_type_i32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ccde(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_84b9 {
    if !__p.is_null() {
        pointer_traits_0a5d::pointer_to(__p as *mut __tree_node_84b9)
    } else {
        std::ptr::null_mut::<__tree_node_84b9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdc3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_84b9 {
    if !__p.is_null() {
        pointer_traits_0a5d::pointer_to(__p as *mut __tree_node_84b9)
    } else {
        std::ptr::null_mut::<__tree_node_84b9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a1e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_11e7 {
    if !__p.is_null() {
        pointer_traits_5105::pointer_to(__p as *mut __tree_node_11e7)
    } else {
        std::ptr::null_mut::<__tree_node_11e7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7772(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_11e7 {
    if !__p.is_null() {
        pointer_traits_5105::pointer_to(__p as *mut __tree_node_11e7)
    } else {
        std::ptr::null_mut::<__tree_node_11e7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f41(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6134 {
    if !__p.is_null() {
        pointer_traits_9576::pointer_to(__p as *mut __tree_node_6134)
    } else {
        std::ptr::null_mut::<__tree_node_6134>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d1b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6134 {
    if !__p.is_null() {
        pointer_traits_9576::pointer_to(__p as *mut __tree_node_6134)
    } else {
        std::ptr::null_mut::<__tree_node_6134>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_16f2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f713 {
    if !__p.is_null() {
        pointer_traits_4ed9::pointer_to(__p as *mut __tree_node_f713)
    } else {
        std::ptr::null_mut::<__tree_node_f713>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a5ba(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f713 {
    if !__p.is_null() {
        pointer_traits_4ed9::pointer_to(__p as *mut __tree_node_f713)
    } else {
        std::ptr::null_mut::<__tree_node_f713>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_065b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_59ea {
    if !__p.is_null() {
        pointer_traits_560a::pointer_to(__p as *mut __tree_node_59ea)
    } else {
        std::ptr::null_mut::<__tree_node_59ea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe4b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_59ea {
    if !__p.is_null() {
        pointer_traits_560a::pointer_to(__p as *mut __tree_node_59ea)
    } else {
        std::ptr::null_mut::<__tree_node_59ea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_83d4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ebeb {
    if !__p.is_null() {
        pointer_traits_4515::pointer_to(__p as *mut __tree_node_ebeb)
    } else {
        std::ptr::null_mut::<__tree_node_ebeb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_27b8(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ebeb {
    if !__p.is_null() {
        pointer_traits_4515::pointer_to(__p as *mut __tree_node_ebeb)
    } else {
        std::ptr::null_mut::<__tree_node_ebeb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d64d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b798 {
    if !__p.is_null() {
        pointer_traits_b796::pointer_to(__p as *mut __tree_node_b798)
    } else {
        std::ptr::null_mut::<__tree_node_b798>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1859(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b798 {
    if !__p.is_null() {
        pointer_traits_b796::pointer_to(__p as *mut __tree_node_b798)
    } else {
        std::ptr::null_mut::<__tree_node_b798>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d09b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3004 {
    if !__p.is_null() {
        pointer_traits_b2e8::pointer_to(__p as *mut __tree_node_3004)
    } else {
        std::ptr::null_mut::<__tree_node_3004>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0e12(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3004 {
    if !__p.is_null() {
        pointer_traits_b2e8::pointer_to(__p as *mut __tree_node_3004)
    } else {
        std::ptr::null_mut::<__tree_node_3004>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_431c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d1ff {
    if !__p.is_null() {
        pointer_traits_f1ce::pointer_to(__p as *mut __tree_node_d1ff)
    } else {
        std::ptr::null_mut::<__tree_node_d1ff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cdc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d1ff {
    if !__p.is_null() {
        pointer_traits_f1ce::pointer_to(__p as *mut __tree_node_d1ff)
    } else {
        std::ptr::null_mut::<__tree_node_d1ff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_894a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_48d6 {
    if !__p.is_null() {
        pointer_traits_7148::pointer_to(__p as *mut __tree_node_48d6)
    } else {
        std::ptr::null_mut::<__tree_node_48d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f945(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_48d6 {
    if !__p.is_null() {
        pointer_traits_7148::pointer_to(__p as *mut __tree_node_48d6)
    } else {
        std::ptr::null_mut::<__tree_node_48d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4dce(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_732c {
    if !__p.is_null() {
        pointer_traits_8dfe::pointer_to(__p as *mut __tree_node_732c)
    } else {
        std::ptr::null_mut::<__tree_node_732c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_704d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_732c {
    if !__p.is_null() {
        pointer_traits_8dfe::pointer_to(__p as *mut __tree_node_732c)
    } else {
        std::ptr::null_mut::<__tree_node_732c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6cf5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5666 {
    if !__p.is_null() {
        pointer_traits_a7e0::pointer_to(__p as *mut __tree_node_5666)
    } else {
        std::ptr::null_mut::<__tree_node_5666>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d3fc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5666 {
    if !__p.is_null() {
        pointer_traits_a7e0::pointer_to(__p as *mut __tree_node_5666)
    } else {
        std::ptr::null_mut::<__tree_node_5666>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3656(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_24fd {
    if !__p.is_null() {
        pointer_traits_53ae::pointer_to(__p as *mut __tree_node_24fd)
    } else {
        std::ptr::null_mut::<__tree_node_24fd>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_458f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_24fd {
    if !__p.is_null() {
        pointer_traits_53ae::pointer_to(__p as *mut __tree_node_24fd)
    } else {
        std::ptr::null_mut::<__tree_node_24fd>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdd8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8be6 {
    if !__p.is_null() {
        pointer_traits_c5d0::pointer_to(__p as *mut __tree_node_8be6)
    } else {
        std::ptr::null_mut::<__tree_node_8be6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5c32(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8be6 {
    if !__p.is_null() {
        pointer_traits_c5d0::pointer_to(__p as *mut __tree_node_8be6)
    } else {
        std::ptr::null_mut::<__tree_node_8be6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_90f9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1ad7 {
    if !__p.is_null() {
        pointer_traits_cc67::pointer_to(__p as *mut __tree_node_1ad7)
    } else {
        std::ptr::null_mut::<__tree_node_1ad7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f014(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1ad7 {
    if !__p.is_null() {
        pointer_traits_cc67::pointer_to(__p as *mut __tree_node_1ad7)
    } else {
        std::ptr::null_mut::<__tree_node_1ad7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c18d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9c0f {
    if !__p.is_null() {
        pointer_traits_229d::pointer_to(__p as *mut __tree_node_9c0f)
    } else {
        std::ptr::null_mut::<__tree_node_9c0f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_80ed(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9c0f {
    if !__p.is_null() {
        pointer_traits_229d::pointer_to(__p as *mut __tree_node_9c0f)
    } else {
        std::ptr::null_mut::<__tree_node_9c0f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aed8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_05fb {
    if !__p.is_null() {
        pointer_traits_e0d4::pointer_to(__p as *mut __tree_node_05fb)
    } else {
        std::ptr::null_mut::<__tree_node_05fb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_55d7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_05fb {
    if !__p.is_null() {
        pointer_traits_e0d4::pointer_to(__p as *mut __tree_node_05fb)
    } else {
        std::ptr::null_mut::<__tree_node_05fb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eae5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4ae9 {
    if !__p.is_null() {
        pointer_traits_23ac::pointer_to(__p as *mut __tree_node_4ae9)
    } else {
        std::ptr::null_mut::<__tree_node_4ae9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c082(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4ae9 {
    if !__p.is_null() {
        pointer_traits_23ac::pointer_to(__p as *mut __tree_node_4ae9)
    } else {
        std::ptr::null_mut::<__tree_node_4ae9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a965(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b17c {
    if !__p.is_null() {
        pointer_traits_7f42::pointer_to(__p as *mut __tree_node_b17c)
    } else {
        std::ptr::null_mut::<__tree_node_b17c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f361(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b17c {
    if !__p.is_null() {
        pointer_traits_7f42::pointer_to(__p as *mut __tree_node_b17c)
    } else {
        std::ptr::null_mut::<__tree_node_b17c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ffc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7b5e {
    if !__p.is_null() {
        pointer_traits_e107::pointer_to(__p as *mut __tree_node_7b5e)
    } else {
        std::ptr::null_mut::<__tree_node_7b5e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_770a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7b5e {
    if !__p.is_null() {
        pointer_traits_e107::pointer_to(__p as *mut __tree_node_7b5e)
    } else {
        std::ptr::null_mut::<__tree_node_7b5e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3302(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8aee {
    if !__p.is_null() {
        pointer_traits_9b7d::pointer_to(__p as *mut __tree_node_8aee)
    } else {
        std::ptr::null_mut::<__tree_node_8aee>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddce(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8aee {
    if !__p.is_null() {
        pointer_traits_9b7d::pointer_to(__p as *mut __tree_node_8aee)
    } else {
        std::ptr::null_mut::<__tree_node_8aee>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c120(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0dde {
    if !__p.is_null() {
        pointer_traits_fe5d::pointer_to(__p as *mut __tree_node_0dde)
    } else {
        std::ptr::null_mut::<__tree_node_0dde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a18(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0dde {
    if !__p.is_null() {
        pointer_traits_fe5d::pointer_to(__p as *mut __tree_node_0dde)
    } else {
        std::ptr::null_mut::<__tree_node_0dde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3272(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3008 {
    if !__p.is_null() {
        pointer_traits_b7c1::pointer_to(__p as *mut __tree_node_3008)
    } else {
        std::ptr::null_mut::<__tree_node_3008>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_38b4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3008 {
    if !__p.is_null() {
        pointer_traits_b7c1::pointer_to(__p as *mut __tree_node_3008)
    } else {
        std::ptr::null_mut::<__tree_node_3008>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d0fe(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5333 {
    if !__p.is_null() {
        pointer_traits_2d7d::pointer_to(__p as *mut __tree_node_5333)
    } else {
        std::ptr::null_mut::<__tree_node_5333>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3f66(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5333 {
    if !__p.is_null() {
        pointer_traits_2d7d::pointer_to(__p as *mut __tree_node_5333)
    } else {
        std::ptr::null_mut::<__tree_node_5333>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_570f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6ae1 {
    if !__p.is_null() {
        pointer_traits_b347::pointer_to(__p as *mut __tree_node_6ae1)
    } else {
        std::ptr::null_mut::<__tree_node_6ae1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_235e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6ae1 {
    if !__p.is_null() {
        pointer_traits_b347::pointer_to(__p as *mut __tree_node_6ae1)
    } else {
        std::ptr::null_mut::<__tree_node_6ae1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2e1d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a56f {
    if !__p.is_null() {
        pointer_traits_4f9e::pointer_to(__p as *mut __tree_node_a56f)
    } else {
        std::ptr::null_mut::<__tree_node_a56f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b91(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a56f {
    if !__p.is_null() {
        pointer_traits_4f9e::pointer_to(__p as *mut __tree_node_a56f)
    } else {
        std::ptr::null_mut::<__tree_node_a56f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_04e8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b63b {
    if !__p.is_null() {
        pointer_traits_3a87::pointer_to(__p as *mut __tree_node_b63b)
    } else {
        std::ptr::null_mut::<__tree_node_b63b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a1d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b63b {
    if !__p.is_null() {
        pointer_traits_3a87::pointer_to(__p as *mut __tree_node_b63b)
    } else {
        std::ptr::null_mut::<__tree_node_b63b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_07b7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_114e7(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fde3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_114e7(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb99(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_dafc {
    if !__p.is_null() {
        pointer_traits_635c::pointer_to(__p as *mut __tree_node_dafc)
    } else {
        std::ptr::null_mut::<__tree_node_dafc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb59(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_dafc {
    if !__p.is_null() {
        pointer_traits_635c::pointer_to(__p as *mut __tree_node_dafc)
    } else {
        std::ptr::null_mut::<__tree_node_dafc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce67(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_efc7 {
    if !__p.is_null() {
        pointer_traits_ea60::pointer_to(__p as *mut __tree_node_efc7)
    } else {
        std::ptr::null_mut::<__tree_node_efc7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd26(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_efc7 {
    if !__p.is_null() {
        pointer_traits_ea60::pointer_to(__p as *mut __tree_node_efc7)
    } else {
        std::ptr::null_mut::<__tree_node_efc7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed20(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8f77 {
    if !__p.is_null() {
        pointer_traits_c9c4::pointer_to(__p as *mut __tree_node_8f77)
    } else {
        std::ptr::null_mut::<__tree_node_8f77>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0c29(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8f77 {
    if !__p.is_null() {
        pointer_traits_c9c4::pointer_to(__p as *mut __tree_node_8f77)
    } else {
        std::ptr::null_mut::<__tree_node_8f77>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d5ba(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_404f3(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29b7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_404f3(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aabe(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8b9f {
    if !__p.is_null() {
        pointer_traits_46eb::pointer_to(__p as *mut __tree_node_8b9f)
    } else {
        std::ptr::null_mut::<__tree_node_8b9f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9bad(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8b9f {
    if !__p.is_null() {
        pointer_traits_46eb::pointer_to(__p as *mut __tree_node_8b9f)
    } else {
        std::ptr::null_mut::<__tree_node_8b9f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0cc9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a0cb {
    if !__p.is_null() {
        pointer_traits_8a15::pointer_to(__p as *mut __tree_node_a0cb)
    } else {
        std::ptr::null_mut::<__tree_node_a0cb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e1fe(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a0cb {
    if !__p.is_null() {
        pointer_traits_8a15::pointer_to(__p as *mut __tree_node_a0cb)
    } else {
        std::ptr::null_mut::<__tree_node_a0cb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64a4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_73e4 {
    if !__p.is_null() {
        pointer_traits_940b::pointer_to(__p as *mut __tree_node_73e4)
    } else {
        std::ptr::null_mut::<__tree_node_73e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7670(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_73e4 {
    if !__p.is_null() {
        pointer_traits_940b::pointer_to(__p as *mut __tree_node_73e4)
    } else {
        std::ptr::null_mut::<__tree_node_73e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4c31(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits_914b::pointer_to(__p as *mut __tree_node___value_type_u8_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u8_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d879(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits_914b::pointer_to(__p as *mut __tree_node___value_type_u8_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u8_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a8a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_9993::pointer_to(__p as *mut __tree_node___value_type_u32_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c519(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_9993::pointer_to(__p as *mut __tree_node___value_type_u32_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_719b(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_fa3e::pointer_to(__p as *mut __tree_node___value_type_u32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b6e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_abca::pointer_to(__p as *mut __tree_node___value_type_u32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_13c8(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_abca::pointer_to(__p as *mut __tree_node___value_type_u32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6a28(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0184 {
    if !__p.is_null() {
        pointer_traits_633e::pointer_to(__p as *mut __tree_node_0184)
    } else {
        std::ptr::null_mut::<__tree_node_0184>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_892b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0184 {
    if !__p.is_null() {
        pointer_traits_633e::pointer_to(__p as *mut __tree_node_0184)
    } else {
        std::ptr::null_mut::<__tree_node_0184>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e477(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9f1a {
    if !__p.is_null() {
        pointer_traits_add3::pointer_to(__p as *mut __tree_node_9f1a)
    } else {
        std::ptr::null_mut::<__tree_node_9f1a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5ab5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9f1a {
    if !__p.is_null() {
        pointer_traits_add3::pointer_to(__p as *mut __tree_node_9f1a)
    } else {
        std::ptr::null_mut::<__tree_node_9f1a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc7b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0f1e {
    if !__p.is_null() {
        pointer_traits_bb33::pointer_to(__p as *mut __tree_node_0f1e)
    } else {
        std::ptr::null_mut::<__tree_node_0f1e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4bd5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0f1e {
    if !__p.is_null() {
        pointer_traits_bb33::pointer_to(__p as *mut __tree_node_0f1e)
    } else {
        std::ptr::null_mut::<__tree_node_0f1e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd30(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_060b::pointer_to(__p as *mut __tree_node___value_type_u32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c002(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_060b::pointer_to(__p as *mut __tree_node___value_type_u32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1de(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ae1d {
    if !__p.is_null() {
        pointer_traits_5202::pointer_to(__p as *mut __tree_node_ae1d)
    } else {
        std::ptr::null_mut::<__tree_node_ae1d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4562(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ae1d {
    if !__p.is_null() {
        pointer_traits_5202::pointer_to(__p as *mut __tree_node_ae1d)
    } else {
        std::ptr::null_mut::<__tree_node_ae1d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9e95(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3baf {
    if !__p.is_null() {
        pointer_traits_2223::pointer_to(__p as *mut __tree_node_3baf)
    } else {
        std::ptr::null_mut::<__tree_node_3baf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91f3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3baf {
    if !__p.is_null() {
        pointer_traits_2223::pointer_to(__p as *mut __tree_node_3baf)
    } else {
        std::ptr::null_mut::<__tree_node_3baf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b6a0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6d9e {
    if !__p.is_null() {
        pointer_traits_7d8c::pointer_to(__p as *mut __tree_node_6d9e)
    } else {
        std::ptr::null_mut::<__tree_node_6d9e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c530(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6d9e {
    if !__p.is_null() {
        pointer_traits_7d8c::pointer_to(__p as *mut __tree_node_6d9e)
    } else {
        std::ptr::null_mut::<__tree_node_6d9e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_52cb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_36ca {
    if !__p.is_null() {
        pointer_traits_2a1d::pointer_to(__p as *mut __tree_node_36ca)
    } else {
        std::ptr::null_mut::<__tree_node_36ca>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d093(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_36ca {
    if !__p.is_null() {
        pointer_traits_2a1d::pointer_to(__p as *mut __tree_node_36ca)
    } else {
        std::ptr::null_mut::<__tree_node_36ca>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_80a1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_97ae {
    if !__p.is_null() {
        pointer_traits_7a04::pointer_to(__p as *mut __tree_node_97ae)
    } else {
        std::ptr::null_mut::<__tree_node_97ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d075(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_97ae {
    if !__p.is_null() {
        pointer_traits_7a04::pointer_to(__p as *mut __tree_node_97ae)
    } else {
        std::ptr::null_mut::<__tree_node_97ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7ff0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6a12 {
    if !__p.is_null() {
        pointer_traits_e6a3::pointer_to(__p as *mut __tree_node_6a12)
    } else {
        std::ptr::null_mut::<__tree_node_6a12>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4078(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6a12 {
    if !__p.is_null() {
        pointer_traits_e6a3::pointer_to(__p as *mut __tree_node_6a12)
    } else {
        std::ptr::null_mut::<__tree_node_6a12>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_719d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_fa79 {
    if !__p.is_null() {
        pointer_traits_9859::pointer_to(__p as *mut __tree_node_fa79)
    } else {
        std::ptr::null_mut::<__tree_node_fa79>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f5c5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_fa79 {
    if !__p.is_null() {
        pointer_traits_9859::pointer_to(__p as *mut __tree_node_fa79)
    } else {
        std::ptr::null_mut::<__tree_node_fa79>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45cc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e1ab {
    if !__p.is_null() {
        pointer_traits_a812::pointer_to(__p as *mut __tree_node_e1ab)
    } else {
        std::ptr::null_mut::<__tree_node_e1ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7f4a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e1ab {
    if !__p.is_null() {
        pointer_traits_a812::pointer_to(__p as *mut __tree_node_e1ab)
    } else {
        std::ptr::null_mut::<__tree_node_e1ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd92(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p as *mut __tree_node___value_type_usize_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e414(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_517f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p as *mut __tree_node___value_type_usize_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a0f1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9cf2 {
    if !__p.is_null() {
        pointer_traits_a8d1::pointer_to(__p as *mut __tree_node_9cf2)
    } else {
        std::ptr::null_mut::<__tree_node_9cf2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1dc6(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9cf2 {
    if !__p.is_null() {
        pointer_traits_a8d1::pointer_to(__p as *mut __tree_node_9cf2)
    } else {
        std::ptr::null_mut::<__tree_node_9cf2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e9ea(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_43a7 {
    if !__p.is_null() {
        pointer_traits_2fc8::pointer_to(__p as *mut __tree_node_43a7)
    } else {
        std::ptr::null_mut::<__tree_node_43a7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8792(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_43a7 {
    if !__p.is_null() {
        pointer_traits_2fc8::pointer_to(__p as *mut __tree_node_43a7)
    } else {
        std::ptr::null_mut::<__tree_node_43a7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_61be(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f73a {
    if !__p.is_null() {
        pointer_traits_51a6::pointer_to(__p as *mut __tree_node_f73a)
    } else {
        std::ptr::null_mut::<__tree_node_f73a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c11b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f73a {
    if !__p.is_null() {
        pointer_traits_51a6::pointer_to(__p as *mut __tree_node_f73a)
    } else {
        std::ptr::null_mut::<__tree_node_f73a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91d9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_usize_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_8058::pointer_to(__p as *mut __tree_node___value_type_usize_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_766d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_usize_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_8058::pointer_to(__p as *mut __tree_node___value_type_usize_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4146(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5714 {
    if !__p.is_null() {
        pointer_traits_8ebd::pointer_to(__p as *mut __tree_node_5714)
    } else {
        std::ptr::null_mut::<__tree_node_5714>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_234a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5714 {
    if !__p.is_null() {
        pointer_traits_8ebd::pointer_to(__p as *mut __tree_node_5714)
    } else {
        std::ptr::null_mut::<__tree_node_5714>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0612(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_66eb {
    if !__p.is_null() {
        pointer_traits_3bd4::pointer_to(__p as *mut __tree_node_66eb)
    } else {
        std::ptr::null_mut::<__tree_node_66eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a43(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_66eb {
    if !__p.is_null() {
        pointer_traits_3bd4::pointer_to(__p as *mut __tree_node_66eb)
    } else {
        std::ptr::null_mut::<__tree_node_66eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e75d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b2bc {
    if !__p.is_null() {
        pointer_traits_2189::pointer_to(__p as *mut __tree_node_b2bc)
    } else {
        std::ptr::null_mut::<__tree_node_b2bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_494c(__p: *mut __tree_node_b2bc) -> *mut __tree_node_b2bc {
    if !__p.is_null() { pointer_traits_2189::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_b2bc>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5634(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b2bc {
    if !__p.is_null() {
        pointer_traits_2189::pointer_to(__p as *mut __tree_node_b2bc)
    } else {
        std::ptr::null_mut::<__tree_node_b2bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f54d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8e5b {
    if !__p.is_null() {
        pointer_traits_7e54::pointer_to(__p as *mut __tree_node_8e5b)
    } else {
        std::ptr::null_mut::<__tree_node_8e5b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_28fd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8e5b {
    if !__p.is_null() {
        pointer_traits_7e54::pointer_to(__p as *mut __tree_node_8e5b)
    } else {
        std::ptr::null_mut::<__tree_node_8e5b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b146(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_93b1 {
    if !__p.is_null() {
        pointer_traits_d403::pointer_to(__p as *mut __tree_node_93b1)
    } else {
        std::ptr::null_mut::<__tree_node_93b1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_794e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_93b1 {
    if !__p.is_null() {
        pointer_traits_d403::pointer_to(__p as *mut __tree_node_93b1)
    } else {
        std::ptr::null_mut::<__tree_node_93b1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f586(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c255 {
    if !__p.is_null() {
        pointer_traits_2c22::pointer_to(__p as *mut __tree_node_c255)
    } else {
        std::ptr::null_mut::<__tree_node_c255>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_253d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c255 {
    if !__p.is_null() {
        pointer_traits_2c22::pointer_to(__p as *mut __tree_node_c255)
    } else {
        std::ptr::null_mut::<__tree_node_c255>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a065(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bafa {
    if !__p.is_null() {
        pointer_traits_a8a2::pointer_to(__p as *mut __tree_node_bafa)
    } else {
        std::ptr::null_mut::<__tree_node_bafa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_20f9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bafa {
    if !__p.is_null() {
        pointer_traits_a8a2::pointer_to(__p as *mut __tree_node_bafa)
    } else {
        std::ptr::null_mut::<__tree_node_bafa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58fb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_117c {
    if !__p.is_null() {
        pointer_traits_efb8::pointer_to(__p as *mut __tree_node_117c)
    } else {
        std::ptr::null_mut::<__tree_node_117c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f59a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_117c {
    if !__p.is_null() {
        pointer_traits_efb8::pointer_to(__p as *mut __tree_node_117c)
    } else {
        std::ptr::null_mut::<__tree_node_117c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4b28(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6270 {
    if !__p.is_null() {
        pointer_traits_efda::pointer_to(__p as *mut __tree_node_6270)
    } else {
        std::ptr::null_mut::<__tree_node_6270>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4848(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6270 {
    if !__p.is_null() {
        pointer_traits_efda::pointer_to(__p as *mut __tree_node_6270)
    } else {
        std::ptr::null_mut::<__tree_node_6270>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b941(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_77c2 {
    if !__p.is_null() {
        pointer_traits_9ab1::pointer_to(__p as *mut __tree_node_77c2)
    } else {
        std::ptr::null_mut::<__tree_node_77c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b408(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_77c2 {
    if !__p.is_null() {
        pointer_traits_9ab1::pointer_to(__p as *mut __tree_node_77c2)
    } else {
        std::ptr::null_mut::<__tree_node_77c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_df50(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_81d7 {
    if !__p.is_null() {
        pointer_traits_bcd6::pointer_to(__p as *mut __tree_node_81d7)
    } else {
        std::ptr::null_mut::<__tree_node_81d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c3c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_81d7 {
    if !__p.is_null() {
        pointer_traits_bcd6::pointer_to(__p as *mut __tree_node_81d7)
    } else {
        std::ptr::null_mut::<__tree_node_81d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f2e5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_adf4 {
    if !__p.is_null() {
        pointer_traits_66ae::pointer_to(__p as *mut __tree_node_adf4)
    } else {
        std::ptr::null_mut::<__tree_node_adf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffab(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_adf4 {
    if !__p.is_null() {
        pointer_traits_66ae::pointer_to(__p as *mut __tree_node_adf4)
    } else {
        std::ptr::null_mut::<__tree_node_adf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_75b7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5033 {
    if !__p.is_null() {
        pointer_traits_bd24::pointer_to(__p as *mut __tree_node_5033)
    } else {
        std::ptr::null_mut::<__tree_node_5033>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c783(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5033 {
    if !__p.is_null() {
        pointer_traits_bd24::pointer_to(__p as *mut __tree_node_5033)
    } else {
        std::ptr::null_mut::<__tree_node_5033>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d92e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_eb0c {
    if !__p.is_null() {
        pointer_traits_3071::pointer_to(__p as *mut __tree_node_eb0c)
    } else {
        std::ptr::null_mut::<__tree_node_eb0c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d5a2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_eb0c {
    if !__p.is_null() {
        pointer_traits_3071::pointer_to(__p as *mut __tree_node_eb0c)
    } else {
        std::ptr::null_mut::<__tree_node_eb0c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45b5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_651f {
    if !__p.is_null() {
        pointer_traits_3220::pointer_to(__p as *mut __tree_node_651f)
    } else {
        std::ptr::null_mut::<__tree_node_651f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1040(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_651f {
    if !__p.is_null() {
        pointer_traits_3220::pointer_to(__p as *mut __tree_node_651f)
    } else {
        std::ptr::null_mut::<__tree_node_651f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e29a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_44d3 {
    if !__p.is_null() {
        pointer_traits_26b4::pointer_to(__p as *mut __tree_node_44d3)
    } else {
        std::ptr::null_mut::<__tree_node_44d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b8fa(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_44d3 {
    if !__p.is_null() {
        pointer_traits_26b4::pointer_to(__p as *mut __tree_node_44d3)
    } else {
        std::ptr::null_mut::<__tree_node_44d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_65b4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_954c {
    if !__p.is_null() {
        pointer_traits_2e49::pointer_to(__p as *mut __tree_node_954c)
    } else {
        std::ptr::null_mut::<__tree_node_954c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a6d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_954c {
    if !__p.is_null() {
        pointer_traits_2e49::pointer_to(__p as *mut __tree_node_954c)
    } else {
        std::ptr::null_mut::<__tree_node_954c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7fb3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_73f1 {
    if !__p.is_null() {
        pointer_traits_00cb::pointer_to(__p as *mut __tree_node_73f1)
    } else {
        std::ptr::null_mut::<__tree_node_73f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4325(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_73f1 {
    if !__p.is_null() {
        pointer_traits_00cb::pointer_to(__p as *mut __tree_node_73f1)
    } else {
        std::ptr::null_mut::<__tree_node_73f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7e80(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3bdf {
    if !__p.is_null() {
        pointer_traits_70fe::pointer_to(__p as *mut __tree_node_3bdf)
    } else {
        std::ptr::null_mut::<__tree_node_3bdf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4a0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3bdf {
    if !__p.is_null() {
        pointer_traits_70fe::pointer_to(__p as *mut __tree_node_3bdf)
    } else {
        std::ptr::null_mut::<__tree_node_3bdf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_60e1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ba8e {
    if !__p.is_null() {
        pointer_traits_bb97::pointer_to(__p as *mut __tree_node_ba8e)
    } else {
        std::ptr::null_mut::<__tree_node_ba8e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_19d9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ba8e {
    if !__p.is_null() {
        pointer_traits_bb97::pointer_to(__p as *mut __tree_node_ba8e)
    } else {
        std::ptr::null_mut::<__tree_node_ba8e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2f60(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5e68 {
    if !__p.is_null() {
        pointer_traits_3eab::pointer_to(__p as *mut __tree_node_5e68)
    } else {
        std::ptr::null_mut::<__tree_node_5e68>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ab5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5e68 {
    if !__p.is_null() {
        pointer_traits_3eab::pointer_to(__p as *mut __tree_node_5e68)
    } else {
        std::ptr::null_mut::<__tree_node_5e68>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4014(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a021 {
    if !__p.is_null() {
        pointer_traits_4769::pointer_to(__p as *mut __tree_node_a021)
    } else {
        std::ptr::null_mut::<__tree_node_a021>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3667(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a021 {
    if !__p.is_null() {
        pointer_traits_4769::pointer_to(__p as *mut __tree_node_a021)
    } else {
        std::ptr::null_mut::<__tree_node_a021>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_064b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3428 {
    if !__p.is_null() {
        pointer_traits_0af0::pointer_to(__p as *mut __tree_node_3428)
    } else {
        std::ptr::null_mut::<__tree_node_3428>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a520(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3428 {
    if !__p.is_null() {
        pointer_traits_0af0::pointer_to(__p as *mut __tree_node_3428)
    } else {
        std::ptr::null_mut::<__tree_node_3428>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82f2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bd7b {
    if !__p.is_null() {
        pointer_traits_2bae::pointer_to(__p as *mut __tree_node_bd7b)
    } else {
        std::ptr::null_mut::<__tree_node_bd7b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f869(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bd7b {
    if !__p.is_null() {
        pointer_traits_2bae::pointer_to(__p as *mut __tree_node_bd7b)
    } else {
        std::ptr::null_mut::<__tree_node_bd7b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1b5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_47e4 {
    if !__p.is_null() {
        pointer_traits_937e::pointer_to(__p as *mut __tree_node_47e4)
    } else {
        std::ptr::null_mut::<__tree_node_47e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d3d5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_47e4 {
    if !__p.is_null() {
        pointer_traits_937e::pointer_to(__p as *mut __tree_node_47e4)
    } else {
        std::ptr::null_mut::<__tree_node_47e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c1fa(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2807 {
    if !__p.is_null() {
        pointer_traits_5da7::pointer_to(__p as *mut __tree_node_2807)
    } else {
        std::ptr::null_mut::<__tree_node_2807>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9dc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2807 {
    if !__p.is_null() {
        pointer_traits_5da7::pointer_to(__p as *mut __tree_node_2807)
    } else {
        std::ptr::null_mut::<__tree_node_2807>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2404(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d1cc {
    if !__p.is_null() {
        pointer_traits_e1e3::pointer_to(__p as *mut __tree_node_d1cc)
    } else {
        std::ptr::null_mut::<__tree_node_d1cc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a98c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d1cc {
    if !__p.is_null() {
        pointer_traits_e1e3::pointer_to(__p as *mut __tree_node_d1cc)
    } else {
        std::ptr::null_mut::<__tree_node_d1cc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ab7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2cbb {
    if !__p.is_null() {
        pointer_traits_ad90::pointer_to(__p as *mut __tree_node_2cbb)
    } else {
        std::ptr::null_mut::<__tree_node_2cbb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_037e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2cbb {
    if !__p.is_null() {
        pointer_traits_ad90::pointer_to(__p as *mut __tree_node_2cbb)
    } else {
        std::ptr::null_mut::<__tree_node_2cbb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_25bf(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_084e {
    if !__p.is_null() {
        pointer_traits_de7f::pointer_to(__p as *mut __tree_node_084e)
    } else {
        std::ptr::null_mut::<__tree_node_084e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d24(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_084e {
    if !__p.is_null() {
        pointer_traits_de7f::pointer_to(__p as *mut __tree_node_084e)
    } else {
        std::ptr::null_mut::<__tree_node_084e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1638(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_384f {
    if !__p.is_null() {
        pointer_traits_869c::pointer_to(__p as *mut __tree_node_384f)
    } else {
        std::ptr::null_mut::<__tree_node_384f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c58c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_384f {
    if !__p.is_null() {
        pointer_traits_869c::pointer_to(__p as *mut __tree_node_384f)
    } else {
        std::ptr::null_mut::<__tree_node_384f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a03d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_967c {
    if !__p.is_null() {
        __Cr_pointer_traits_6895_46895::pointer_to(__p as *mut __tree_node_967c)
    } else {
        std::ptr::null_mut::<__tree_node_967c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f793(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_967c {
    if !__p.is_null() {
        __Cr_pointer_traits_6895_46895::pointer_to(__p as *mut __tree_node_967c)
    } else {
        std::ptr::null_mut::<__tree_node_967c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b8e6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_685b {
    if !__p.is_null() {
        pointer_traits_da47::pointer_to(__p as *mut __tree_node_685b)
    } else {
        std::ptr::null_mut::<__tree_node_685b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4907(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_685b {
    if !__p.is_null() {
        pointer_traits_da47::pointer_to(__p as *mut __tree_node_685b)
    } else {
        std::ptr::null_mut::<__tree_node_685b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d8d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_00c2 {
    if !__p.is_null() {
        pointer_traits_d512::pointer_to(__p as *mut __tree_node_00c2)
    } else {
        std::ptr::null_mut::<__tree_node_00c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b77e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_00c2 {
    if !__p.is_null() {
        pointer_traits_d512::pointer_to(__p as *mut __tree_node_00c2)
    } else {
        std::ptr::null_mut::<__tree_node_00c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e4ee(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f711 {
    if !__p.is_null() {
        pointer_traits_c313::pointer_to(__p as *mut __tree_node_f711)
    } else {
        std::ptr::null_mut::<__tree_node_f711>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4cb3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f711 {
    if !__p.is_null() {
        pointer_traits_c313::pointer_to(__p as *mut __tree_node_f711)
    } else {
        std::ptr::null_mut::<__tree_node_f711>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efaa(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e44b {
    if !__p.is_null() {
        pointer_traits_522b::pointer_to(__p as *mut __tree_node_e44b)
    } else {
        std::ptr::null_mut::<__tree_node_e44b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ae55(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e44b {
    if !__p.is_null() {
        pointer_traits_522b::pointer_to(__p as *mut __tree_node_e44b)
    } else {
        std::ptr::null_mut::<__tree_node_e44b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1358(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f220 {
    if !__p.is_null() {
        pointer_traits_e2ef::pointer_to(__p as *mut __tree_node_f220)
    } else {
        std::ptr::null_mut::<__tree_node_f220>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f445(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_47d6 {
    if !__p.is_null() {
        pointer_traits_8bbb::pointer_to(__p as *mut __tree_node_47d6)
    } else {
        std::ptr::null_mut::<__tree_node_47d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_41c9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_47d6 {
    if !__p.is_null() {
        pointer_traits_8bbb::pointer_to(__p as *mut __tree_node_47d6)
    } else {
        std::ptr::null_mut::<__tree_node_47d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad4e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d317 {
    if !__p.is_null() {
        pointer_traits_154b::pointer_to(__p as *mut __tree_node_d317)
    } else {
        std::ptr::null_mut::<__tree_node_d317>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5fdd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d317 {
    if !__p.is_null() {
        pointer_traits_154b::pointer_to(__p as *mut __tree_node_d317)
    } else {
        std::ptr::null_mut::<__tree_node_d317>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1136(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d506 {
    if !__p.is_null() {
        pointer_traits_8d99::pointer_to(__p as *mut __tree_node_d506)
    } else {
        std::ptr::null_mut::<__tree_node_d506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce31(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d506 {
    if !__p.is_null() {
        pointer_traits_8d99::pointer_to(__p as *mut __tree_node_d506)
    } else {
        std::ptr::null_mut::<__tree_node_d506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2b8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8291 {
    if !__p.is_null() {
        pointer_traits_42d3::pointer_to(__p as *mut __tree_node_8291)
    } else {
        std::ptr::null_mut::<__tree_node_8291>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d0c7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8291 {
    if !__p.is_null() {
        pointer_traits_42d3::pointer_to(__p as *mut __tree_node_8291)
    } else {
        std::ptr::null_mut::<__tree_node_8291>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_216f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b09d {
    if !__p.is_null() {
        pointer_traits_726a::pointer_to(__p as *mut __tree_node_b09d)
    } else {
        std::ptr::null_mut::<__tree_node_b09d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_744b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b09d {
    if !__p.is_null() {
        pointer_traits_726a::pointer_to(__p as *mut __tree_node_b09d)
    } else {
        std::ptr::null_mut::<__tree_node_b09d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96c9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bb96 {
    if !__p.is_null() {
        pointer_traits_81d3::pointer_to(__p as *mut __tree_node_bb96)
    } else {
        std::ptr::null_mut::<__tree_node_bb96>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_388a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bb96 {
    if !__p.is_null() {
        pointer_traits_81d3::pointer_to(__p as *mut __tree_node_bb96)
    } else {
        std::ptr::null_mut::<__tree_node_bb96>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4f5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8293 {
    if !__p.is_null() {
        pointer_traits_c6ef::pointer_to(__p as *mut __tree_node_8293)
    } else {
        std::ptr::null_mut::<__tree_node_8293>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f0f3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8293 {
    if !__p.is_null() {
        pointer_traits_c6ef::pointer_to(__p as *mut __tree_node_8293)
    } else {
        std::ptr::null_mut::<__tree_node_8293>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6f87(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1af7 {
    if !__p.is_null() {
        pointer_traits_d794::pointer_to(__p as *mut __tree_node_1af7)
    } else {
        std::ptr::null_mut::<__tree_node_1af7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5463(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1af7 {
    if !__p.is_null() {
        pointer_traits_d794::pointer_to(__p as *mut __tree_node_1af7)
    } else {
        std::ptr::null_mut::<__tree_node_1af7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f97f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_817c {
    if !__p.is_null() {
        pointer_traits_1f3b::pointer_to(__p as *mut __tree_node_817c)
    } else {
        std::ptr::null_mut::<__tree_node_817c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6dab(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_817c {
    if !__p.is_null() {
        pointer_traits_1f3b::pointer_to(__p as *mut __tree_node_817c)
    } else {
        std::ptr::null_mut::<__tree_node_817c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd1b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_97bc {
    if !__p.is_null() {
        pointer_traits_b591::pointer_to(__p as *mut __tree_node_97bc)
    } else {
        std::ptr::null_mut::<__tree_node_97bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b040(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_97bc {
    if !__p.is_null() {
        pointer_traits_b591::pointer_to(__p as *mut __tree_node_97bc)
    } else {
        std::ptr::null_mut::<__tree_node_97bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e038(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bc6c {
    if !__p.is_null() {
        pointer_traits_c761::pointer_to(__p as *mut __tree_node_bc6c)
    } else {
        std::ptr::null_mut::<__tree_node_bc6c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c23(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bc6c {
    if !__p.is_null() {
        pointer_traits_c761::pointer_to(__p as *mut __tree_node_bc6c)
    } else {
        std::ptr::null_mut::<__tree_node_bc6c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b582(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4a0d {
    if !__p.is_null() {
        pointer_traits_c132::pointer_to(__p as *mut __tree_node_4a0d)
    } else {
        std::ptr::null_mut::<__tree_node_4a0d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_015c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4a0d {
    if !__p.is_null() {
        pointer_traits_c132::pointer_to(__p as *mut __tree_node_4a0d)
    } else {
        std::ptr::null_mut::<__tree_node_4a0d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c831(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_daaa {
    if !__p.is_null() {
        pointer_traits_b1fa::pointer_to(__p as *mut __tree_node_daaa)
    } else {
        std::ptr::null_mut::<__tree_node_daaa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29a4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_daaa {
    if !__p.is_null() {
        pointer_traits_b1fa::pointer_to(__p as *mut __tree_node_daaa)
    } else {
        std::ptr::null_mut::<__tree_node_daaa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d23e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d314 {
    if !__p.is_null() {
        pointer_traits_6838::pointer_to(__p as *mut __tree_node_d314)
    } else {
        std::ptr::null_mut::<__tree_node_d314>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1760(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d314 {
    if !__p.is_null() {
        pointer_traits_6838::pointer_to(__p as *mut __tree_node_d314)
    } else {
        std::ptr::null_mut::<__tree_node_d314>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1ffc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a2d9 {
    if !__p.is_null() {
        pointer_traits_b6f9::pointer_to(__p as *mut __tree_node_a2d9)
    } else {
        std::ptr::null_mut::<__tree_node_a2d9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad05(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a2d9 {
    if !__p.is_null() {
        pointer_traits_b6f9::pointer_to(__p as *mut __tree_node_a2d9)
    } else {
        std::ptr::null_mut::<__tree_node_a2d9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb54(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9127 {
    if !__p.is_null() {
        pointer_traits_f8f2::pointer_to(__p as *mut __tree_node_9127)
    } else {
        std::ptr::null_mut::<__tree_node_9127>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6834(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9127 {
    if !__p.is_null() {
        pointer_traits_f8f2::pointer_to(__p as *mut __tree_node_9127)
    } else {
        std::ptr::null_mut::<__tree_node_9127>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d10c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e851 {
    if !__p.is_null() {
        pointer_traits_0b75::pointer_to(__p as *mut __tree_node_e851)
    } else {
        std::ptr::null_mut::<__tree_node_e851>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4763(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e851 {
    if !__p.is_null() {
        pointer_traits_0b75::pointer_to(__p as *mut __tree_node_e851)
    } else {
        std::ptr::null_mut::<__tree_node_e851>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_795b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b6a4 {
    if !__p.is_null() {
        pointer_traits_27bc::pointer_to(__p as *mut __tree_node_b6a4)
    } else {
        std::ptr::null_mut::<__tree_node_b6a4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82de(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b6a4 {
    if !__p.is_null() {
        pointer_traits_27bc::pointer_to(__p as *mut __tree_node_b6a4)
    } else {
        std::ptr::null_mut::<__tree_node_b6a4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_633c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2b94 {
    if !__p.is_null() {
        pointer_traits_93e8::pointer_to(__p as *mut __tree_node_2b94)
    } else {
        std::ptr::null_mut::<__tree_node_2b94>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7624(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2b94 {
    if !__p.is_null() {
        pointer_traits_93e8::pointer_to(__p as *mut __tree_node_2b94)
    } else {
        std::ptr::null_mut::<__tree_node_2b94>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc87(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3e1f {
    if !__p.is_null() {
        pointer_traits_8dd1::pointer_to(__p as *mut __tree_node_3e1f)
    } else {
        std::ptr::null_mut::<__tree_node_3e1f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aad5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3e1f {
    if !__p.is_null() {
        pointer_traits_8dd1::pointer_to(__p as *mut __tree_node_3e1f)
    } else {
        std::ptr::null_mut::<__tree_node_3e1f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8981(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_020e {
    if !__p.is_null() {
        pointer_traits_53d3::pointer_to(__p as *mut __tree_node_020e)
    } else {
        std::ptr::null_mut::<__tree_node_020e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_767b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_020e {
    if !__p.is_null() {
        pointer_traits_53d3::pointer_to(__p as *mut __tree_node_020e)
    } else {
        std::ptr::null_mut::<__tree_node_020e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2b50(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_5058::pointer_to(__p as *mut __tree_node_shared_ptr_NativeModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_shared_ptr_NativeModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dbf9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ff5(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e3fa(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_string_view_void_ptr {
    if !__p.is_null() {
        pointer_traits_f82d::pointer_to(__p as *mut __tree_node_string_view_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_string_view_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4190(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_7918::pointer_to(__p as *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_tuple_ValueNode_ptr_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba8d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_7918::pointer_to(__p as *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_tuple_ValueNode_ptr_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76e2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c94d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c4a7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_usize_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_usize_void_ptr_ptr::pointer_to(__p as *mut __tree_node_usize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_usize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_34fd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_AddressRegion_void_ptr {
    if !__p.is_null() {
        pointer_traits_42b8::pointer_to(__p as *mut __tree_node_AddressRegion_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_AddressRegion_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_89db(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_AddressRegion_void_ptr {
    if !__p.is_null() {
        pointer_traits_42b8::pointer_to(__p as *mut __tree_node_AddressRegion_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_AddressRegion_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96de(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Builtin_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_Builtin_void_ptr_ptr::pointer_to(__p as *mut __tree_node_Builtin_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Builtin_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_288f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Builtin_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_Builtin_void_ptr_ptr::pointer_to(__p as *mut __tree_node_Builtin_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Builtin_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3397(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ElementsKind_void_ptr {
    if !__p.is_null() {
        pointer_traits_0f86::pointer_to(__p as *mut __tree_node_ElementsKind_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ElementsKind_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ac90(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_ElementsKind_void_ptr {
    if !__p.is_null() {
        pointer_traits_0f86::pointer_to(__p as *mut __tree_node_ElementsKind_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ElementsKind_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8aeb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_aec3::pointer_to(__p as *mut __tree_node_Handle_SourceTextModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Handle_SourceTextModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c0b0(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_aec3::pointer_to(__p as *mut __tree_node_Handle_SourceTextModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Handle_SourceTextModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d41(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_06d8a,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_06d8a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_035d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_06d8a,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_06d8a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_26bd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_b157e,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_b157e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd3c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_b157e,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_b157e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0655(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_9b7e3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d0c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_9b7e3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_333a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_0e26b,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_0e26b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_313d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_0e26b,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_0e26b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdcd(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
    if !__p.is_null() {
        pointer_traits_9307::pointer_to(__p as *mut __tree_node_Tagged_AccessorPair_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Tagged_AccessorPair_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b650(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Variable_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_38ee::pointer_to(__p as *mut __tree_node_Variable_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Variable_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_467b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Impl_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3a61::pointer_to(__p as *mut __tree_node_Impl_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Impl_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c369(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Impl_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3a61::pointer_to(__p as *mut __tree_node_Impl_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Impl_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45e0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    if !__p.is_null() {
        pointer_traits_a789::pointer_to(__p as *mut __tree_node_InstructionOperand_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InstructionOperand_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1f9d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    if !__p.is_null() {
        pointer_traits_a789::pointer_to(__p as *mut __tree_node_InstructionOperand_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InstructionOperand_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d323(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Candidate_void_ptr {
    if !__p.is_null() {
        pointer_traits_3932::pointer_to(__p as *mut __tree_node_Candidate_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Candidate_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0742(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Candidate_void_ptr {
    if !__p.is_null() {
        pointer_traits_3932::pointer_to(__p as *mut __tree_node_Candidate_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Candidate_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4504(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p as *mut __tree_node_LiveRange_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ae76(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_535d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p as *mut __tree_node_LiveRange_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffbc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_fb41::pointer_to(__p as *mut __tree_node_Node_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_05ac(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_fb41::pointer_to(__p as *mut __tree_node_Node_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_98e7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_RpoNumber_void_ptr {
    if !__p.is_null() {
        pointer_traits_8b9e::pointer_to(__p as *mut __tree_node_RpoNumber_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RpoNumber_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4225(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_RpoNumber_void_ptr {
    if !__p.is_null() {
        pointer_traits_8b9e::pointer_to(__p as *mut __tree_node_RpoNumber_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RpoNumber_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffe6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_OpIndex_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_OpIndex_void_ptr_ptr::pointer_to(__p as *mut __tree_node_OpIndex_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_OpIndex_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d668(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_OpIndex_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_OpIndex_void_ptr_ptr::pointer_to(__p as *mut __tree_node_OpIndex_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_OpIndex_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4fc5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
    if !__p.is_null() {
        pointer_traits_034b::pointer_to(__p as *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_StoreLoadInfo_StoreOp_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd49(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
    if !__p.is_null() {
        pointer_traits_034b::pointer_to(__p as *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_StoreLoadInfo_StoreOp_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_70d6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3042::pointer_to(__p as *mut __tree_node_BasicBlock_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasicBlock_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4438(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3042::pointer_to(__p as *mut __tree_node_BasicBlock_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasicBlock_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_579b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_58da::pointer_to(__p as *mut __tree_node_InlinedAllocation_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InlinedAllocation_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6cb6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_58da::pointer_to(__p as *mut __tree_node_InlinedAllocation_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InlinedAllocation_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cc8d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_PropertyKey_void_ptr {
    if !__p.is_null() {
        pointer_traits_4e04::pointer_to(__p as *mut __tree_node_PropertyKey_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_PropertyKey_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e797(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_PropertyKey_void_ptr {
    if !__p.is_null() {
        pointer_traits_4e04::pointer_to(__p as *mut __tree_node_PropertyKey_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_PropertyKey_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9bb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ValueNode_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d6d9::pointer_to(__p as *mut __tree_node_ValueNode_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ValueNode_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c45d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_ValueNode_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d6d9::pointer_to(__p as *mut __tree_node_ValueNode_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ValueNode_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f442(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_String16_void_ptr {
    if !__p.is_null() {
        pointer_traits_b9f2::pointer_to(__p as *mut __tree_node_String16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_String16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_19ed(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_String16_void_ptr {
    if !__p.is_null() {
        pointer_traits_b9f2::pointer_to(__p as *mut __tree_node_String16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_String16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2cec(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_void_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_f2d2::pointer_to(__p as *mut __tree_node_void_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_void_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_35a2(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_void_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_f2d2::pointer_to(__p as *mut __tree_node_void_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_void_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_12b9(__p: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d880(
    __p: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2072(__p: *mut __tree_node_3144) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_707c(
    __p: *mut __tree_node_const_Block_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f299(
    __p: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2416(
    __p: *mut __tree_node_WeakCallbackItem_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_34f4(__p: *mut __tree_node_i32_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c1d(__p: *mut __tree_node_1f21) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_556a(__p: *mut __tree_node_8e2d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_90bd(__p: *mut __tree_node_b1f7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2df(__p: *mut __tree_node_c9a1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0e18(__p: *mut __tree_node_b6f5) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d61(__p: *mut __tree_node_a337) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f9b(__p: *mut __tree_node_a66a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f6f(__p: *mut __tree_node_d3eb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_802d(
    __p: *mut __tree_node___value_type_f64_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_562e(__p: *mut __tree_node_53ab) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c79a(__p: *mut __tree_node_cc8f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
    __p: *mut __tree_node___value_type_i32_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9562(__p: *mut __tree_node_84b9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efb5(__p: *mut __tree_node_11e7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_055e(__p: *mut __tree_node_6134) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0096(__p: *mut __tree_node_f713) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0bf7(__p: *mut __tree_node_59ea) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_31b1(__p: *mut __tree_node_ebeb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2ff(__p: *mut __tree_node_b798) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_95c0(__p: *mut __tree_node_3004) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e32b(__p: *mut __tree_node_d1ff) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4558(__p: *mut __tree_node_48d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fbce(__p: *mut __tree_node_732c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77ca(__p: *mut __tree_node_5666) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cbd(__p: *mut __tree_node_24fd) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fb15(__p: *mut __tree_node_8be6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74dd(__p: *mut __tree_node_1ad7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_84c2(__p: *mut __tree_node_9c0f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_679a(__p: *mut __tree_node_05fb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fc0d(__p: *mut __tree_node_4ae9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c99(__p: *mut __tree_node_b17c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_980d(__p: *mut __tree_node_7b5e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5c7e(__p: *mut __tree_node_8aee) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7a5(__p: *mut __tree_node_3008) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_daac(__p: *mut __tree_node_5333) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d41(__p: *mut __tree_node_6ae1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2304(__p: *mut __tree_node_a56f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed7e(__p: *mut __tree_node_b63b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_484e(__p: *mut __tree_node_7f6d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0740(__p: *mut __tree_node_dafc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0702(__p: *mut __tree_node_efc7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8692(__p: *mut __tree_node_8f77) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f883(__p: *mut __tree_node_2ade) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0c30(__p: *mut __tree_node_8b9f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f160(__p: *mut __tree_node_a0cb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_89fb(__p: *mut __tree_node_73e4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_61f8(
    __p: *mut __tree_node___value_type_u8_u8_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9dd(
    __p: *mut __tree_node___value_type_u32_bool_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f07b(
    __p: *mut __tree_node___value_type_u32_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_caf7(
    __p: *mut __tree_node___value_type_u32_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c452(__p: *mut __tree_node_0184) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5bda(__p: *mut __tree_node_9f1a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6191(__p: *mut __tree_node_0f1e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58f7(
    __p: *mut __tree_node___value_type_u32_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_18be(__p: *mut __tree_node_ae1d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4da5(__p: *mut __tree_node_3baf) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_44dd(__p: *mut __tree_node_6d9e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1d3(__p: *mut __tree_node_36ca) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b301(__p: *mut __tree_node_97ae) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba17(__p: *mut __tree_node_6a12) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a198(__p: *mut __tree_node_fa79) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1b9b(__p: *mut __tree_node_e1ab) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a002(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e70e(__p: *mut __tree_node_9cf2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8e5(__p: *mut __tree_node_43a7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b13d(__p: *mut __tree_node_f73a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a6e(
    __p: *mut __tree_node___value_type_usize_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_744c(__p: *mut __tree_node_5714) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_257a(__p: *mut __tree_node_66eb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fd4(__p: *mut __tree_node_b2bc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdde(__p: *mut __tree_node_8e5b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a2a(__p: *mut __tree_node_93b1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0da6(__p: *mut __tree_node_c255) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1830(__p: *mut __tree_node_bafa) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2990(__p: *mut __tree_node_117c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64a5(__p: *mut __tree_node_6270) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76c4(__p: *mut __tree_node_77c2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a253(__p: *mut __tree_node_81d7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82f3(__p: *mut __tree_node_adf4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a824(__p: *mut __tree_node_5033) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_547b(__p: *mut __tree_node_eb0c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0506(__p: *mut __tree_node_651f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b5ad(__p: *mut __tree_node_44d3) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e876(__p: *mut __tree_node_954c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdd0(__p: *mut __tree_node_73f1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce74(__p: *mut __tree_node_3bdf) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8fd5(__p: *mut __tree_node_ba8e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_be2a(__p: *mut __tree_node_5e68) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a0a6(__p: *mut __tree_node_a021) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a3d(__p: *mut __tree_node_3428) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_85f3(__p: *mut __tree_node_bd7b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa4f(__p: *mut __tree_node_47e4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fe1(__p: *mut __tree_node_2807) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_833c(__p: *mut __tree_node_d1cc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_610b(__p: *mut __tree_node_2cbb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6798(__p: *mut __tree_node_084e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_52e5(__p: *mut __tree_node_384f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_20a2(__p: *mut __tree_node_967c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8338(__p: *mut __tree_node_685b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c77a(__p: *mut __tree_node_00c2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_05f7(__p: *mut __tree_node_f711) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d6f4(__p: *mut __tree_node_e44b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a53(__p: *mut __tree_node_47d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4be3(__p: *mut __tree_node_d317) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f168(__p: *mut __tree_node_d506) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1444(__p: *mut __tree_node_8291) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0cd8(__p: *mut __tree_node_b09d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a6a6(__p: *mut __tree_node_bb96) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f893(__p: *mut __tree_node_8293) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5098(__p: *mut __tree_node_1af7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6d03(__p: *mut __tree_node_817c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d37d(__p: *mut __tree_node_97bc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f811(__p: *mut __tree_node_bc6c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d49(__p: *mut __tree_node_4a0d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7fe(__p: *mut __tree_node_daaa) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d4c(__p: *mut __tree_node_d314) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bbe0(__p: *mut __tree_node_a2d9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4ab5(__p: *mut __tree_node_9127) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aeba(__p: *mut __tree_node_e851) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5cc0(__p: *mut __tree_node_b6a4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_882b(__p: *mut __tree_node_2b94) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ab37(__p: *mut __tree_node_3e1f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ea1(__p: *mut __tree_node_020e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c22d(
    __p: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ef7(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4075(
    __p: *mut __tree_node_string_view_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f063(
    __p: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_908c(__p: *mut __tree_node_u32_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9485(__p: *mut __tree_node_usize_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f026(
    __p: *mut __tree_node_AddressRegion_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_163d(
    __p: *mut __tree_node_Builtin_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_da6c(
    __p: *mut __tree_node_ElementsKind_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1d31(
    __p: *mut __tree_node_Handle_SourceTextModule_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf66(
    __p: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aecd(
    __p: *mut __Cr___tree_node_Segment_void_ptr_b157e,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a5e(
    __p: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_adbb(
    __p: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ebe(
    __p: *mut __tree_node_Tagged_AccessorPair_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_459f(
    __p: *mut __tree_node_Variable_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_058e(
    __p: *mut __tree_node_Impl_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ee7(
    __p: *mut __tree_node_InstructionOperand_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_17c9(
    __p: *mut __tree_node_Candidate_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0081(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8da(
    __p: *mut __tree_node_Node_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdfc(
    __p: *mut __tree_node_RpoNumber_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b963(
    __p: *mut __tree_node_OpIndex_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_504b(
    __p: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddce___tree_node_BasicBlock_ptr_void_ptr_ptr_ref(
    __p: *mut __tree_node_BasicBlock_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a76c(
    __p: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2d0(
    __p: *mut __tree_node_PropertyKey_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d8b(
    __p: *mut __tree_node_ValueNode_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c804(
    __p: *mut __tree_node_String16_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_111f(
    __p: *mut __tree_node_void_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

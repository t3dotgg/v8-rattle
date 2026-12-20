// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId};
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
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
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__algorithm::unwrap_iter::{__rewrap_iter_usize_ptr_52c7, __unwrap_iter_usize_ptr_4586};
use crate::lib::__algorithm::unwrap_range::__Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr};
use crate::lib::__memory::allocator::{allocator_i8, allocator_pair_string_string, allocator_string, allocator_usize};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
};
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __Cr_shared_ptr_BackingStore_e6e27, shared_ptr_AsyncStackTrace,
    shared_ptr_Global_Value, shared_ptr_NativeModule, shared_ptr_SectionBuffer, shared_ptr_StackFrame,
    shared_ptr_V8DebuggerScript, weak_ptr_NativeModule,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::regex::{__state_i8, csub_match, ssub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::{Vector_const_i8, Vector_const_u8};
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, MoveOperands};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount;
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, Simd128ShuffleOp, SwitchOp_Case};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{FieldValuesTable_Snapshot, SnapshotTable_ValueType_Snapshot};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0cb1_Entry, ValueNumberingReducer_0d5c_Entry, ValueNumberingReducer_22df_Entry,
    ValueNumberingReducer_40e2_Entry, ValueNumberingReducer_490a_Entry, ValueNumberingReducer_5545_Entry,
    ValueNumberingReducer_584f_Entry, ValueNumberingReducer_5969_Entry, ValueNumberingReducer_5f26_Entry,
    ValueNumberingReducer_60ea_Entry, ValueNumberingReducer_6aca_Entry, ValueNumberingReducer_6f0a_Entry,
    ValueNumberingReducer_8925_Entry, ValueNumberingReducer_d082_Entry, ValueNumberingReducer_d617_Entry,
    ValueNumberingReducer_dc90_Entry, ValueNumberingReducer_ed69_Entry, ValueNumberingReducer_ee82_Entry,
    ValueNumberingReducer_eec5_Entry,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleAnalyzer_ShuffleWindow,
};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::copy::{
    __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_f0ef3,
    __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_fb422, copy_098b, copy_0bd4, copy_15f6, copy_18bd,
    copy_2585, copy_31bd, copy_424c, copy_48cd, copy_4f9f, copy_597b, copy_5dd7, copy_5e0c, copy_5f9e, copy_634e,
    copy_66c2, copy_6b8a, copy_70de, copy_73fa, copy_7dd0, copy_8829, copy_BasePage_ptr_ptr_cfca,
    copy_Flag_ptr_Flag_ptr, copy_WasmCode_ptr_ptr_b674, copy_a332, copy_a5da, copy_aa7b, copy_c77b,
    copy_const_CaseInfo_ptr_CaseInfo_ptr, copy_const_Node_ptr_ptr_Node_ptr_ptr, copy_const_Sample_ptr_Sample_ptr,
    copy_const_Type_ptr_Type_ptr, copy_const_f32_ptr_f32_ptr, copy_const_f64_ptr_f64_ptr, copy_const_fn_ptr_fn_ptr,
    copy_const_i32_ptr_i32_ptr, copy_const_i8_ptr_ptr_i8_ptr_ptr, copy_const_u32_ptr_u32_ptr, copy_const_u8_ptr_u8_ptr,
    copy_const_usize_ptr_usize_ptr, copy_d227, copy_dfdc, copy_f38a, copy_u8_ptr_u8_ptr,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114, __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2,
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646, __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_5ca1d,
    __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_b38d9, __Cr___in_out_result_Value_ptr_Value_ptr_1260b,
    __Cr___in_out_result_Value_ptr_Value_ptr_46cb2, __Cr___in_out_result_Value_ptr_Value_ptr_b78d5,
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a, __in_out_result_0344, __in_out_result_05d4, __in_out_result_0651,
    __in_out_result_0c40, __in_out_result_1101, __in_out_result_1449, __in_out_result_1551, __in_out_result_1bf5,
    __in_out_result_1cf1, __in_out_result_1fa1, __in_out_result_23f2, __in_out_result_2954, __in_out_result_2e7b,
    __in_out_result_3610, __in_out_result_3ac8, __in_out_result_4002, __in_out_result_46a3, __in_out_result_48d7,
    __in_out_result_4b61, __in_out_result_52bd, __in_out_result_537e, __in_out_result_5388, __in_out_result_53e1,
    __in_out_result_5443, __in_out_result_563d, __in_out_result_58a2, __in_out_result_5930, __in_out_result_5cf0,
    __in_out_result_6091, __in_out_result_60ae, __in_out_result_62d3, __in_out_result_654a, __in_out_result_6698,
    __in_out_result_6852, __in_out_result_7d04, __in_out_result_874e, __in_out_result_8b26, __in_out_result_91d0,
    __in_out_result_9373, __in_out_result_93d2, __in_out_result_CallTarget_ptr_CallTarget_ptr,
    __in_out_result_Case_ptr_Case_ptr, __in_out_result_DotCandidate_ptr_47ec, __in_out_result_Edge_ptr_Edge_ptr,
    __in_out_result_FrameSummary_ptr_993d, __in_out_result_Handle_Map_ptr_Handle_Map_ptr,
    __in_out_result_Instr_ptr_Instr_ptr, __in_out_result_Interval_ptr_Interval_ptr,
    __in_out_result_JsonProperty_ptr_814c, __in_out_result_Label_ptr_ptr_Label_ptr_ptr,
    __in_out_result_LeafNode_ptr_ptr_5660, __in_out_result_LeafNode_ptr_ptr_65d8,
    __in_out_result_LeafNode_ptr_ptr_81c8, __in_out_result_LeafNode_ptr_ptr_c1c5,
    __in_out_result_LeafNode_ptr_ptr_cc15, __in_out_result_LeafNode_ptr_ptr_dac5,
    __in_out_result_MachineType_ptr_MachineType_ptr, __in_out_result_MapRef_ptr_MapRef_ptr,
    __in_out_result_Move_ptr_Move_ptr, __in_out_result_Name_ptr_Name_ptr, __in_out_result_OpIndex_ptr_OpIndex_ptr,
    __in_out_result_ScriptData_ptr_ScriptData_ptr, __in_out_result_Slot_ptr_Slot_ptr,
    __in_out_result_Tagged_Map_ptr_Tagged_Map_ptr, __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr,
    __in_out_result_Type_ptr_Type_ptr, __in_out_result_V_Any_ptr_V_Any_ptr, __in_out_result_V_BigInt_ptr_V_BigInt_ptr,
    __in_out_result_V_Boolean_ptr_V_Boolean_ptr, __in_out_result_V_Float64_ptr_V_Float64_ptr,
    __in_out_result_V_HeapObject_ptr_2457, __in_out_result_V_Map_ptr_V_Map_ptr,
    __in_out_result_V_Number_ptr_V_Number_ptr, __in_out_result_V_Object_ptr_V_Object_ptr,
    __in_out_result_V_Smi_ptr_V_Smi_ptr, __in_out_result_V_String__ptr_V_String__ptr,
    __in_out_result_V_Word32_ptr_V_Word32_ptr, __in_out_result_V_Word64_ptr_V_Word64_ptr,
    __in_out_result_ValueType_ptr_ValueType_ptr, __in_out_result_a253, __in_out_result_a617, __in_out_result_ac8b,
    __in_out_result_b0c8, __in_out_result_b1dc, __in_out_result_bb83, __in_out_result_bbb5, __in_out_result_bf4b,
    __in_out_result_bool_ptr_bool_ptr, __in_out_result_c02b, __in_out_result_c0b7, __in_out_result_c0f1,
    __in_out_result_c592, __in_out_result_c888, __in_out_result_cb32, __in_out_result_cbe7, __in_out_result_ccca,
    __in_out_result_ce0b, __in_out_result_const_MapRef_ptr_MapRef_ptr, __in_out_result_const_OpIndex_ptr_OpIndex_ptr,
    __in_out_result_const_i32_ptr_i32_ptr, __in_out_result_d06c, __in_out_result_d19e, __in_out_result_d2db,
    __in_out_result_d73f, __in_out_result_d7aa, __in_out_result_d874, __in_out_result_dc2b, __in_out_result_e1c7,
    __in_out_result_e21d, __in_out_result_e688, __in_out_result_eae9, __in_out_result_f32_ptr_f32_ptr,
    __in_out_result_f64_ptr_f64_ptr, __in_out_result_f707, __in_out_result_f99d, __in_out_result_f9e1,
    __in_out_result_i32_ptr_i32_ptr, __in_out_result_i8_ptr_i8_ptr, __in_out_result_u32_ptr_u32_ptr,
    __in_out_result_u8_ptr_u8_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_00cf, __rewrap_iter_062a, __rewrap_iter_15bf, __rewrap_iter_2632, __rewrap_iter_2ce4,
    __rewrap_iter_2f0e, __rewrap_iter_31b1, __rewrap_iter_31ce, __rewrap_iter_357a, __rewrap_iter_36e6,
    __rewrap_iter_3815, __rewrap_iter_3a27, __rewrap_iter_3e35, __rewrap_iter_3f2a, __rewrap_iter_4d1f,
    __rewrap_iter_53ee, __rewrap_iter_597c, __rewrap_iter_5a8f, __rewrap_iter_623d, __rewrap_iter_6f99,
    __rewrap_iter_7088, __rewrap_iter_7cb4, __rewrap_iter_82e1, __rewrap_iter_8baa, __rewrap_iter_9337,
    __rewrap_iter_94b7, __rewrap_iter_9811, __rewrap_iter_9d3a, __rewrap_iter_9ede, __rewrap_iter_9ee9,
    __rewrap_iter_Allocation_ptr_f656, __rewrap_iter_BasePage_ptr_ptr_ff60, __rewrap_iter_CaseInfo_ptr_dc80,
    __rewrap_iter_Flag_ptr_dea8, __rewrap_iter_Node_ptr_ptr_c16f, __rewrap_iter_PatternItem_ptr_0582,
    __rewrap_iter_PatternMap_ptr_57e7, __rewrap_iter_PooledPage_ptr_348b, __rewrap_iter_Sample_ptr_450b,
    __rewrap_iter_String16_ptr_9081, __rewrap_iter_Type_ptr_3316, __rewrap_iter_ValueType_ptr_fa87,
    __rewrap_iter_Variable_ptr_ptr_8bc4, __rewrap_iter_WasmCode_ptr_ptr_4c24, __rewrap_iter_WasmExport_ptr_fc23,
    __rewrap_iter_a6dc, __rewrap_iter_bd01, __rewrap_iter_c20a, __rewrap_iter_c51d, __rewrap_iter_csub_match_ptr_395d,
    __rewrap_iter_d11b, __rewrap_iter_d376, __rewrap_iter_d445, __rewrap_iter_db7b, __rewrap_iter_e2ae,
    __rewrap_iter_ee44, __rewrap_iter_f32_ptr_f32_ptr_a995, __rewrap_iter_f5a9, __rewrap_iter_f64_ptr_f64_ptr_3aa2,
    __rewrap_iter_fea0, __rewrap_iter_ff96, __rewrap_iter_fn_ptr_fn_ptr_252e, __rewrap_iter_i32_ptr_i32_ptr_1eb3,
    __rewrap_iter_i8_ptr_ptr_c78d, __rewrap_iter_pair_i32_i32_ptr_41ac, __rewrap_iter_string_ptr_6f15,
    __rewrap_iter_u16_ptr_u16_ptr_246f, __rewrap_iter_u16_ptr_u16_ptr_6fdb, __rewrap_iter_u32_ptr_u32_ptr_7e41,
    __rewrap_iter_u8_ptr_u8_ptr_62e3, __rewrap_iter_vector_u8_ptr_7515, __unwrap_iter_0376, __unwrap_iter_06b2,
    __unwrap_iter_0f5d, __unwrap_iter_0fde, __unwrap_iter_2e9d, __unwrap_iter_3079, __unwrap_iter_35a2,
    __unwrap_iter_385b, __unwrap_iter_39e3, __unwrap_iter_3eaf, __unwrap_iter_41dc, __unwrap_iter_457d,
    __unwrap_iter_4acb, __unwrap_iter_4bb7, __unwrap_iter_4cc4, __unwrap_iter_6166, __unwrap_iter_65f1,
    __unwrap_iter_6876, __unwrap_iter_68b3, __unwrap_iter_6e8f, __unwrap_iter_712e, __unwrap_iter_7141,
    __unwrap_iter_75ac, __unwrap_iter_8bec, __unwrap_iter_90d9, __unwrap_iter_91af, __unwrap_iter_947a,
    __unwrap_iter_9796, __unwrap_iter_9c9f, __unwrap_iter_9eed, __unwrap_iter_Allocation_ptr_ffc3,
    __unwrap_iter_BasePage_ptr_ptr_bf0f, __unwrap_iter_CaseInfo_ptr_b7ad, __unwrap_iter_Flag_ptr_a122,
    __unwrap_iter_Node_ptr_ptr_d11b, __unwrap_iter_PatternItem_ptr_f20f, __unwrap_iter_PatternMap_ptr_6959,
    __unwrap_iter_PooledPage_ptr_956f, __unwrap_iter_Sample_ptr_ab8e, __unwrap_iter_String16_ptr_dce5,
    __unwrap_iter_Type_ptr_739d, __unwrap_iter_ValueType_ptr_e31a, __unwrap_iter_Variable_ptr_ptr_10aa,
    __unwrap_iter_WasmCode_ptr_ptr_5870, __unwrap_iter_WasmExport_ptr_a633, __unwrap_iter_b44a, __unwrap_iter_b65f,
    __unwrap_iter_b7e1, __unwrap_iter_bf74, __unwrap_iter_c1c3, __unwrap_iter_c9f4, __unwrap_iter_csub_match_ptr_d205,
    __unwrap_iter_d4d9, __unwrap_iter_d5ab, __unwrap_iter_e98a, __unwrap_iter_ecb8, __unwrap_iter_eeaa,
    __unwrap_iter_f32_ptr_c86e, __unwrap_iter_f64_ptr_78d3, __unwrap_iter_fa3b, __unwrap_iter_fc11,
    __unwrap_iter_fn_ptr_7af0, __unwrap_iter_i32_ptr_75bc, __unwrap_iter_i8_ptr_ptr_6b33,
    __unwrap_iter_pair_i32_i32_ptr_af68, __unwrap_iter_string_ptr_a0a5, __unwrap_iter_u16_ptr_cd74,
    __unwrap_iter_u16_ptr_e878, __unwrap_iter_u32_ptr_9efb, __unwrap_iter_u8_ptr_6b9a,
    __unwrap_iter_vector_u8_ptr_be19,
};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_1d9da,
    __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca, __unwrap_range_066b, __unwrap_range_0951,
    __unwrap_range_0acb, __unwrap_range_0b4f, __unwrap_range_1276, __unwrap_range_20fd, __unwrap_range_21a8,
    __unwrap_range_2450, __unwrap_range_28dd, __unwrap_range_2ae5, __unwrap_range_2c1e, __unwrap_range_2d6f,
    __unwrap_range_2da3, __unwrap_range_2e1b, __unwrap_range_30de, __unwrap_range_3cc8, __unwrap_range_4241,
    __unwrap_range_4374, __unwrap_range_4532, __unwrap_range_47ff, __unwrap_range_4ac5, __unwrap_range_4d35,
    __unwrap_range_56d9, __unwrap_range_58b3, __unwrap_range_5e81, __unwrap_range_65f5, __unwrap_range_6bf8,
    __unwrap_range_6c2d, __unwrap_range_6f35, __unwrap_range_70da, __unwrap_range_7f26, __unwrap_range_7f66,
    __unwrap_range_8d03, __unwrap_range_8da9, __unwrap_range_9129, __unwrap_range_93a3, __unwrap_range_96f8,
    __unwrap_range_98eb, __unwrap_range_99de, __unwrap_range_9b1f, __unwrap_range_9e2c,
    __unwrap_range_Flag_ptr_Flag_ptr, __unwrap_range_WasmCode_ptr_ptr_11f0, __unwrap_range_a07e, __unwrap_range_a12b,
    __unwrap_range_a5d4, __unwrap_range_ada3, __unwrap_range_af7c, __unwrap_range_afcf, __unwrap_range_b16a,
    __unwrap_range_b324, __unwrap_range_cbfd, __unwrap_range_cd51, __unwrap_range_ce35, __unwrap_range_cf40,
    __unwrap_range_cf50, __unwrap_range_const_Sample_ptr_fb76, __unwrap_range_const_Type_ptr_const_Type_ptr,
    __unwrap_range_const_f32_ptr_const_f32_ptr, __unwrap_range_const_f64_ptr_const_f64_ptr,
    __unwrap_range_const_fn_ptr_const_fn_ptr, __unwrap_range_const_i32_ptr_const_i32_ptr,
    __unwrap_range_const_i8_ptr_ptr_6af6, __unwrap_range_const_string_ptr_d7c9,
    __unwrap_range_const_u32_ptr_const_u32_ptr, __unwrap_range_const_u8_ptr_const_u8_ptr,
    __unwrap_range_const_usize_ptr_const_usize_ptr, __unwrap_range_d6cc, __unwrap_range_d8bc, __unwrap_range_db21,
    __unwrap_range_dbfa, __unwrap_range_dd83, __unwrap_range_deaf, __unwrap_range_e122, __unwrap_range_e1c0,
    __unwrap_range_e309, __unwrap_range_f78f, __unwrap_range_f98d, __unwrap_range_fa2d, __unwrap_range_fdb6,
    __unwrap_range_ffc9, __unwrap_range_i8_ptr_i8_ptr, __unwrap_range_u8_ptr_u8_ptr,
};
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_fc21, op_ne___hash_const_iterator_fc21_ref};
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr, op_eq_076d, op_eq_4abf, op_eq_6d72, op_eq_79b8, op_eq_8d87,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_961c9, __Cr___wrap_iter_const_Value_ptr_f3f47,
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_08f34,
    __Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_8cc0f, __wrap_iter_545b, __wrap_iter_6549,
    __wrap_iter_769d, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_const_OpIndex_ptr, __wrap_iter_const_ValueType_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
    op_eq___wrap_iter_const_OpIndex_ptr_ref, op_eq___wrap_iter_const_ValueType_ptr_ref,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_BasicBlock_ptr_573b6, __Cr_allocator_BasicBlock_ptr_c2c1c, __Cr_allocator_BreakLocation_33438,
    __Cr_allocator_BreakLocation_c2df6, __Cr_allocator_CallbackData_92c6a, __Cr_allocator_CallbackData_b32e3,
    __Cr_allocator_Chunk_1ecb3, __Cr_allocator_Chunk_35e99, __Cr_allocator_Chunk_3b87f, __Cr_allocator_Chunk_8f89b,
    __Cr_allocator_Declaration_6afc9, __Cr_allocator_Declaration_7de0e, __Cr_allocator_Edge_0b36a,
    __Cr_allocator_Edge_78ffc, __Cr_allocator_Entry_6c963, __Cr_allocator_Entry_f5b9f,
    __Cr_allocator_JsonContinuation_113fc, __Cr_allocator_JsonContinuation_82d90, __Cr_allocator_Node_ptr_1afdd,
    __Cr_allocator_Node_ptr_44b5c, __Cr_allocator_Node_ptr_7b282, __Cr_allocator_Node_ptr_b265c,
    __Cr_allocator_NormalPage_ptr_7e188, __Cr_allocator_NormalPage_ptr_d561b, __Cr_allocator_Segment_030b8,
    __Cr_allocator_Segment_15938, __Cr_allocator_Segment_396e8, __Cr_allocator_Segment_87a5c,
    __Cr_allocator_Segment_d2fd7, __Cr_allocator_Type_a33b9, __Cr_allocator_UnresolvedForwardRef_700a2,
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
    allocator_0d07, allocator_146d, allocator_1e21, allocator_1e5e, allocator_1ee2, allocator_20af, allocator_27b1,
    allocator_2dfd, allocator_2eef, allocator_3177, allocator_33a1, allocator_3b7b, allocator_47f1, allocator_49c8,
    allocator_49d4, allocator_5010, allocator_5d48, allocator_69af, allocator_70da, allocator_772a, allocator_788d,
    allocator_7958, allocator_7b3a, allocator_8015, allocator_8103, allocator_9153, allocator_92dc, allocator_93ac,
    allocator_9892, allocator_9b49, allocator_9d6e, allocator_AddressRegion, allocator_Allocation,
    allocator_AllocationObserverCounter, allocator_AllocationObserver_ptr, allocator_AllocationTraceNode_ptr,
    allocator_BackrefLocation, allocator_BasePage_ptr, allocator_BaselineCompilerTask, allocator_BigUnit,
    allocator_Block, allocator_Builtin, allocator_BuiltinDensitySlot, allocator_BytecodeArgument,
    allocator_BytecodeArgumentCheck, allocator_BytecodeArgumentMapping, allocator_CachedDebuggingCode,
    allocator_CanonicalTypeIndex, allocator_CaseInfo, allocator_Cluster_ptr, allocator_CodeCommentEntry,
    allocator_CodeEntryAndPosition, allocator_CodeEntry_ptr, allocator_CodeSpaceData, allocator_CompiledWasmModule,
    allocator_ConcurrentMajorSweeper, allocator_ConcurrentMinorSweeper, allocator_ContainerState,
    allocator_ContextChainElement, allocator_ContextWorklistPair, allocator_CoverageBlock, allocator_CoverageFunction,
    allocator_CoverageScript, allocator_CpuProfileDeoptFrame, allocator_CpuProfileDeoptInfo,
    allocator_CustomSectionOffset, allocator_DebugSymbols, allocator_DeferredCodeInfo_ptr,
    allocator_DeferredFinalizationJobData, allocator_DelayedEntry, allocator_DeserializationUnit,
    allocator_DictionaryValue_ptr, allocator_DirectHandleUnchecked_BigInt, allocator_DirectHandleUnchecked_HeapObject,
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
    allocator_HeapGraphEdge_ptr, allocator_HeapObjectAllocationTracker_ptr, allocator_HeapSnapshotTask_ptr,
    allocator_HeapStatsUpdate, allocator_InlinedFunctionHolder, allocator_InliningTree_ptr,
    allocator_InternalPropertyMirror, allocator_IsCompiledScope, allocator_Isolate_ptr, allocator_JSDispatchHandle,
    allocator_Job_ptr, allocator_JumpInfo, allocator_JumpTableInfoEntry, allocator_LabelInfo, allocator_LargePage_ptr,
    allocator_LazyDeoptInfo_ptr, allocator_LiftoffVarState, allocator_Line, allocator_Local,
    allocator_LocalUnchecked_Array, allocator_LocalUnchecked_Context, allocator_LocalUnchecked_Message,
    allocator_LocalUnchecked_Module, allocator_LocalUnchecked_Name, allocator_LocalUnchecked_Value,
    allocator_Local_Value, allocator_Locale, allocator_LogEventListener_ptr, allocator_LoopHeader,
    allocator_LoopUsedNodes, allocator_MachineRepresentation, allocator_MachineType, allocator_MarkingItem,
    allocator_MemoryRange, allocator_MemoryTraceEntry, allocator_MigrationObserver_ptr, allocator_ModuleTypeIndex,
    allocator_MoveListener_ptr, allocator_MoveOperands_ptr, allocator_MutablePage_ptr, allocator_NameMap,
    allocator_NewCompiledDataForCachedSfi, allocator_NodeBase_ptr, allocator_NonblockingPriorityUnit,
    allocator_NormalPageSpace_ptr, allocator_NumberFormatSpan, allocator_ObjectData, allocator_ObjectPosition,
    allocator_ObjectStatsEntry, allocator_PageMemoryRegion_ptr, allocator_PageStatistics, allocator_ParallelItem_ptr,
    allocator_Part, allocator_PatternData, allocator_PatternItem, allocator_PatternMap,
    allocator_PendingPhantomCallback, allocator_PerClientSafepointData, allocator_PinnedObjectEntry,
    allocator_PooledPage, allocator_PooledVirtualMemory, allocator_Position, allocator_PreFinalizer,
    allocator_PrivateMember, allocator_PrivatePropertyMirror, allocator_ProfileDescriptor, allocator_ProfileNode_ptr,
    allocator_PropertyMirror, allocator_ReadOnlyPage_ptr, allocator_RecGroup, allocator_RefTypeKind, allocator_Sample,
    allocator_Sampler_ptr, allocator_Scope_ptr, allocator_SerializableContext,
    allocator_SerializeEmbedderFieldsCallback, allocator_SharedFunctionInfoAndCount, allocator_SnapshotData_ptr,
    allocator_SourcePositionInfo, allocator_SourcePositionTuple, allocator_SourceScopeInfo, allocator_SourceScopeUse,
    allocator_SpaceStatistics, allocator_SpillSlotInfo, allocator_StackEntry, allocator_StackTraceDebugDetails,
    allocator_StartupData, allocator_StatsScope_ptr, allocator_Stream, allocator_String16, allocator_SweptPageState,
    allocator_TaggedImpl_1_usize, allocator_Tagged_Context, allocator_Tagged_HeapObject, allocator_Tagged_Object,
    allocator_Tagged_SharedFunctionInfo, allocator_Tagged_WeakArrayList, allocator_TimeInterval,
    allocator_TracedNodeBlock_ptr, allocator_TrustedPointerRegistryEntry, allocator_TrustedPointerTableEntry_ptr,
    allocator_TypeDefinition, allocator_TypedSlot, allocator_UnicodeString, allocator_UniqueArray_i8,
    allocator_UnpublishedWasmCode, allocator_V8StackFrame, allocator_V8StackTraceId, allocator_ValueToMaterialize,
    allocator_ValueType, allocator_Vector_const_i8, allocator_VirtualMemory, allocator_VirtualObject_ptr,
    allocator_WasmCode_ptr, allocator_WasmCompilationResult, allocator_WasmCompilationUnit, allocator_WasmDataSegment,
    allocator_WasmElemSegment, allocator_WasmExport, allocator_WasmFunction, allocator_WasmFunctionBuilder_ptr,
    allocator_WasmGlobal, allocator_WasmImport, allocator_WasmInitExpr, allocator_WasmMemory,
    allocator_WasmStringRefLiteral, allocator_WasmTable, allocator_WasmTag, allocator_WeakScriptHandle,
    allocator_WellKnownImport, allocator_WireBytesRef, allocator_WorkerThread_ptr, allocator_Zone_ptr,
    allocator___state_i8, allocator_a281, allocator_aa64, allocator_ab11, allocator_b6a8, allocator_c117,
    allocator_c62f, allocator_const_CompilationDependency_ptr, allocator_const_CpuProfileNode_ptr,
    allocator_const_HeapObjectHeader_ptr, allocator_const_NodeBase_ptr, allocator_const_ProfileNode_ptr,
    allocator_const_VirtualObject_ptr, allocator_const_i8_ptr, allocator_csub_match, allocator_d52f, allocator_e3ab,
    allocator_e81d, allocator_f089, allocator_f32, allocator_f3a6, allocator_f53f, allocator_f636, allocator_f64,
    allocator_f648, allocator_fdf7, allocator_fn, allocator_i32, allocator_i8_ptr, allocator_isize, allocator_iterator,
    allocator_line_info_t, allocator_pair_Global_Context_const_i8_ptr, allocator_pair_Handle_Object_Handle_Object,
    allocator_pair_JSDispatchHandle_u16, allocator_pair_VariableProxy_ptr_i32,
    allocator_pair_Variable_ptr_Variable_ptr, allocator_pair_const_i8_ptr_i32, allocator_pair_i32_Label_ptr,
    allocator_pair_i32_String16, allocator_pair_i32_ValueNode_ptr, allocator_pair_i32_i32, allocator_pair_i32_usize,
    allocator_pair_i8_i8, allocator_pair_span_const_u8_span_const_u8, allocator_pair_string_f64,
    allocator_pair_u32_CallTargetVector, allocator_pair_u32_WellKnownImport, allocator_pair_u32_u32,
    allocator_pair_u32_u8, allocator_pair_usize_NormalPage_ptr, allocator_pair_usize_const_i8_ptr,
    allocator_pair_usize_u32, allocator_pair_usize_usize, allocator_shared_ptr_AsyncStackTrace,
    allocator_shared_ptr_Global_Value, allocator_shared_ptr_NativeModule, allocator_shared_ptr_SectionBuffer,
    allocator_shared_ptr_StackFrame, allocator_shared_ptr_V8DebuggerScript, allocator_span_const_i8,
    allocator_ssub_match, allocator_string_view, allocator_tuple_Flag_ptr_Flag_ptr, allocator_tuple_u32_u32_u32,
    allocator_u32, allocator_u8, allocator_unique_ptr_AsyncCompileJob, allocator_unique_ptr_BaseSpace,
    allocator_unique_ptr_BlockVector, allocator_unique_ptr_BreakLocation, allocator_unique_ptr_CallArgument,
    allocator_unique_ptr_CoverageRange, allocator_unique_ptr_CpuProfile, allocator_unique_ptr_DebugSymbols,
    allocator_unique_ptr_EntryPreview, allocator_unique_ptr_Evacuator, allocator_unique_ptr_FunctionCoverage,
    allocator_unique_ptr_HeapSnapshot, allocator_unique_ptr_Inspectable, allocator_unique_ptr_Location,
    allocator_unique_ptr_LocationRange, allocator_unique_ptr_Node, allocator_unique_ptr_ParallelItem,
    allocator_unique_ptr_PositionTickInfo, allocator_unique_ptr_ProfileNode, allocator_unique_ptr_PropertyDescriptor,
    allocator_unique_ptr_PropertyPreview, allocator_unique_ptr_QueueImpl, allocator_unique_ptr_RemoteObject,
    allocator_unique_ptr_ResolvedBreakpoint, allocator_unique_ptr_Scavenger, allocator_unique_ptr_Scope,
    allocator_unique_ptr_ScriptCoverage, allocator_unique_ptr_ScriptPosition, allocator_unique_ptr_StackMemory,
    allocator_unique_ptr_Task, allocator_unique_ptr_TaskState, allocator_unique_ptr_TraceBufferChunk,
    allocator_unique_ptr_UpdatingItem, allocator_unique_ptr_V8DebuggerScript, allocator_unique_ptr_Value,
    allocator_unique_ptr_WasmCode, allocator_unique_ptr_WorkerThread, allocator_unique_ptr_i8_array,
    allocator_usize_ptr, allocator_vector_Part, allocator_vector_ValueType, allocator_vector_u8, allocator_void_ptr,
    allocator_weak_ptr_NativeModule,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Chunk_8fea3, __Cr_allocator_traits_allocator_Chunk_a11ac,
    __Cr_allocator_traits_allocator_Chunk_d3b97, __Cr_allocator_traits_allocator_Entry_384f0,
    __Cr_allocator_traits_allocator_JsonContinuation_050f1, __Cr_allocator_traits_allocator_JsonContinuation_29ba2,
    __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f, __Cr_allocator_traits_allocator_u16_64007,
    allocator_traits_07ac, allocator_traits_19f4, allocator_traits_1d0a, allocator_traits_2752, allocator_traits_2b02,
    allocator_traits_2ca2, allocator_traits_6658, allocator_traits_allocator_CachedDebuggingCode,
    allocator_traits_allocator_CodeCommentEntry, allocator_traits_allocator_CompiledWasmModule,
    allocator_traits_allocator_ContextChainElement, allocator_traits_allocator_ContextWorklistPair,
    allocator_traits_allocator_CoverageFunction, allocator_traits_allocator_CoverageScript,
    allocator_traits_allocator_CpuProfileDeoptInfo, allocator_traits_allocator_DelayedEntry,
    allocator_traits_allocator_DeserializationUnit, allocator_traits_allocator_DisassemblyChunk,
    allocator_traits_allocator_EntryBuilder, allocator_traits_allocator_EntryMirror,
    allocator_traits_allocator_ExportData, allocator_traits_allocator_Global_ArrayBuffer,
    allocator_traits_allocator_Global_Object, allocator_traits_allocator_Global_Script,
    allocator_traits_allocator_Global_String_, allocator_traits_allocator_InternalPropertyMirror,
    allocator_traits_allocator_Local, allocator_traits_allocator_Locale, allocator_traits_allocator_LoopUsedNodes,
    allocator_traits_allocator_NameMap, allocator_traits_allocator_PageStatistics, allocator_traits_allocator_Part,
    allocator_traits_allocator_PatternData, allocator_traits_allocator_PatternItem,
    allocator_traits_allocator_PatternMap, allocator_traits_allocator_PerClientSafepointData,
    allocator_traits_allocator_PooledPage, allocator_traits_allocator_PooledVirtualMemory,
    allocator_traits_allocator_PrivatePropertyMirror, allocator_traits_allocator_ProfileDescriptor,
    allocator_traits_allocator_PropertyMirror, allocator_traits_allocator_SpaceStatistics,
    allocator_traits_allocator_StackTraceDebugDetails, allocator_traits_allocator_String16,
    allocator_traits_allocator_SweptPageState, allocator_traits_allocator_UnicodeString,
    allocator_traits_allocator_UniqueArray_i8, allocator_traits_allocator_UnpublishedWasmCode,
    allocator_traits_allocator_V8StackTraceId, allocator_traits_allocator_VirtualMemory,
    allocator_traits_allocator_WasmCompilationResult, allocator_traits_allocator_WeakScriptHandle,
    allocator_traits_allocator___state_i8, allocator_traits_allocator_csub_match, allocator_traits_allocator_i32,
    allocator_traits_allocator_pair_i32_String16, allocator_traits_allocator_pair_i32_i32,
    allocator_traits_allocator_shared_ptr_StackFrame, allocator_traits_allocator_ssub_match,
    allocator_traits_allocator_u8, allocator_traits_allocator_unique_ptr_Task,
    allocator_traits_allocator_vector_ValueType, allocator_traits_allocator_vector_u8, allocator_traits_b77f,
    allocator_traits_b8eb, allocator_traits_d554, allocator_traits_d8cd, allocator_traits_dc40, allocator_traits_dddd,
    allocator_traits_df62, allocator_traits_e46d, allocator_traits_e89c, allocator_traits_ece8, allocator_traits_ee6d,
    allocator_traits_f46d,
};
use crate::src::copies::lib::__memory::destroy::{
    __allocator_destroy_0358, __allocator_destroy_06ea, __allocator_destroy_083f, __allocator_destroy_0e04,
    __allocator_destroy_1c11, __allocator_destroy_1dcd, __allocator_destroy_201a, __allocator_destroy_2346,
    __allocator_destroy_271a, __allocator_destroy_30dd, __allocator_destroy_3528, __allocator_destroy_35bf,
    __allocator_destroy_386a, __allocator_destroy_3bba, __allocator_destroy_4381, __allocator_destroy_43b8,
    __allocator_destroy_455e, __allocator_destroy_4a14, __allocator_destroy_5394, __allocator_destroy_5752,
    __allocator_destroy_5dec, __allocator_destroy_6829, __allocator_destroy_6a66, __allocator_destroy_6c2e,
    __allocator_destroy_6f18, __allocator_destroy_6f8c, __allocator_destroy_8226, __allocator_destroy_874b,
    __allocator_destroy_8837, __allocator_destroy_8e49, __allocator_destroy_8e67, __allocator_destroy_9aaa,
    __allocator_destroy_9fd7, __allocator_destroy_a53f, __allocator_destroy_a797, __allocator_destroy_a851,
    __allocator_destroy_a938, __allocator_destroy_ab7d, __allocator_destroy_ae90,
    __allocator_destroy_allocator_Chunk_08ee, __allocator_destroy_allocator_Chunk_cfd3,
    __allocator_destroy_allocator_Chunk_d555, __allocator_destroy_allocator_Entry_ff4c,
    __allocator_destroy_allocator_Local_137a, __allocator_destroy_allocator_Locale_2c25,
    __allocator_destroy_allocator_Part_Part_ptr_Part_ptr, __allocator_destroy_b9b0, __allocator_destroy_c086,
    __allocator_destroy_c097, __allocator_destroy_c882, __allocator_destroy_d075, __allocator_destroy_eb28,
    __allocator_destroy_efc1, __allocator_destroy_f124, __allocator_destroy_f511, __allocator_destroy_faca,
    __allocator_destroy_ff9b,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232,
    __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_ef8f3, __Cr___to_address_Block_Block_ptr_141_69692,
    __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55,
    __Cr___to_address_BreakLocation_BreakLocation_ptr_141_4bdaa,
    __Cr___to_address_CallbackData_CallbackData_ptr_141_06675,
    __Cr___to_address_CallbackData_CallbackData_ptr_141_72738, __Cr___to_address_Chunk_Chunk_ptr_141_24a73,
    __Cr___to_address_Chunk_Chunk_ptr_141_92395, __Cr___to_address_Chunk_Chunk_ptr_141_92ffa,
    __Cr___to_address_Chunk_Chunk_ptr_141_ea4e3, __Cr___to_address_Declaration_Declaration_ptr_141_79255,
    __Cr___to_address_Declaration_Declaration_ptr_141_e7150, __Cr___to_address_Edge_Edge_ptr_141_b0d5f,
    __Cr___to_address_Edge_Edge_ptr_141_fd950, __Cr___to_address_Entry_Entry_ptr_141_2b1d2,
    __Cr___to_address_Entry_Entry_ptr_141_3e5c4, __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_5931c,
    __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_bab23,
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d,
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_f0b38,
    __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc,
    __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_896d2, __Cr___to_address_Segment_Segment_ptr_141_1ee5c,
    __Cr___to_address_Segment_Segment_ptr_141_3c0c2, __Cr___to_address_Segment_Segment_ptr_141_afd3b,
    __Cr___to_address_Segment_Segment_ptr_141_c4819, __Cr___to_address_Segment_Segment_ptr_141_df809,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_b75e2,
    __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_658ca,
    __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_cc236,
    __Cr___to_address_Value_Value_ptr_141_8056b, __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7,
    __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_fe9fd,
    __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c, __Cr___to_address_i8_i8_ptr_141_45058,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e,
    __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_7672b,
    __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_e6d65,
    __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd,
    __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b,
    __Cr___to_address_u16_u16_ptr_141_82f08, __Cr___to_address_u16_u16_ptr_141_9f086,
    __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_960ad,
    __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_b84ee,
    __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_a599b,
    __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_c6f73,
    __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_c0f43,
    __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_e40bf, __to_address_0238,
    __to_address_03e4, __to_address_045b, __to_address_0892, __to_address_0f3c, __to_address_1e94, __to_address_226a,
    __to_address_25a6, __to_address_276a, __to_address_2b23, __to_address_33dd, __to_address_3615, __to_address_36ee,
    __to_address_4168, __to_address_4a55, __to_address_5240, __to_address_58d2, __to_address_5a2a, __to_address_5b60,
    __to_address_5c79, __to_address_5f7c, __to_address_713c, __to_address_7822, __to_address_7a56, __to_address_7d77,
    __to_address_8927, __to_address_8f36, __to_address_9a5c, __to_address_9e61, __to_address_AddressRegion,
    __to_address_Allocation, __to_address_AllocationObserverCounter, __to_address_AllocationObserver_ptr,
    __to_address_AllocationTraceNode_ptr, __to_address_BackrefLocation, __to_address_BasePage_ptr,
    __to_address_BaselineCompilerTask, __to_address_BigUnit, __to_address_Builtin, __to_address_BuiltinDensitySlot,
    __to_address_BytecodeArgument, __to_address_BytecodeArgumentCheck, __to_address_BytecodeArgumentMapping,
    __to_address_CachedDebuggingCode, __to_address_CanonicalTypeIndex, __to_address_Cluster_ptr,
    __to_address_CodeCommentEntry, __to_address_CodeEntryAndPosition, __to_address_CodeEntry_ptr,
    __to_address_CodeSpaceData, __to_address_CompiledWasmModule, __to_address_ConcurrentMajorSweeper,
    __to_address_ConcurrentMinorSweeper, __to_address_ContainerState, __to_address_ContextChainElement,
    __to_address_ContextWorklistPair, __to_address_CoverageBlock, __to_address_CoverageFunction,
    __to_address_CoverageScript, __to_address_CpuProfileDeoptFrame, __to_address_CpuProfileDeoptInfo,
    __to_address_CustomSectionOffset, __to_address_DebugSymbols, __to_address_DeferredCodeInfo_ptr,
    __to_address_DeferredFinalizationJobData, __to_address_DelayedEntry, __to_address_DeserializationUnit,
    __to_address_DictionaryValue_ptr, __to_address_DirectHandleUnchecked_BigInt,
    __to_address_DirectHandleUnchecked_HeapObject, __to_address_DirectHandleUnchecked_JSPromise,
    __to_address_DirectHandleUnchecked_JSReceiver, __to_address_DirectHandleUnchecked_Map,
    __to_address_DirectHandleUnchecked_Object, __to_address_DirectHandleUnchecked_Script,
    __to_address_DirectHandleUnchecked_String_, __to_address_DisassemblyChunk, __to_address_EagerDeoptInfo_ptr,
    __to_address_ElementsKind, __to_address_EntryBuilder, __to_address_EntryInfo, __to_address_EntryMirror,
    __to_address_EntrySourceLocation, __to_address_EnvelopeEncoder, __to_address_ExportData,
    __to_address_ExternalPointerRegistryEntry, __to_address_ExternalPointerSlot, __to_address_Flag_ptr,
    __to_address_FunctionInfo_ptr, __to_address_FunctionLiteral_ptr, __to_address_GeneratorSplitEdge,
    __to_address_GlobalTraceEntry, __to_address_Global_ArrayBuffer, __to_address_Global_Object,
    __to_address_Global_Script, __to_address_Global_String_, __to_address_Handle_BytecodeArray,
    __to_address_Handle_Code, __to_address_Handle_HeapObject, __to_address_Handle_JSFunction,
    __to_address_Handle_JSObject, __to_address_Handle_JSTypedArray, __to_address_Handle_NativeContext,
    __to_address_Handle_Object, __to_address_Handle_PrototypeInfo, __to_address_Handle_ScopeInfo,
    __to_address_Handle_Script, __to_address_Handle_SharedFunctionInfo, __to_address_HeapBase_ptr,
    __to_address_HeapGraphEdge_ptr, __to_address_HeapObjectAllocationTracker_ptr, __to_address_HeapSnapshotTask_ptr,
    __to_address_HeapStatsUpdate, __to_address_InlinedFunctionHolder, __to_address_InliningTree_ptr,
    __to_address_InternalPropertyMirror, __to_address_IsCompiledScope, __to_address_Isolate_ptr,
    __to_address_JSDispatchHandle, __to_address_Job_ptr, __to_address_JumpInfo, __to_address_JumpTableInfoEntry,
    __to_address_LabelInfo, __to_address_LargePage_ptr, __to_address_LazyDeoptInfo_ptr, __to_address_Line,
    __to_address_Local, __to_address_LocalUnchecked_Array, __to_address_LocalUnchecked_Context,
    __to_address_LocalUnchecked_Message, __to_address_LocalUnchecked_Module, __to_address_LocalUnchecked_Name,
    __to_address_LocalUnchecked_Value, __to_address_Local_Value, __to_address_Locale,
    __to_address_LogEventListener_ptr, __to_address_LoopHeader, __to_address_LoopUsedNodes, __to_address_MachineType,
    __to_address_MarkingItem, __to_address_MemoryRange, __to_address_MemoryTraceEntry,
    __to_address_MigrationObserver_ptr, __to_address_ModuleTypeIndex, __to_address_MoveListener_ptr,
    __to_address_MoveOperands_ptr, __to_address_MutablePage_ptr, __to_address_NameMap,
    __to_address_NewCompiledDataForCachedSfi, __to_address_NodeBase_ptr, __to_address_NonblockingPriorityUnit,
    __to_address_NormalPageSpace_ptr, __to_address_NumberFormatSpan, __to_address_ObjectData,
    __to_address_ObjectPosition, __to_address_ObjectStatsEntry, __to_address_PageMemoryRegion_ptr,
    __to_address_PageStatistics, __to_address_ParallelItem_ptr, __to_address_Part, __to_address_PatternData,
    __to_address_PatternItem, __to_address_PatternMap, __to_address_PendingPhantomCallback,
    __to_address_PerClientSafepointData, __to_address_PinnedObjectEntry, __to_address_PooledPage,
    __to_address_PooledVirtualMemory, __to_address_Position, __to_address_PreFinalizer, __to_address_PrivateMember,
    __to_address_PrivatePropertyMirror, __to_address_ProfileDescriptor, __to_address_ProfileNode_ptr,
    __to_address_PropertyMirror, __to_address_ReadOnlyPage_ptr, __to_address_RecGroup, __to_address_RefTypeKind,
    __to_address_Sample, __to_address_Sampler_ptr, __to_address_Scope_ptr, __to_address_SerializableContext,
    __to_address_SerializeEmbedderFieldsCallback, __to_address_SharedFunctionInfoAndCount,
    __to_address_SourcePositionInfo, __to_address_SourcePositionTuple, __to_address_SourceScopeInfo,
    __to_address_SourceScopeUse, __to_address_SpaceStatistics, __to_address_SpillSlotInfo, __to_address_StackEntry,
    __to_address_StackTraceDebugDetails, __to_address_StartupData, __to_address_StatsScope_ptr, __to_address_Stream,
    __to_address_String16, __to_address_SweptPageState, __to_address_TaggedImpl_1_usize, __to_address_Tagged_Context,
    __to_address_Tagged_HeapObject, __to_address_Tagged_Object, __to_address_Tagged_SharedFunctionInfo,
    __to_address_Tagged_WeakArrayList, __to_address_TimeInterval, __to_address_TracedNodeBlock_ptr,
    __to_address_TrustedPointerRegistryEntry, __to_address_TrustedPointerTableEntry_ptr, __to_address_TypeDefinition,
    __to_address_TypedSlot, __to_address_UnicodeString, __to_address_UniqueArray_i8, __to_address_UnpublishedWasmCode,
    __to_address_V8StackFrame, __to_address_V8StackTraceId, __to_address_ValueToMaterialize, __to_address_ValueType,
    __to_address_Vector_const_i8, __to_address_VirtualMemory, __to_address_VirtualObject_ptr,
    __to_address_WasmCode_ptr, __to_address_WasmCompilationResult, __to_address_WasmCompilationUnit,
    __to_address_WasmDataSegment, __to_address_WasmElemSegment, __to_address_WasmExport, __to_address_WasmFunction,
    __to_address_WasmFunctionBuilder_ptr, __to_address_WasmGlobal, __to_address_WasmImport, __to_address_WasmInitExpr,
    __to_address_WasmMemory, __to_address_WasmStringRefLiteral, __to_address_WasmTable, __to_address_WasmTag,
    __to_address_WeakScriptHandle, __to_address_WellKnownImport, __to_address_WireBytesRef,
    __to_address_WorkerThread_ptr, __to_address_Zone_ptr, __to_address___state_i8, __to_address_a20a,
    __to_address_a4a9, __to_address_b60b, __to_address_bb9e, __to_address_bfab, __to_address_c41a,
    __to_address_const_CompilationDependency_ptr, __to_address_const_CpuProfileNode_ptr,
    __to_address_const_NodeBase_ptr, __to_address_const_ProfileNode_ptr, __to_address_const_VirtualObject_ptr,
    __to_address_csub_match, __to_address_d19d, __to_address_db7f, __to_address_dca7, __to_address_de70,
    __to_address_e059, __to_address_eb68, __to_address_f272, __to_address_f2be, __to_address_f32, __to_address_f35d,
    __to_address_f64, __to_address_f6ae, __to_address_fa90, __to_address_fb25, __to_address_fn, __to_address_i32,
    __to_address_i8_ptr, __to_address_isize, __to_address_iterator, __to_address_line_info_t,
    __to_address_pair_Global_Context_const_i8_ptr, __to_address_pair_Handle_Object_Handle_Object,
    __to_address_pair_JSDispatchHandle_u16, __to_address_pair_VariableProxy_ptr_i32,
    __to_address_pair_Variable_ptr_Variable_ptr, __to_address_pair_const_i8_ptr_i32, __to_address_pair_i32_Label_ptr,
    __to_address_pair_i32_String16, __to_address_pair_i32_ValueNode_ptr, __to_address_pair_i32_i32,
    __to_address_pair_i32_usize, __to_address_pair_i8_i8, __to_address_pair_span_const_u8_span_const_u8,
    __to_address_pair_string_f64, __to_address_pair_string_string, __to_address_pair_u32_CallTargetVector,
    __to_address_pair_u32_WellKnownImport, __to_address_pair_u32_u32, __to_address_pair_u32_u8,
    __to_address_pair_usize_NormalPage_ptr, __to_address_pair_usize_const_i8_ptr, __to_address_pair_usize_u32,
    __to_address_pair_usize_usize, __to_address_shared_ptr_AsyncStackTrace, __to_address_shared_ptr_Global_Value,
    __to_address_shared_ptr_NativeModule, __to_address_shared_ptr_SectionBuffer, __to_address_shared_ptr_StackFrame,
    __to_address_shared_ptr_V8DebuggerScript, __to_address_span_const_i8, __to_address_ssub_match, __to_address_string,
    __to_address_string_view, __to_address_tuple_Flag_ptr_Flag_ptr, __to_address_tuple_u32_u32_u32, __to_address_u32,
    __to_address_u8, __to_address_unique_ptr_AsyncCompileJob, __to_address_unique_ptr_BaseSpace,
    __to_address_unique_ptr_BlockVector, __to_address_unique_ptr_BreakLocation, __to_address_unique_ptr_CallArgument,
    __to_address_unique_ptr_CoverageRange, __to_address_unique_ptr_CpuProfile, __to_address_unique_ptr_DebugSymbols,
    __to_address_unique_ptr_EntryPreview, __to_address_unique_ptr_Evacuator, __to_address_unique_ptr_FunctionCoverage,
    __to_address_unique_ptr_HeapSnapshot, __to_address_unique_ptr_Inspectable, __to_address_unique_ptr_Location,
    __to_address_unique_ptr_LocationRange, __to_address_unique_ptr_Node, __to_address_unique_ptr_ParallelItem,
    __to_address_unique_ptr_PositionTickInfo, __to_address_unique_ptr_ProfileNode,
    __to_address_unique_ptr_PropertyDescriptor, __to_address_unique_ptr_PropertyPreview,
    __to_address_unique_ptr_QueueImpl, __to_address_unique_ptr_RemoteObject,
    __to_address_unique_ptr_ResolvedBreakpoint, __to_address_unique_ptr_Scavenger, __to_address_unique_ptr_Scope,
    __to_address_unique_ptr_ScriptCoverage, __to_address_unique_ptr_ScriptPosition,
    __to_address_unique_ptr_StackMemory, __to_address_unique_ptr_Task, __to_address_unique_ptr_TaskState,
    __to_address_unique_ptr_TraceBufferChunk, __to_address_unique_ptr_UpdatingItem,
    __to_address_unique_ptr_V8DebuggerScript, __to_address_unique_ptr_Value, __to_address_unique_ptr_WasmCode,
    __to_address_unique_ptr_WorkerThread, __to_address_unique_ptr_i8_array, __to_address_usize_ptr,
    __to_address_vector_Part, __to_address_vector_ValueType, __to_address_vector_u8, __to_address_void_ptr,
    __to_address_weak_ptr_NativeModule,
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
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode, unique_ptr_WorkerThread,
    unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::{__tree_const_iterator_i32_50d3, op_ne___tree_const_iterator_i32_50d3_ref};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_01af0, __Cr___exception_guard_noexceptions_Lambda_020ed,
    __Cr___exception_guard_noexceptions_Lambda_027c1, __Cr___exception_guard_noexceptions_Lambda_04824,
    __Cr___exception_guard_noexceptions_Lambda_079f7, __Cr___exception_guard_noexceptions_Lambda_0d831,
    __Cr___exception_guard_noexceptions_Lambda_0f3b8, __Cr___exception_guard_noexceptions_Lambda_0f590,
    __Cr___exception_guard_noexceptions_Lambda_0f611, __Cr___exception_guard_noexceptions_Lambda_1008b,
    __Cr___exception_guard_noexceptions_Lambda_101cd, __Cr___exception_guard_noexceptions_Lambda_10699,
    __Cr___exception_guard_noexceptions_Lambda_119a5, __Cr___exception_guard_noexceptions_Lambda_11f34,
    __Cr___exception_guard_noexceptions_Lambda_13bfe, __Cr___exception_guard_noexceptions_Lambda_1508f,
    __Cr___exception_guard_noexceptions_Lambda_15521, __Cr___exception_guard_noexceptions_Lambda_156df,
    __Cr___exception_guard_noexceptions_Lambda_15e14, __Cr___exception_guard_noexceptions_Lambda_175fa,
    __Cr___exception_guard_noexceptions_Lambda_17d14, __Cr___exception_guard_noexceptions_Lambda_18237,
    __Cr___exception_guard_noexceptions_Lambda_192be, __Cr___exception_guard_noexceptions_Lambda_1f674,
    __Cr___exception_guard_noexceptions_Lambda_25334, __Cr___exception_guard_noexceptions_Lambda_269ce,
    __Cr___exception_guard_noexceptions_Lambda_26b3d, __Cr___exception_guard_noexceptions_Lambda_2770f,
    __Cr___exception_guard_noexceptions_Lambda_27f0f, __Cr___exception_guard_noexceptions_Lambda_2a07d,
    __Cr___exception_guard_noexceptions_Lambda_2a86f, __Cr___exception_guard_noexceptions_Lambda_2eb8a,
    __Cr___exception_guard_noexceptions_Lambda_3173b, __Cr___exception_guard_noexceptions_Lambda_321bb,
    __Cr___exception_guard_noexceptions_Lambda_35a7a, __Cr___exception_guard_noexceptions_Lambda_3616c,
    __Cr___exception_guard_noexceptions_Lambda_3668b, __Cr___exception_guard_noexceptions_Lambda_36a82,
    __Cr___exception_guard_noexceptions_Lambda_36dca, __Cr___exception_guard_noexceptions_Lambda_37528,
    __Cr___exception_guard_noexceptions_Lambda_38a4b, __Cr___exception_guard_noexceptions_Lambda_393c1,
    __Cr___exception_guard_noexceptions_Lambda_3a16c, __Cr___exception_guard_noexceptions_Lambda_3a1f7,
    __Cr___exception_guard_noexceptions_Lambda_3b8f5, __Cr___exception_guard_noexceptions_Lambda_3c775,
    __Cr___exception_guard_noexceptions_Lambda_3e812, __Cr___exception_guard_noexceptions_Lambda_3f34a,
    __Cr___exception_guard_noexceptions_Lambda_42424, __Cr___exception_guard_noexceptions_Lambda_43616,
    __Cr___exception_guard_noexceptions_Lambda_448b7, __Cr___exception_guard_noexceptions_Lambda_44b9f,
    __Cr___exception_guard_noexceptions_Lambda_4704c, __Cr___exception_guard_noexceptions_Lambda_47306,
    __Cr___exception_guard_noexceptions_Lambda_47a94, __Cr___exception_guard_noexceptions_Lambda_47f1c,
    __Cr___exception_guard_noexceptions_Lambda_48464, __Cr___exception_guard_noexceptions_Lambda_49605,
    __Cr___exception_guard_noexceptions_Lambda_4a609, __Cr___exception_guard_noexceptions_Lambda_4a6f9,
    __Cr___exception_guard_noexceptions_Lambda_4c065, __Cr___exception_guard_noexceptions_Lambda_4e4d8,
    __Cr___exception_guard_noexceptions_Lambda_4f5a3, __Cr___exception_guard_noexceptions_Lambda_51a01,
    __Cr___exception_guard_noexceptions_Lambda_52af6, __Cr___exception_guard_noexceptions_Lambda_53c37,
    __Cr___exception_guard_noexceptions_Lambda_54b9c, __Cr___exception_guard_noexceptions_Lambda_54f7b,
    __Cr___exception_guard_noexceptions_Lambda_5626e, __Cr___exception_guard_noexceptions_Lambda_567b1,
    __Cr___exception_guard_noexceptions_Lambda_571ef, __Cr___exception_guard_noexceptions_Lambda_575c8,
    __Cr___exception_guard_noexceptions_Lambda_58c26, __Cr___exception_guard_noexceptions_Lambda_5909f,
    __Cr___exception_guard_noexceptions_Lambda_5a386, __Cr___exception_guard_noexceptions_Lambda_5ac33,
    __Cr___exception_guard_noexceptions_Lambda_5c93f, __Cr___exception_guard_noexceptions_Lambda_60af0,
    __Cr___exception_guard_noexceptions_Lambda_62ce1, __Cr___exception_guard_noexceptions_Lambda_640d7,
    __Cr___exception_guard_noexceptions_Lambda_647ea, __Cr___exception_guard_noexceptions_Lambda_664bb,
    __Cr___exception_guard_noexceptions_Lambda_66519, __Cr___exception_guard_noexceptions_Lambda_67824,
    __Cr___exception_guard_noexceptions_Lambda_69049, __Cr___exception_guard_noexceptions_Lambda_6ba94,
    __Cr___exception_guard_noexceptions_Lambda_6d048, __Cr___exception_guard_noexceptions_Lambda_6f709,
    __Cr___exception_guard_noexceptions_Lambda_70525, __Cr___exception_guard_noexceptions_Lambda_70f6d,
    __Cr___exception_guard_noexceptions_Lambda_71b9f, __Cr___exception_guard_noexceptions_Lambda_71dc3,
    __Cr___exception_guard_noexceptions_Lambda_73065, __Cr___exception_guard_noexceptions_Lambda_73ce5,
    __Cr___exception_guard_noexceptions_Lambda_741fb, __Cr___exception_guard_noexceptions_Lambda_74f58,
    __Cr___exception_guard_noexceptions_Lambda_777dd, __Cr___exception_guard_noexceptions_Lambda_7b330,
    __Cr___exception_guard_noexceptions_Lambda_7c3a2, __Cr___exception_guard_noexceptions_Lambda_7f8f6,
    __Cr___exception_guard_noexceptions_Lambda_7f991, __Cr___exception_guard_noexceptions_Lambda_8025b,
    __Cr___exception_guard_noexceptions_Lambda_80fec, __Cr___exception_guard_noexceptions_Lambda_81409,
    __Cr___exception_guard_noexceptions_Lambda_82a6d, __Cr___exception_guard_noexceptions_Lambda_83668,
    __Cr___exception_guard_noexceptions_Lambda_84a75, __Cr___exception_guard_noexceptions_Lambda_85eb9,
    __Cr___exception_guard_noexceptions_Lambda_860a1, __Cr___exception_guard_noexceptions_Lambda_86118,
    __Cr___exception_guard_noexceptions_Lambda_8628c, __Cr___exception_guard_noexceptions_Lambda_867d9,
    __Cr___exception_guard_noexceptions_Lambda_8b5dd, __Cr___exception_guard_noexceptions_Lambda_8b76c,
    __Cr___exception_guard_noexceptions_Lambda_90835, __Cr___exception_guard_noexceptions_Lambda_915d9,
    __Cr___exception_guard_noexceptions_Lambda_91618, __Cr___exception_guard_noexceptions_Lambda_96e4d,
    __Cr___exception_guard_noexceptions_Lambda_98bde, __Cr___exception_guard_noexceptions_Lambda_9aaf4,
    __Cr___exception_guard_noexceptions_Lambda_9ea8d, __Cr___exception_guard_noexceptions_Lambda_9f34b,
    __Cr___exception_guard_noexceptions_Lambda_a0634, __Cr___exception_guard_noexceptions_Lambda_a2a3b,
    __Cr___exception_guard_noexceptions_Lambda_a36ed, __Cr___exception_guard_noexceptions_Lambda_a3f10,
    __Cr___exception_guard_noexceptions_Lambda_a4ddd, __Cr___exception_guard_noexceptions_Lambda_a5b6a,
    __Cr___exception_guard_noexceptions_Lambda_a5bd3, __Cr___exception_guard_noexceptions_Lambda_a5f09,
    __Cr___exception_guard_noexceptions_Lambda_a6882, __Cr___exception_guard_noexceptions_Lambda_a6954,
    __Cr___exception_guard_noexceptions_Lambda_a7e57, __Cr___exception_guard_noexceptions_Lambda_a8790,
    __Cr___exception_guard_noexceptions_Lambda_a8e0d, __Cr___exception_guard_noexceptions_Lambda_af40f,
    __Cr___exception_guard_noexceptions_Lambda_afaaa, __Cr___exception_guard_noexceptions_Lambda_b1b67,
    __Cr___exception_guard_noexceptions_Lambda_b1bb0, __Cr___exception_guard_noexceptions_Lambda_b1f96,
    __Cr___exception_guard_noexceptions_Lambda_b26ba, __Cr___exception_guard_noexceptions_Lambda_b37fb,
    __Cr___exception_guard_noexceptions_Lambda_b3a8e, __Cr___exception_guard_noexceptions_Lambda_b69e5,
    __Cr___exception_guard_noexceptions_Lambda_b981c, __Cr___exception_guard_noexceptions_Lambda_b9e94,
    __Cr___exception_guard_noexceptions_Lambda_ba44e, __Cr___exception_guard_noexceptions_Lambda_ba5be,
    __Cr___exception_guard_noexceptions_Lambda_bdf9c, __Cr___exception_guard_noexceptions_Lambda_bfe42,
    __Cr___exception_guard_noexceptions_Lambda_c3e70, __Cr___exception_guard_noexceptions_Lambda_c563d,
    __Cr___exception_guard_noexceptions_Lambda_c89e7, __Cr___exception_guard_noexceptions_Lambda_cea3a,
    __Cr___exception_guard_noexceptions_Lambda_cfcfa, __Cr___exception_guard_noexceptions_Lambda_d0270,
    __Cr___exception_guard_noexceptions_Lambda_d40e3, __Cr___exception_guard_noexceptions_Lambda_d47a2,
    __Cr___exception_guard_noexceptions_Lambda_d4d7b, __Cr___exception_guard_noexceptions_Lambda_d62b4,
    __Cr___exception_guard_noexceptions_Lambda_d6e15, __Cr___exception_guard_noexceptions_Lambda_d7a0e,
    __Cr___exception_guard_noexceptions_Lambda_da31f, __Cr___exception_guard_noexceptions_Lambda_dc059,
    __Cr___exception_guard_noexceptions_Lambda_dcd5a, __Cr___exception_guard_noexceptions_Lambda_ddd07,
    __Cr___exception_guard_noexceptions_Lambda_df3b5, __Cr___exception_guard_noexceptions_Lambda_df606,
    __Cr___exception_guard_noexceptions_Lambda_dfe65, __Cr___exception_guard_noexceptions_Lambda_e0735,
    __Cr___exception_guard_noexceptions_Lambda_e0e8f, __Cr___exception_guard_noexceptions_Lambda_e3b9f,
    __Cr___exception_guard_noexceptions_Lambda_e4b1f, __Cr___exception_guard_noexceptions_Lambda_e6029,
    __Cr___exception_guard_noexceptions_Lambda_e79fa, __Cr___exception_guard_noexceptions_Lambda_e9fa6,
    __Cr___exception_guard_noexceptions_Lambda_eb258, __Cr___exception_guard_noexceptions_Lambda_ed993,
    __Cr___exception_guard_noexceptions_Lambda_ee818, __Cr___exception_guard_noexceptions_Lambda_efb70,
    __Cr___exception_guard_noexceptions_Lambda_efd3f, __Cr___exception_guard_noexceptions_Lambda_f16b4,
    __Cr___exception_guard_noexceptions_Lambda_f1783, __Cr___exception_guard_noexceptions_Lambda_f5fe9,
    __Cr___exception_guard_noexceptions_Lambda_f8925, __Cr___exception_guard_noexceptions_Lambda_fad83,
    __Cr___exception_guard_noexceptions_Lambda_fca3d, __Cr___exception_guard_noexceptions_Lambda_fcf30,
    __Cr___exception_guard_noexceptions_Lambda_fd8a5, __Cr___make_exception_guard_Lambda_Lambda_135_01093,
    __Cr___make_exception_guard_Lambda_Lambda_135_01215, __Cr___make_exception_guard_Lambda_Lambda_135_022a2,
    __Cr___make_exception_guard_Lambda_Lambda_135_023cc, __Cr___make_exception_guard_Lambda_Lambda_135_02868,
    __Cr___make_exception_guard_Lambda_Lambda_135_02f43, __Cr___make_exception_guard_Lambda_Lambda_135_03b52,
    __Cr___make_exception_guard_Lambda_Lambda_135_05b06, __Cr___make_exception_guard_Lambda_Lambda_135_06ecd,
    __Cr___make_exception_guard_Lambda_Lambda_135_0c936, __Cr___make_exception_guard_Lambda_Lambda_135_0db7b,
    __Cr___make_exception_guard_Lambda_Lambda_135_12e95, __Cr___make_exception_guard_Lambda_Lambda_135_13c60,
    __Cr___make_exception_guard_Lambda_Lambda_135_141f8, __Cr___make_exception_guard_Lambda_Lambda_135_16e1e,
    __Cr___make_exception_guard_Lambda_Lambda_135_1962e, __Cr___make_exception_guard_Lambda_Lambda_135_1bc94,
    __Cr___make_exception_guard_Lambda_Lambda_135_1d17a, __Cr___make_exception_guard_Lambda_Lambda_135_1d2a4,
    __Cr___make_exception_guard_Lambda_Lambda_135_1e0d7, __Cr___make_exception_guard_Lambda_Lambda_135_1ecc7,
    __Cr___make_exception_guard_Lambda_Lambda_135_1ee4e, __Cr___make_exception_guard_Lambda_Lambda_135_1fb40,
    __Cr___make_exception_guard_Lambda_Lambda_135_216b7, __Cr___make_exception_guard_Lambda_Lambda_135_21a44,
    __Cr___make_exception_guard_Lambda_Lambda_135_27523, __Cr___make_exception_guard_Lambda_Lambda_135_2a984,
    __Cr___make_exception_guard_Lambda_Lambda_135_2bfae, __Cr___make_exception_guard_Lambda_Lambda_135_2d0d0,
    __Cr___make_exception_guard_Lambda_Lambda_135_2df04, __Cr___make_exception_guard_Lambda_Lambda_135_30d9c,
    __Cr___make_exception_guard_Lambda_Lambda_135_31765, __Cr___make_exception_guard_Lambda_Lambda_135_31bb6,
    __Cr___make_exception_guard_Lambda_Lambda_135_330d2, __Cr___make_exception_guard_Lambda_Lambda_135_3633d,
    __Cr___make_exception_guard_Lambda_Lambda_135_390b7, __Cr___make_exception_guard_Lambda_Lambda_135_3928b,
    __Cr___make_exception_guard_Lambda_Lambda_135_3930f, __Cr___make_exception_guard_Lambda_Lambda_135_3c8aa,
    __Cr___make_exception_guard_Lambda_Lambda_135_3e49b, __Cr___make_exception_guard_Lambda_Lambda_135_4035e,
    __Cr___make_exception_guard_Lambda_Lambda_135_41206, __Cr___make_exception_guard_Lambda_Lambda_135_429c5,
    __Cr___make_exception_guard_Lambda_Lambda_135_45167, __Cr___make_exception_guard_Lambda_Lambda_135_46467,
    __Cr___make_exception_guard_Lambda_Lambda_135_468ef, __Cr___make_exception_guard_Lambda_Lambda_135_470bb,
    __Cr___make_exception_guard_Lambda_Lambda_135_476b5, __Cr___make_exception_guard_Lambda_Lambda_135_4935d,
    __Cr___make_exception_guard_Lambda_Lambda_135_49d4d, __Cr___make_exception_guard_Lambda_Lambda_135_4b717,
    __Cr___make_exception_guard_Lambda_Lambda_135_4f8b0, __Cr___make_exception_guard_Lambda_Lambda_135_4fdc1,
    __Cr___make_exception_guard_Lambda_Lambda_135_54922, __Cr___make_exception_guard_Lambda_Lambda_135_559e9,
    __Cr___make_exception_guard_Lambda_Lambda_135_55fac, __Cr___make_exception_guard_Lambda_Lambda_135_572dd,
    __Cr___make_exception_guard_Lambda_Lambda_135_5ae21, __Cr___make_exception_guard_Lambda_Lambda_135_5ae5c,
    __Cr___make_exception_guard_Lambda_Lambda_135_5b1e3, __Cr___make_exception_guard_Lambda_Lambda_135_5b2d5,
    __Cr___make_exception_guard_Lambda_Lambda_135_5b342, __Cr___make_exception_guard_Lambda_Lambda_135_5d672,
    __Cr___make_exception_guard_Lambda_Lambda_135_5dd7c, __Cr___make_exception_guard_Lambda_Lambda_135_5e0b3,
    __Cr___make_exception_guard_Lambda_Lambda_135_60314, __Cr___make_exception_guard_Lambda_Lambda_135_61500,
    __Cr___make_exception_guard_Lambda_Lambda_135_61b27, __Cr___make_exception_guard_Lambda_Lambda_135_652b8,
    __Cr___make_exception_guard_Lambda_Lambda_135_65601, __Cr___make_exception_guard_Lambda_Lambda_135_66a12,
    __Cr___make_exception_guard_Lambda_Lambda_135_66c2c, __Cr___make_exception_guard_Lambda_Lambda_135_69850,
    __Cr___make_exception_guard_Lambda_Lambda_135_69c16, __Cr___make_exception_guard_Lambda_Lambda_135_6c2e3,
    __Cr___make_exception_guard_Lambda_Lambda_135_6fecc, __Cr___make_exception_guard_Lambda_Lambda_135_70b65,
    __Cr___make_exception_guard_Lambda_Lambda_135_70d69, __Cr___make_exception_guard_Lambda_Lambda_135_733b8,
    __Cr___make_exception_guard_Lambda_Lambda_135_73983, __Cr___make_exception_guard_Lambda_Lambda_135_74580,
    __Cr___make_exception_guard_Lambda_Lambda_135_749f7, __Cr___make_exception_guard_Lambda_Lambda_135_77afb,
    __Cr___make_exception_guard_Lambda_Lambda_135_784ca, __Cr___make_exception_guard_Lambda_Lambda_135_7a493,
    __Cr___make_exception_guard_Lambda_Lambda_135_7aab3, __Cr___make_exception_guard_Lambda_Lambda_135_7ac30,
    __Cr___make_exception_guard_Lambda_Lambda_135_7c636, __Cr___make_exception_guard_Lambda_Lambda_135_7dbfb,
    __Cr___make_exception_guard_Lambda_Lambda_135_7ece6, __Cr___make_exception_guard_Lambda_Lambda_135_7ed1d,
    __Cr___make_exception_guard_Lambda_Lambda_135_82b66, __Cr___make_exception_guard_Lambda_Lambda_135_84686,
    __Cr___make_exception_guard_Lambda_Lambda_135_88282, __Cr___make_exception_guard_Lambda_Lambda_135_896d9,
    __Cr___make_exception_guard_Lambda_Lambda_135_8ce0b, __Cr___make_exception_guard_Lambda_Lambda_135_8cfca,
    __Cr___make_exception_guard_Lambda_Lambda_135_8e645, __Cr___make_exception_guard_Lambda_Lambda_135_8f313,
    __Cr___make_exception_guard_Lambda_Lambda_135_91645, __Cr___make_exception_guard_Lambda_Lambda_135_94995,
    __Cr___make_exception_guard_Lambda_Lambda_135_95dd8, __Cr___make_exception_guard_Lambda_Lambda_135_9671b,
    __Cr___make_exception_guard_Lambda_Lambda_135_97240, __Cr___make_exception_guard_Lambda_Lambda_135_9725b,
    __Cr___make_exception_guard_Lambda_Lambda_135_9769e, __Cr___make_exception_guard_Lambda_Lambda_135_97f9c,
    __Cr___make_exception_guard_Lambda_Lambda_135_98635, __Cr___make_exception_guard_Lambda_Lambda_135_9919a,
    __Cr___make_exception_guard_Lambda_Lambda_135_9b216, __Cr___make_exception_guard_Lambda_Lambda_135_9d048,
    __Cr___make_exception_guard_Lambda_Lambda_135_9e7b4, __Cr___make_exception_guard_Lambda_Lambda_135_a0117,
    __Cr___make_exception_guard_Lambda_Lambda_135_a187b, __Cr___make_exception_guard_Lambda_Lambda_135_a1942,
    __Cr___make_exception_guard_Lambda_Lambda_135_a4a3a, __Cr___make_exception_guard_Lambda_Lambda_135_a52fc,
    __Cr___make_exception_guard_Lambda_Lambda_135_a5ae8, __Cr___make_exception_guard_Lambda_Lambda_135_a6dda,
    __Cr___make_exception_guard_Lambda_Lambda_135_a8bed, __Cr___make_exception_guard_Lambda_Lambda_135_a9666,
    __Cr___make_exception_guard_Lambda_Lambda_135_a9f2c, __Cr___make_exception_guard_Lambda_Lambda_135_ac350,
    __Cr___make_exception_guard_Lambda_Lambda_135_ac5ef, __Cr___make_exception_guard_Lambda_Lambda_135_ae050,
    __Cr___make_exception_guard_Lambda_Lambda_135_ae65b, __Cr___make_exception_guard_Lambda_Lambda_135_b203c,
    __Cr___make_exception_guard_Lambda_Lambda_135_b39c3, __Cr___make_exception_guard_Lambda_Lambda_135_b3f05,
    __Cr___make_exception_guard_Lambda_Lambda_135_b43b2, __Cr___make_exception_guard_Lambda_Lambda_135_b7847,
    __Cr___make_exception_guard_Lambda_Lambda_135_b8e4f, __Cr___make_exception_guard_Lambda_Lambda_135_b90e1,
    __Cr___make_exception_guard_Lambda_Lambda_135_b92e6, __Cr___make_exception_guard_Lambda_Lambda_135_baeb8,
    __Cr___make_exception_guard_Lambda_Lambda_135_bbf2c, __Cr___make_exception_guard_Lambda_Lambda_135_bdbcc,
    __Cr___make_exception_guard_Lambda_Lambda_135_bee1b, __Cr___make_exception_guard_Lambda_Lambda_135_bf553,
    __Cr___make_exception_guard_Lambda_Lambda_135_c01d8, __Cr___make_exception_guard_Lambda_Lambda_135_c024c,
    __Cr___make_exception_guard_Lambda_Lambda_135_c1177, __Cr___make_exception_guard_Lambda_Lambda_135_c52b5,
    __Cr___make_exception_guard_Lambda_Lambda_135_c581e, __Cr___make_exception_guard_Lambda_Lambda_135_c5af1,
    __Cr___make_exception_guard_Lambda_Lambda_135_c63e4, __Cr___make_exception_guard_Lambda_Lambda_135_c88dd,
    __Cr___make_exception_guard_Lambda_Lambda_135_c968e, __Cr___make_exception_guard_Lambda_Lambda_135_cd9a3,
    __Cr___make_exception_guard_Lambda_Lambda_135_ce4e5, __Cr___make_exception_guard_Lambda_Lambda_135_d2924,
    __Cr___make_exception_guard_Lambda_Lambda_135_d5f79, __Cr___make_exception_guard_Lambda_Lambda_135_d6574,
    __Cr___make_exception_guard_Lambda_Lambda_135_d6848, __Cr___make_exception_guard_Lambda_Lambda_135_d6d44,
    __Cr___make_exception_guard_Lambda_Lambda_135_d7a18, __Cr___make_exception_guard_Lambda_Lambda_135_d8c24,
    __Cr___make_exception_guard_Lambda_Lambda_135_d918e, __Cr___make_exception_guard_Lambda_Lambda_135_da011,
    __Cr___make_exception_guard_Lambda_Lambda_135_da51b, __Cr___make_exception_guard_Lambda_Lambda_135_db734,
    __Cr___make_exception_guard_Lambda_Lambda_135_dc852, __Cr___make_exception_guard_Lambda_Lambda_135_debdc,
    __Cr___make_exception_guard_Lambda_Lambda_135_e00e9, __Cr___make_exception_guard_Lambda_Lambda_135_e3ebb,
    __Cr___make_exception_guard_Lambda_Lambda_135_e448e, __Cr___make_exception_guard_Lambda_Lambda_135_e7032,
    __Cr___make_exception_guard_Lambda_Lambda_135_e7f75, __Cr___make_exception_guard_Lambda_Lambda_135_ebb7b,
    __Cr___make_exception_guard_Lambda_Lambda_135_edfab, __Cr___make_exception_guard_Lambda_Lambda_135_ee9fb,
    __Cr___make_exception_guard_Lambda_Lambda_135_ef6d7, __Cr___make_exception_guard_Lambda_Lambda_135_efe68,
    __Cr___make_exception_guard_Lambda_Lambda_135_efe86, __Cr___make_exception_guard_Lambda_Lambda_135_f1e4b,
    __Cr___make_exception_guard_Lambda_Lambda_135_f237f, __Cr___make_exception_guard_Lambda_Lambda_135_f2977,
    __Cr___make_exception_guard_Lambda_Lambda_135_f2b3b, __Cr___make_exception_guard_Lambda_Lambda_135_f372f,
    __Cr___make_exception_guard_Lambda_Lambda_135_f54fd, __Cr___make_exception_guard_Lambda_Lambda_135_f5758,
    __Cr___make_exception_guard_Lambda_Lambda_135_f5e66, __Cr___make_exception_guard_Lambda_Lambda_135_f6034,
    __Cr___make_exception_guard_Lambda_Lambda_135_f714e, __Cr___make_exception_guard_Lambda_Lambda_135_f8fba,
    __Cr___make_exception_guard_Lambda_Lambda_135_fb13a, __Cr___make_exception_guard_Lambda_Lambda_135_fdbc8,
    __Cr___make_exception_guard_Lambda_Lambda_135_ff86d, __Cr___make_exception_guard_Lambda_Lambda_135_ff8f6,
    __exception_guard_noexceptions_018f, __exception_guard_noexceptions_0ae0, __exception_guard_noexceptions_1131,
    __exception_guard_noexceptions_19c7, __exception_guard_noexceptions_1b82, __exception_guard_noexceptions_1c89,
    __exception_guard_noexceptions_1ca3, __exception_guard_noexceptions_2107, __exception_guard_noexceptions_21f9,
    __exception_guard_noexceptions_22ad, __exception_guard_noexceptions_28ba, __exception_guard_noexceptions_2f67,
    __exception_guard_noexceptions_305e, __exception_guard_noexceptions_321f, __exception_guard_noexceptions_35df,
    __exception_guard_noexceptions_390d, __exception_guard_noexceptions_3991, __exception_guard_noexceptions_3aaf,
    __exception_guard_noexceptions_3d20, __exception_guard_noexceptions_3dec, __exception_guard_noexceptions_3fb7,
    __exception_guard_noexceptions_45b9, __exception_guard_noexceptions_4664, __exception_guard_noexceptions_47ca,
    __exception_guard_noexceptions_4a0b, __exception_guard_noexceptions_4ad5, __exception_guard_noexceptions_4cea,
    __exception_guard_noexceptions_4f79, __exception_guard_noexceptions_55dc, __exception_guard_noexceptions_58a7,
    __exception_guard_noexceptions_59f0, __exception_guard_noexceptions_64f1, __exception_guard_noexceptions_6604,
    __exception_guard_noexceptions_6a3e, __exception_guard_noexceptions_6d64, __exception_guard_noexceptions_6ffd,
    __exception_guard_noexceptions_7b08, __exception_guard_noexceptions_81a8, __exception_guard_noexceptions_8762,
    __exception_guard_noexceptions_88ac, __exception_guard_noexceptions_8cbd, __exception_guard_noexceptions_9356,
    __exception_guard_noexceptions_969e, __exception_guard_noexceptions_9a24, __exception_guard_noexceptions_9e1a,
    __exception_guard_noexceptions_a05c, __exception_guard_noexceptions_a2db, __exception_guard_noexceptions_a4f5,
    __exception_guard_noexceptions_a555, __exception_guard_noexceptions_a84c, __exception_guard_noexceptions_a98e,
    __exception_guard_noexceptions_ab8e, __exception_guard_noexceptions_ade1, __exception_guard_noexceptions_b160,
    __exception_guard_noexceptions_b74b, __exception_guard_noexceptions_b9a3, __exception_guard_noexceptions_bf9c,
    __exception_guard_noexceptions_c0d2, __exception_guard_noexceptions_c162, __exception_guard_noexceptions_c52f,
    __exception_guard_noexceptions_c7ba, __exception_guard_noexceptions_c7d1, __exception_guard_noexceptions_c8e0,
    __exception_guard_noexceptions_c95c, __exception_guard_noexceptions_cafe, __exception_guard_noexceptions_cc1c,
    __exception_guard_noexceptions_d2ce, __exception_guard_noexceptions_d2d9, __exception_guard_noexceptions_d46c,
    __exception_guard_noexceptions_d8ae, __exception_guard_noexceptions_db9f, __exception_guard_noexceptions_dd38,
    __exception_guard_noexceptions_df64, __exception_guard_noexceptions_e55a, __exception_guard_noexceptions_e5c4,
    __exception_guard_noexceptions_e8ac, __exception_guard_noexceptions_e8f6, __exception_guard_noexceptions_eff9,
    __exception_guard_noexceptions_f0af, __exception_guard_noexceptions_f608, __exception_guard_noexceptions_f733,
    __exception_guard_noexceptions_fadc, __exception_guard_noexceptions_fc3e, __exception_guard_noexceptions_fdfd,
    __exception_guard_noexceptions_fe4a, __make_exception_guard_0aa1, __make_exception_guard_0d96,
    __make_exception_guard_0e5f, __make_exception_guard_10c3, __make_exception_guard_139c, __make_exception_guard_17c1,
    __make_exception_guard_1cc1, __make_exception_guard_2437, __make_exception_guard_29ef, __make_exception_guard_3025,
    __make_exception_guard_307d, __make_exception_guard_338d, __make_exception_guard_3966, __make_exception_guard_3af9,
    __make_exception_guard_4112, __make_exception_guard_4112__AllocatorDestroyRangeReverse_41dc,
    __make_exception_guard_416e, __make_exception_guard_4472, __make_exception_guard_4698, __make_exception_guard_46f1,
    __make_exception_guard_497d, __make_exception_guard_4e66, __make_exception_guard_528a, __make_exception_guard_5781,
    __make_exception_guard_5ae9, __make_exception_guard_5e2b, __make_exception_guard_6294, __make_exception_guard_64a0,
    __make_exception_guard_6ef1, __make_exception_guard_6ff0, __make_exception_guard_70df, __make_exception_guard_76da,
    __make_exception_guard_77a0, __make_exception_guard_782b, __make_exception_guard_785d, __make_exception_guard_8a39,
    __make_exception_guard_8b37, __make_exception_guard_8e83, __make_exception_guard_9012, __make_exception_guard_9040,
    __make_exception_guard_917f, __make_exception_guard_91b4, __make_exception_guard_961a, __make_exception_guard_9875,
    __make_exception_guard_9994, __make_exception_guard_a062, __make_exception_guard_a24e, __make_exception_guard_a361,
    __make_exception_guard_a368, __make_exception_guard_adf3, __make_exception_guard_aee1, __make_exception_guard_b168,
    __make_exception_guard_b29c, __make_exception_guard_b68f, __make_exception_guard_b7ca, __make_exception_guard_b8eb,
    __make_exception_guard_bcca, __make_exception_guard_bdf3, __make_exception_guard_be14, __make_exception_guard_c69d,
    __make_exception_guard_c713, __make_exception_guard_cb12, __make_exception_guard_cb9f, __make_exception_guard_ce49,
    __make_exception_guard_d0b1, __make_exception_guard_d269, __make_exception_guard_d89d, __make_exception_guard_da63,
    __make_exception_guard_dba3, __make_exception_guard_de8a, __make_exception_guard_e30a, __make_exception_guard_e54b,
    __make_exception_guard_e656, __make_exception_guard_e696, __make_exception_guard_e6f9, __make_exception_guard_e80d,
    __make_exception_guard_e8dd, __make_exception_guard_e9ca, __make_exception_guard_eac1, __make_exception_guard_ee80,
    __make_exception_guard_f2dd, __make_exception_guard_f421, __make_exception_guard_fa60, __make_exception_guard_fe22,
    __make_exception_guard_ff2d,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_41d9, pair_9527,
    pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_Handle_String__Handle_Object,
    pair_InstanceType_MapRef, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_Node_ptr_PendingPhantomCallback, pair_ParallelWorkItem_MutablePage_ptr, pair_String16_5977,
    pair_ValueNode_ptr_Field, pair_VariableProxy_ptr_i32, pair_Variable_ptr_Variable_ptr, pair_a11d,
    pair_const_PhiOp_ptr_const_OpIndex, pair_const_i8_ptr_i32, pair_const_void_ptr_const_void_ptr, pair_i32_Label_ptr,
    pair_i32_String16, pair_i32_ValueNode_ptr, pair_i32_usize, pair_i8_i8, pair_shared_ptr_NativeModule_bool,
    pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_string_f64, pair_u32_CallTargetVector,
    pair_u32_WellKnownImport, pair_u32_u32, pair_u32_u8, pair_usize_NormalPage_ptr, pair_usize_const_i8_ptr,
    pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_Part, vector_ValueType, vector_u8};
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
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState_ObjectPosition, TranslatedValue,
};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::frames::FrameSummary;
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
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState_SweptPageState};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData, GCRootsProvider};
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocator_usize};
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
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation, JsonProperty};
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::hamt::{HAMT_ValueNode_ptr_Range, HAMT_ValueNode_ptr_Range_Iterator__StackEntry};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_ir::{
    ControlNode, EagerDeoptInfo, InlinedAllocation, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject,
};
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::shared_function_info::IsCompiledScope;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_HeapObject, Tagged_Map, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_String_,
    Tagged_WeakArrayList,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
use crate::src::parsing::parser::Parser_ExportClauseData;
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
use crate::src::regexp::regexp_ast::{CharacterRange, Interval, Tree};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __always_false {
    pub _empty: u8,
}

impl __always_false {
    #[inline]
    pub unsafe fn __Cr_call_DecodedLocalEntry_ptr_ref_DecodedLocalEntry_ptr_ref_const_49_e71c9(
        self,
        p1: *mut *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_DecodedLocalEntry_ptr_ref_DecodedLocalEntry_ptr_ref_const_49_bba93(
        self,
        p1: *mut *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_RangeUseCount_ptr_ref(
        self,
        p1: *mut *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ScriptData_ptr_ref(
        self,
        p1: *mut *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_bool_ptr_ref(self, p1: *mut *mut bool) -> bool { false }

    #[inline]
    pub unsafe fn call_i8_ptr_ref(self, p1: *mut *mut i8) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_b88c7(
        self,
        p1: *mut *mut *const Block,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_FrameStateOp_ptr_ptr_ref(self, p1: *mut *mut *const FrameStateOp) -> bool { false }

    #[inline]
    pub unsafe fn call_Operation_ptr_ptr_ref(self, p1: *mut *mut *const Operation) -> bool { false }

    #[inline]
    pub unsafe fn call_Simd128ShuffleOp_ptr_ptr_ref(self, p1: *mut *mut *const Simd128ShuffleOp) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_const_49_aecda(
        self,
        p1: *mut *mut *const BasicBlock,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_f64_ptr_ref(self, p1: *mut *mut f64) -> bool { false }

    #[inline]
    pub unsafe fn call_f32_ptr_ref(self, p1: *mut *mut f32) -> bool { false }

    #[inline]
    pub unsafe fn call_i32_ptr_ref(self, p1: *mut *mut i32) -> bool { false }

    #[inline]
    pub unsafe fn call_18ba(self, p1: *mut *mut pair_const_PhiOp_ptr_const_OpIndex) -> bool { false }

    #[inline]
    pub unsafe fn call_pair_InstanceType_MapRef_ptr_ref(self, p1: *mut *mut pair_InstanceType_MapRef) -> bool { false }

    #[inline]
    pub unsafe fn call_pair_ValueNode_ptr_Field_ptr_ref(self, p1: *mut *mut pair_ValueNode_ptr_Field) -> bool { false }

    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ptr_ref(self, p1: *mut *mut tuple_ValueNode_ptr_i32) -> bool { false }

    #[inline]
    pub unsafe fn call_u8_ptr_ref(self, p1: *mut *mut u8) -> bool { false }

    #[inline]
    pub unsafe fn call_u32_ptr_ref(self, p1: *mut *mut u32) -> bool { false }

    #[inline]
    pub unsafe fn call_usize_ptr_ref(self, p1: *mut *mut usize) -> bool { false }

    #[inline]
    pub unsafe fn call_u16_ptr_ref(self, p1: *mut *mut u16) -> bool { false }

    #[inline]
    pub unsafe fn call_UseCounterFeature_ptr_ref(self, p1: *mut *mut Isolate_UseCounterFeature) -> bool { false }

    #[inline]
    pub unsafe fn call_AddressRegion_ptr_ref(self, p1: *mut *mut AddressRegion) -> bool { false }

    #[inline]
    pub unsafe fn call_Vector_const_u8_ptr_ref(self, p1: *mut *mut Vector_const_u8) -> bool { false }

    #[inline]
    pub unsafe fn call_ParallelItem_ptr_ptr_ref(self, p1: *mut *mut *mut ParallelItem) -> bool { false }

    #[inline]
    pub unsafe fn call_ReplacementPart_ptr_ref(self, p1: *mut *mut CompiledReplacement_ReplacementPart) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ContinuationRecord_ptr_ref(self, p1: *mut *mut ContinuationRecord) -> bool { false }

    #[inline]
    pub unsafe fn call_fe01(self, p1: *mut *mut DirectHandleUnchecked_JSGeneratorObject) -> bool { false }

    #[inline]
    pub unsafe fn call_bd96(self, p1: *mut *mut DirectHandleUnchecked_Map) -> bool { false }

    #[inline]
    pub unsafe fn call_0b06(self, p1: *mut *mut DirectHandleUnchecked_Object) -> bool { false }

    #[inline]
    pub unsafe fn call_efe9(self, p1: *mut *mut DirectHandleUnchecked_String_) -> bool { false }

    #[inline]
    pub unsafe fn call_56c2(self, p1: *mut *mut DirectHandleUnchecked_JSAny) -> bool { false }

    #[inline]
    pub unsafe fn call_FrameSummary_ptr_ref(self, p1: *mut *mut FrameSummary) -> bool { false }

    #[inline]
    pub unsafe fn call_Name_ptr_ref(self, p1: *mut *mut FuncNameInferrer_Name) -> bool { false }

    #[inline]
    pub unsafe fn call_GCRootsProvider_ptr_ptr_ref(self, p1: *mut *mut *mut GCRootsProvider) -> bool { false }

    #[inline]
    pub unsafe fn call_Handle_Map_ptr_ref(self, p1: *mut *mut Handle_Map) -> bool { false }

    #[inline]
    pub unsafe fn call_Handle_Object_ptr_ref(self, p1: *mut *mut Handle_Object) -> bool { false }

    #[inline]
    pub unsafe fn call_HeapObjectReferenceType_ptr_ref(self, p1: *mut *mut HeapObjectReferenceType) -> bool { false }

    #[inline]
    pub unsafe fn call_JsonProperty_ptr_ref(self, p1: *mut *mut JsonProperty) -> bool { false }

    #[inline]
    pub unsafe fn call_Label_ptr_ptr_ref(self, p1: *mut *mut *mut Label) -> bool { false }

    #[inline]
    pub unsafe fn call_LocalHeap_ptr_ptr_ref(self, p1: *mut *mut *mut LocalHeap) -> bool { false }

    #[inline]
    pub unsafe fn call_MachineRepresentation_ptr_ref(self, p1: *mut *mut MachineRepresentation) -> bool { false }

    #[inline]
    pub unsafe fn call_MachineType_ptr_ref(self, p1: *mut *mut MachineType) -> bool { false }

    #[inline]
    pub unsafe fn call_ExportClauseData_ptr_ref(self, p1: *mut *mut Parser_ExportClauseData) -> bool { false }

    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ptr_ref(self, p1: *mut *mut Tagged_HeapObject) -> bool { false }

    #[inline]
    pub unsafe fn call_Tagged_Map_ptr_ref(self, p1: *mut *mut Tagged_Map) -> bool { false }

    #[inline]
    pub unsafe fn call_Tagged_String__ptr_ref(self, p1: *mut *mut Tagged_String_) -> bool { false }

    #[inline]
    pub unsafe fn call_TranslatedFrame_ptr_ref(self, p1: *mut *mut TranslatedFrame) -> bool { false }

    #[inline]
    pub unsafe fn call_TranslatedValue_ptr_ref(self, p1: *mut *mut TranslatedValue) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_fde45(
        self,
        p1: *mut *mut WasmIntoJSInlinerImpl_Value,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_Edge_ptr_ref(self, p1: *mut *mut Edge) -> bool { false }

    #[inline]
    pub unsafe fn call_Instruction_ptr_ptr_ref(self, p1: *mut *mut *mut Instruction) -> bool { false }

    #[inline]
    pub unsafe fn call_InstructionOperand_ptr_ref(self, p1: *mut *mut InstructionOperand) -> bool { false }

    #[inline]
    pub unsafe fn call_ScheduleGraphNode_ptr_ptr_ref(
        self,
        p1: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_MapRef_ptr_ref(self, p1: *mut *mut MapRef) -> bool { false }

    #[inline]
    pub unsafe fn call_Node_ptr_ptr_ref(self, p1: *mut *mut *mut Node) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_fed7e(self, p1: *mut *mut *mut Block) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_Instr_ptr_ref(self, p1: *mut *mut FrameStateData_Instr) -> bool { false }

    #[inline]
    pub unsafe fn call_MemoryRepresentation_ptr_ref(self, p1: *mut *mut MemoryRepresentation) -> bool { false }

    #[inline]
    pub unsafe fn call_OpIndex_ptr_ref(self, p1: *mut *mut OpIndex) -> bool { false }

    #[inline]
    pub unsafe fn call_RegisterRepresentation_ptr_ref(self, p1: *mut *mut RegisterRepresentation) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Snapshot_ptr_ref_Snapshot_ptr_ref_const_49_d7429(
        self,
        p1: *mut *mut FieldValuesTable_Snapshot,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_Snapshot_ptr_ref_Snapshot_ptr_ref_const_49_e1e84(
        self,
        p1: *mut *mut SnapshotTable_ValueType_Snapshot,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_Case_ptr_ref(self, p1: *mut *mut SwitchOp_Case) -> bool { false }

    #[inline]
    pub unsafe fn call_Type_ptr_ref(self, p1: *mut *mut Type) -> bool { false }

    #[inline]
    pub unsafe fn call_V_BigInt_ptr_ref(self, p1: *mut *mut V_BigInt) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Boolean_ptr_ref(self, p1: *mut *mut V_Boolean) -> bool { false }

    #[inline]
    pub unsafe fn call_V_HeapObject_ptr_ref(self, p1: *mut *mut V_HeapObject) -> bool { false }

    #[inline]
    pub unsafe fn call_V_InternalizedString_ptr_ref(self, p1: *mut *mut V_InternalizedString) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Map_ptr_ref(self, p1: *mut *mut V_Map) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Object_ptr_ref(self, p1: *mut *mut V_Object) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Smi_ptr_ref(self, p1: *mut *mut V_Smi) -> bool { false }

    #[inline]
    pub unsafe fn call_V_String__ptr_ref(self, p1: *mut *mut V_String_) -> bool { false }

    #[inline]
    pub unsafe fn call_0595(self, p1: *mut *mut V_4d42) -> bool { false }

    #[inline]
    pub unsafe fn call_0d25(self, p1: *mut *mut V_Union_HeapNumber_Undefined) -> bool { false }

    #[inline]
    pub unsafe fn call_31c5(self, p1: *mut *mut V_Union_Smi_HeapNumber_Undefined) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Number_ptr_ref(self, p1: *mut *mut V_Number) -> bool { false }

    #[inline]
    pub unsafe fn call_V_WasmFuncRef_ptr_ref(self, p1: *mut *mut V_WasmFuncRef) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Any_ptr_ref(self, p1: *mut *mut V_Any) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Float64_ptr_ref(self, p1: *mut *mut V_Float64) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Word32_ptr_ref(self, p1: *mut *mut V_Word32) -> bool { false }

    #[inline]
    pub unsafe fn call_V_Word64_ptr_ref(self, p1: *mut *mut V_Word64) -> bool { false }

    #[inline]
    pub unsafe fn call_401b(self, p1: *mut *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate) -> bool { false }

    #[inline]
    pub unsafe fn call_DotCandidate_ptr_ref(self, p1: *mut *mut WasmShuffleAnalyzer_DotCandidate) -> bool { false }

    #[inline]
    pub unsafe fn call_NarrowShuffleCandidate_ptr_ref(
        self,
        p1: *mut *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ShuffleWindow_ptr_ref(self, p1: *mut *mut WasmShuffleAnalyzer_ShuffleWindow) -> bool { false }

    #[inline]
    pub unsafe fn call_Move_ptr_ref(self, p1: *mut *mut ExceptionHandlerTrampolineBuilder_Move) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_const_49_d65fc(
        self,
        p1: *mut *mut *mut BasicBlock,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ControlNode_ptr_ptr_ref(self, p1: *mut *mut *mut ControlNode) -> bool { false }

    #[inline]
    pub unsafe fn call_InlinedAllocation_ptr_ptr_ref(self, p1: *mut *mut *mut InlinedAllocation) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_ae13b(
        self,
        p1: *mut *mut *mut KnaMap_58f6_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_15a26(
        self,
        p1: *mut *mut *mut KnaMap_58f6_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_d7d69(
        self,
        p1: *mut *mut *mut KnaMap_0f6e_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_96dfe(
        self,
        p1: *mut *mut *mut KnaMap_0f6e_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_e6c05(
        self,
        p1: *mut *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_6e60b(
        self,
        p1: *mut *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_de462(
        self,
        p1: *mut *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_61058(
        self,
        p1: *mut *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_b8ea2(
        self,
        p1: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_051fc(
        self,
        p1: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_8ffad(
        self,
        p1: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_71c6e(
        self,
        p1: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_UntaggingKind_ptr_ref(
        self,
        p1: *mut *mut MaglevPhiRepresentationSelector_UntaggingKind,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ptr_ref(self, p1: *mut *mut *mut ValueNode) -> bool { false }

    #[inline]
    pub unsafe fn call_CharacterRange_ptr_ref(self, p1: *mut *mut CharacterRange) -> bool { false }

    #[inline]
    pub unsafe fn call_Interval_ptr_ref(self, p1: *mut *mut Interval) -> bool { false }

    #[inline]
    pub unsafe fn call_Tree_ptr_ptr_ref(self, p1: *mut *mut *mut Tree) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_612ef(self, p1: *mut *mut Value) -> bool { false }

    #[inline]
    pub unsafe fn call_CallTarget_ptr_ref(self, p1: *mut *mut CallTarget) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_44b93(
        self,
        p1: *mut *mut ConstantExpressionInterface_Value,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_LiftoffRegister_ptr_ref(self, p1: *mut *mut LiftoffRegister) -> bool { false }

    #[inline]
    pub unsafe fn call_Slot_ptr_ref(self, p1: *mut *mut LiftoffStackSlots_Slot) -> bool { false }

    #[inline]
    pub unsafe fn call_LiftoffVarState_ptr_ref(self, p1: *mut *mut LiftoffVarState) -> bool { false }

    #[inline]
    pub unsafe fn call_ValueType_ptr_ref(self, p1: *mut *mut ValueType) -> bool { false }
}

#[inline]
pub unsafe fn __uninitialized_copy_const_Block_ptr_a1c5(
    mut __ifirst: *mut *const Block,
    __ilast: *mut *const Block,
    mut __ofirst: *mut *const Block,
    __stop_copying: __always_false,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_321bb);
    __Cr___make_exception_guard_Lambda_Lambda_135_733b8(
        &raw mut guard,
        __uninitialized_copy_const_Block_ptr_a1c5_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_copying.__Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_b88c7(&raw mut idx)
    {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_321bb::__complete(&raw mut guard);
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9(
    mut __ifirst: *mut u8,
    __ilast: *mut u8,
    mut __ofirst: *mut u8,
    __stop_copying: __always_false,
) -> __in_out_result_u8_ptr_u8_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5ac33);
    __Cr___make_exception_guard_Lambda_Lambda_135_a5ae8(
        &raw mut guard,
        __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_u8_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5ac33::__complete(&raw mut guard);
    __in_out_result_u8_ptr_u8_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_u32_u32_ptr_407f(
    mut __ifirst: *mut u32,
    __ilast: *mut u32,
    mut __ofirst: *mut u32,
    __stop_copying: __always_false,
) -> __in_out_result_u32_ptr_u32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c563d);
    __Cr___make_exception_guard_Lambda_Lambda_135_bdbcc(
        &raw mut guard,
        __uninitialized_copy_u32_u32_ptr_407f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_u32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c563d::__complete(&raw mut guard);
    __in_out_result_u32_ptr_u32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_u16_8e64(
    mut __ifirst: *const u16,
    __ilast: *const u16,
    mut __ofirst: *mut u16,
    __stop_copying: __always_false,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_fd8a5);
    __Cr___make_exception_guard_Lambda_Lambda_135_896d9(
        &raw mut guard,
        __uninitialized_copy_u16_8e64_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_u16_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_fd8a5::__complete(&raw mut guard);
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_0f78(
    mut __ifirst: *mut ContinuationRecord,
    __ilast: *mut ContinuationRecord,
    mut __ofirst: *mut ContinuationRecord,
    __stop_copying: __always_false,
) -> __in_out_result_f707 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_84a75);
    __Cr___make_exception_guard_Lambda_Lambda_135_49d4d(
        &raw mut guard,
        __uninitialized_copy_0f78_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ContinuationRecord_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_84a75::__complete(&raw mut guard);
    __in_out_result_f707 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_e282(
    mut __ifirst: *mut MachineRepresentation,
    __ilast: *mut MachineRepresentation,
    mut __ofirst: *mut MachineRepresentation,
    __stop_copying: __always_false,
) -> __in_out_result_f99d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_192be);
    __Cr___make_exception_guard_Lambda_Lambda_135_debdc(
        &raw mut guard,
        __uninitialized_copy_e282_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_MachineRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_192be::__complete(&raw mut guard);
    __in_out_result_f99d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_MachineType_18a0(
    mut __ifirst: *mut MachineType,
    __ilast: *mut MachineType,
    mut __ofirst: *mut MachineType,
    __stop_copying: __always_false,
) -> __in_out_result_MachineType_ptr_MachineType_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_2a07d);
    __Cr___make_exception_guard_Lambda_Lambda_135_70b65(
        &raw mut guard,
        __uninitialized_copy_MachineType_18a0_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_MachineType_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_2a07d::__complete(&raw mut guard);
    __in_out_result_MachineType_ptr_MachineType_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_Node_ptr_67f6(
    mut __ifirst: *mut *mut Node,
    __ilast: *mut *mut Node,
    mut __ofirst: *mut *mut Node,
    __stop_copying: __always_false,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4a609);
    __Cr___make_exception_guard_Lambda_Lambda_135_749f7(
        &raw mut guard,
        __uninitialized_copy_Node_ptr_67f6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_Node_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4a609::__complete(&raw mut guard);
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_Instr_Instr_ptr_4dd5(
    mut __ifirst: *mut FrameStateData_Instr,
    __ilast: *mut FrameStateData_Instr,
    mut __ofirst: *mut FrameStateData_Instr,
    __stop_copying: __always_false,
) -> __in_out_result_Instr_ptr_Instr_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_10699);
    __Cr___make_exception_guard_Lambda_Lambda_135_d6d44(
        &raw mut guard,
        __uninitialized_copy_Instr_Instr_ptr_4dd5_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_Instr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_10699::__complete(&raw mut guard);
    __in_out_result_Instr_ptr_Instr_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_OpIndex_ae80(
    mut __ifirst: *const OpIndex,
    __ilast: *const OpIndex,
    mut __ofirst: *mut OpIndex,
    __stop_copying: __always_false,
) -> __in_out_result_const_OpIndex_ptr_OpIndex_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_1f674);
    __Cr___make_exception_guard_Lambda_Lambda_135_74580(
        &raw mut guard,
        __uninitialized_copy_OpIndex_ae80_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_OpIndex_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_1f674::__complete(&raw mut guard);
    __in_out_result_const_OpIndex_ptr_OpIndex_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_OpIndex_705d(
    mut __ifirst: __wrap_iter_const_OpIndex_ptr,
    __ilast: __wrap_iter_const_OpIndex_ptr,
    mut __ofirst: *mut OpIndex,
    __stop_copying: __always_false,
) -> __in_out_result_f9e1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a5bd3);
    __Cr___make_exception_guard_Lambda_Lambda_135_94995(
        &raw mut guard,
        __uninitialized_copy_OpIndex_705d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !op_eq___wrap_iter_const_OpIndex_ptr_ref(__ifirst, __ilast)
        && !__stop_copying.call_OpIndex_ptr_ref(&raw mut idx)
    {
        rt::new_at(idx, *__ifirst.op_deref());
        __wrap_iter_const_OpIndex_ptr::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a5bd3::__complete(&raw mut guard);
    __in_out_result_f9e1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_OpIndex_5812(
    mut __ifirst: *mut OpIndex,
    __ilast: *mut OpIndex,
    mut __ofirst: *mut OpIndex,
    __stop_copying: __always_false,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_afaaa);
    __Cr___make_exception_guard_Lambda_Lambda_135_bbf2c(
        &raw mut guard,
        __uninitialized_copy_OpIndex_5812_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_OpIndex_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_afaaa::__complete(&raw mut guard);
    __in_out_result_OpIndex_ptr_OpIndex_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_Case_Case_ptr_0dd4(
    mut __ifirst: *mut SwitchOp_Case,
    __ilast: *mut SwitchOp_Case,
    mut __ofirst: *mut SwitchOp_Case,
    __stop_copying: __always_false,
) -> __in_out_result_Case_ptr_Case_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_af40f);
    __Cr___make_exception_guard_Lambda_Lambda_135_0db7b(
        &raw mut guard,
        __uninitialized_copy_Case_Case_ptr_0dd4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_Case_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_af40f::__complete(&raw mut guard);
    __in_out_result_Case_ptr_Case_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ShuffleWindow_1590(
    mut __ifirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ilast: *mut WasmShuffleAnalyzer_ShuffleWindow,
    mut __ofirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __stop_copying: __always_false,
) -> __in_out_result_62d3 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7f8f6);
    __Cr___make_exception_guard_Lambda_Lambda_135_05b06(
        &raw mut guard,
        __uninitialized_copy_ShuffleWindow_1590_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ShuffleWindow_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_7f8f6::__complete(&raw mut guard);
    __in_out_result_62d3 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ValueNode_ptr_c271(
    mut __ifirst: *mut *mut ValueNode,
    __ilast: *mut *mut ValueNode,
    mut __ofirst: *mut *mut ValueNode,
    __stop_copying: __always_false,
) -> __in_out_result_23f2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_175fa);
    __Cr___make_exception_guard_Lambda_Lambda_135_2df04(
        &raw mut guard,
        __uninitialized_copy_ValueNode_ptr_c271_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ValueNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_175fa::__complete(&raw mut guard);
    __in_out_result_23f2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ValueNode_ptr_7af7(
    mut __ifirst: *const *mut ValueNode,
    __ilast: *const *mut ValueNode,
    mut __ofirst: *mut *mut ValueNode,
    __stop_copying: __always_false,
) -> __in_out_result_c0b7 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_571ef);
    __Cr___make_exception_guard_Lambda_Lambda_135_c63e4(
        &raw mut guard,
        __uninitialized_copy_ValueNode_ptr_7af7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ValueNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_571ef::__complete(&raw mut guard);
    __in_out_result_c0b7 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_Value_0ec6(
    mut __ifirst: __Cr___wrap_iter_const_Value_ptr_f3f47,
    __ilast: __Cr___wrap_iter_const_Value_ptr_f3f47,
    mut __ofirst: *mut Value,
    __stop_copying: __always_false,
) -> __in_out_result_1cf1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_dc059);
    __Cr___make_exception_guard_Lambda_Lambda_135_f1e4b(
        &raw mut guard,
        __uninitialized_copy_Value_0ec6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !__Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_8cc0f(__ifirst, __ilast)
        && !__stop_copying.__Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_612ef(&raw mut idx)
    {
        rt::new_at(idx, *__ifirst.op_deref());
        __Cr___wrap_iter_const_Value_ptr_f3f47::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_dc059::__complete(&raw mut guard);
    __in_out_result_1cf1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_CallTarget_c2f3(
    mut __ifirst: *mut CallTarget,
    __ilast: *mut CallTarget,
    mut __ofirst: *mut CallTarget,
    __stop_copying: __always_false,
) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_38a4b);
    __Cr___make_exception_guard_Lambda_Lambda_135_06ecd(
        &raw mut guard,
        __uninitialized_copy_CallTarget_c2f3_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_CallTarget_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_38a4b::__complete(&raw mut guard);
    __in_out_result_CallTarget_ptr_CallTarget_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_Value_755b(
    mut __ifirst: __Cr___wrap_iter_const_Value_ptr_961c9,
    __ilast: __Cr___wrap_iter_const_Value_ptr_961c9,
    mut __ofirst: *mut ConstantExpressionInterface_Value,
    __stop_copying: __always_false,
) -> __in_out_result_c0f1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b981c);
    __Cr___make_exception_guard_Lambda_Lambda_135_1fb40(
        &raw mut guard,
        __uninitialized_copy_Value_755b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !__Cr_op_eq___wrap_iter_const_Value_ptr_ref___wrap_iter_con_08f34(__ifirst, __ilast)
        && !__stop_copying.__Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_44b93(&raw mut idx)
    {
        rt::new_at(idx, *__ifirst.op_deref());
        __Cr___wrap_iter_const_Value_ptr_961c9::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b981c::__complete(&raw mut guard);
    __in_out_result_c0f1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_LiftoffVarState_a329(
    mut __ifirst: *mut LiftoffVarState,
    __ilast: *mut LiftoffVarState,
    mut __ofirst: *mut LiftoffVarState,
    __stop_copying: __always_false,
) -> __in_out_result_654a {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b1bb0);
    __Cr___make_exception_guard_Lambda_Lambda_135_b3f05(
        &raw mut guard,
        __uninitialized_copy_LiftoffVarState_a329_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_LiftoffVarState_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b1bb0::__complete(&raw mut guard);
    __in_out_result_654a { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ValueType_7442(
    mut __ifirst: *const ValueType,
    __ilast: *const ValueType,
    mut __ofirst: *mut ValueType,
    __stop_copying: __always_false,
) -> __in_out_result_3610 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ed993);
    __Cr___make_exception_guard_Lambda_Lambda_135_8ce0b(
        &raw mut guard,
        __uninitialized_copy_ValueType_7442_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ValueType_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ed993::__complete(&raw mut guard);
    __in_out_result_3610 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ValueType_94ba(
    mut __ifirst: __wrap_iter_const_ValueType_ptr,
    __ilast: __wrap_iter_const_ValueType_ptr,
    mut __ofirst: *mut ValueType,
    __stop_copying: __always_false,
) -> __in_out_result_48d7 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a5f09);
    __Cr___make_exception_guard_Lambda_Lambda_135_b8e4f(
        &raw mut guard,
        __uninitialized_copy_ValueType_94ba_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !op_eq___wrap_iter_const_ValueType_ptr_ref(__ifirst, __ilast)
        && !__stop_copying.call_ValueType_ptr_ref(&raw mut idx)
    {
        rt::new_at(idx, *__ifirst.op_deref());
        __wrap_iter_const_ValueType_ptr::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a5f09::__complete(&raw mut guard);
    __in_out_result_48d7 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_ValueType_8ee4(
    mut __ifirst: *mut ValueType,
    __ilast: *mut ValueType,
    mut __ofirst: *mut ValueType,
    __stop_copying: __always_false,
) -> __in_out_result_ValueType_ptr_ValueType_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_2770f);
    __Cr___make_exception_guard_Lambda_Lambda_135_27523(
        &raw mut guard,
        __uninitialized_copy_ValueType_8ee4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_ValueType_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_2770f::__complete(&raw mut guard);
    __in_out_result_ValueType_ptr_ValueType_ptr { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_0f78_Lambda {
    pub __ofirst: *mut *mut ContinuationRecord,
    pub __idx: *mut *mut ContinuationRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ValueType_94ba_Lambda {
    pub __ofirst: *mut *mut ValueType,
    pub __idx: *mut *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ValueType_7442_Lambda {
    pub __ofirst: *mut *mut ValueType,
    pub __idx: *mut *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ValueType_8ee4_Lambda {
    pub __ofirst: *mut *mut ValueType,
    pub __idx: *mut *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_e282_Lambda {
    pub __ofirst: *mut *mut MachineRepresentation,
    pub __idx: *mut *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Value_0ec6_Lambda {
    pub __ofirst: *mut *mut Value,
    pub __idx: *mut *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_LiftoffVarState_a329_Lambda {
    pub __ofirst: *mut *mut LiftoffVarState,
    pub __idx: *mut *mut LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Value_755b_Lambda {
    pub __ofirst: *mut *mut ConstantExpressionInterface_Value,
    pub __idx: *mut *mut ConstantExpressionInterface_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_CallTarget_c2f3_Lambda {
    pub __ofirst: *mut *mut CallTarget,
    pub __idx: *mut *mut CallTarget,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_MachineType_18a0_Lambda {
    pub __ofirst: *mut *mut MachineType,
    pub __idx: *mut *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Case_Case_ptr_0dd4_Lambda {
    pub __ofirst: *mut *mut SwitchOp_Case,
    pub __idx: *mut *mut SwitchOp_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ShuffleWindow_1590_Lambda {
    pub __ofirst: *mut *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub __idx: *mut *mut WasmShuffleAnalyzer_ShuffleWindow,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Instr_Instr_ptr_4dd5_Lambda {
    pub __ofirst: *mut *mut FrameStateData_Instr,
    pub __idx: *mut *mut FrameStateData_Instr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_OpIndex_705d_Lambda {
    pub __ofirst: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_OpIndex_ae80_Lambda {
    pub __ofirst: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_OpIndex_5812_Lambda {
    pub __ofirst: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_const_Block_ptr_a1c5_Lambda {
    pub __ofirst: *mut *mut *const Block,
    pub __idx: *mut *mut *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Node_ptr_67f6_Lambda {
    pub __ofirst: *mut *mut *mut Node,
    pub __idx: *mut *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ValueNode_ptr_7af7_Lambda {
    pub __ofirst: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_ValueNode_ptr_c271_Lambda {
    pub __ofirst: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_u16_8e64_Lambda {
    pub __ofirst: *mut *mut u16,
    pub __idx: *mut *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_u32_u32_ptr_407f_Lambda {
    pub __ofirst: *mut *mut u32,
    pub __idx: *mut *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9_Lambda {
    pub __ofirst: *mut *mut u8,
    pub __idx: *mut *mut u8,
}

pub unsafe fn uninitialized_copy_const_u16_ptr_u16_ptr(
    __ifirst: *const u16,
    __ilast: *const u16,
    __ofirst: *mut u16,
) -> *mut u16 {
    let result = __uninitialized_copy_u16_8e64(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_Block_ptr_ptr_Block_ptr_ptr(
    __ifirst: *mut *const Block,
    __ilast: *mut *const Block,
    __ofirst: *mut *const Block,
) -> *mut *const Block {
    let result = __uninitialized_copy_const_Block_ptr_a1c5(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_const_OpIndex_ptr_OpIndex_ptr(
    __ifirst: *const OpIndex,
    __ilast: *const OpIndex,
    __ofirst: *mut OpIndex,
) -> *mut OpIndex {
    let result = __uninitialized_copy_OpIndex_ae80(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_f0a3(
    __ifirst: *const ValueType,
    __ilast: *const ValueType,
    __ofirst: *mut ValueType,
) -> *mut ValueType {
    let result = __uninitialized_copy_ValueType_7442(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_2ab1(
    __ifirst: __wrap_iter_const_OpIndex_ptr,
    __ilast: __wrap_iter_const_OpIndex_ptr,
    __ofirst: *mut OpIndex,
) -> *mut OpIndex {
    let result = __uninitialized_copy_OpIndex_705d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_0c07(
    __ifirst: __Cr___wrap_iter_const_Value_ptr_f3f47,
    __ilast: __Cr___wrap_iter_const_Value_ptr_f3f47,
    __ofirst: *mut Value,
) -> *mut Value {
    let result = __uninitialized_copy_Value_0ec6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_9667(
    __ifirst: __Cr___wrap_iter_const_Value_ptr_961c9,
    __ilast: __Cr___wrap_iter_const_Value_ptr_961c9,
    __ofirst: *mut ConstantExpressionInterface_Value,
) -> *mut ConstantExpressionInterface_Value {
    let result = __uninitialized_copy_Value_755b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_7065(
    __ifirst: __wrap_iter_const_ValueType_ptr,
    __ilast: __wrap_iter_const_ValueType_ptr,
    __ofirst: *mut ValueType,
) -> *mut ValueType {
    let result = __uninitialized_copy_ValueType_94ba(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_u8_ptr_u8_ptr(__ifirst: *mut u8, __ilast: *mut u8, __ofirst: *mut u8) -> *mut u8 {
    let result = __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_u32_ptr_u32_ptr(
    __ifirst: *mut u32,
    __ilast: *mut u32,
    __ofirst: *mut u32,
) -> *mut u32 {
    let result = __uninitialized_copy_u32_u32_ptr_407f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_d82d(
    __ifirst: *mut ContinuationRecord,
    __ilast: *mut ContinuationRecord,
    __ofirst: *mut ContinuationRecord,
) -> *mut ContinuationRecord {
    let result = __uninitialized_copy_0f78(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_fedc(
    __ifirst: *mut MachineRepresentation,
    __ilast: *mut MachineRepresentation,
    __ofirst: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    let result = __uninitialized_copy_e282(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_MachineType_ptr_MachineType_ptr(
    __ifirst: *mut MachineType,
    __ilast: *mut MachineType,
    __ofirst: *mut MachineType,
) -> *mut MachineType {
    let result = __uninitialized_copy_MachineType_18a0(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_Node_ptr_ptr_Node_ptr_ptr(
    __ifirst: *mut *mut Node,
    __ilast: *mut *mut Node,
    __ofirst: *mut *mut Node,
) -> *mut *mut Node {
    let result = __uninitialized_copy_Node_ptr_67f6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_Instr_ptr_Instr_ptr(
    __ifirst: *mut FrameStateData_Instr,
    __ilast: *mut FrameStateData_Instr,
    __ofirst: *mut FrameStateData_Instr,
) -> *mut FrameStateData_Instr {
    let result = __uninitialized_copy_Instr_Instr_ptr_4dd5(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_OpIndex_ptr_OpIndex_ptr(
    __ifirst: *mut OpIndex,
    __ilast: *mut OpIndex,
    __ofirst: *mut OpIndex,
) -> *mut OpIndex {
    let result = __uninitialized_copy_OpIndex_5812(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_Case_ptr_Case_ptr(
    __ifirst: *mut SwitchOp_Case,
    __ilast: *mut SwitchOp_Case,
    __ofirst: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    let result = __uninitialized_copy_Case_Case_ptr_0dd4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_8f15(
    __ifirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ilast: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ofirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    let result = __uninitialized_copy_ShuffleWindow_1590(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_d77d(
    __ifirst: *mut *mut ValueNode,
    __ilast: *mut *mut ValueNode,
    __ofirst: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    let result = __uninitialized_copy_ValueNode_ptr_c271(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_29aa(
    __ifirst: *const *mut ValueNode,
    __ilast: *const *mut ValueNode,
    __ofirst: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    let result = __uninitialized_copy_ValueNode_ptr_7af7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_CallTarget_ptr_CallTarget_ptr(
    __ifirst: *mut CallTarget,
    __ilast: *mut CallTarget,
    __ofirst: *mut CallTarget,
) -> *mut CallTarget {
    let result = __uninitialized_copy_CallTarget_c2f3(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_e838(
    __ifirst: *mut LiftoffVarState,
    __ilast: *mut LiftoffVarState,
    __ofirst: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    let result = __uninitialized_copy_LiftoffVarState_a329(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_ValueType_ptr_ValueType_ptr(
    __ifirst: *mut ValueType,
    __ilast: *mut ValueType,
    __ofirst: *mut ValueType,
) -> *mut ValueType {
    let result = __uninitialized_copy_ValueType_8ee4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

#[inline]
pub unsafe fn __uninitialized_fill_bool_bool_ptr_bool_ptr_bool(
    mut __first: *mut bool,
    __last: *mut bool,
    __x: *const bool,
) -> *mut bool {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_1008b);
    __Cr___make_exception_guard_Lambda_Lambda_135_61b27(
        &raw mut guard,
        __uninitialized_fill_bool_bool_ptr_bool_ptr_bool_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_1008b::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_i32_i32_ptr_i32_ptr_i32(
    mut __first: *mut i32,
    __last: *mut i32,
    __x: *const i32,
) -> *mut i32 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f8925);
    __Cr___make_exception_guard_Lambda_Lambda_135_b90e1(
        &raw mut guard,
        __uninitialized_fill_i32_i32_ptr_i32_ptr_i32_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f8925::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_OpIndex_1eba(
    mut __first: *mut OpIndex,
    __last: *mut OpIndex,
    __x: *const OpIndex,
) -> *mut OpIndex {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a7e57);
    __Cr___make_exception_guard_Lambda_Lambda_135_141f8(
        &raw mut guard,
        __uninitialized_fill_OpIndex_1eba_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a7e57::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_UntaggingKind_916d(
    mut __first: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __last: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __x: *const MaglevPhiRepresentationSelector_UntaggingKind,
) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_18237);
    __Cr___make_exception_guard_Lambda_Lambda_135_429c5(
        &raw mut guard,
        __uninitialized_fill_UntaggingKind_916d_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_18237::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_ValueNode_ptr_8a32(
    mut __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __x: *const *mut ValueNode,
) -> *mut *mut ValueNode {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_915d9);
    __Cr___make_exception_guard_Lambda_Lambda_135_468ef(
        &raw mut guard,
        __uninitialized_fill_ValueNode_ptr_8a32_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_915d9::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_UntaggingKind_916d_Lambda {
    pub __first: *mut *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub __idx: *mut *mut MaglevPhiRepresentationSelector_UntaggingKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_OpIndex_1eba_Lambda {
    pub __first: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_ValueNode_ptr_8a32_Lambda {
    pub __first: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_bool_bool_ptr_bool_ptr_bool_Lambda {
    pub __first: *mut *mut bool,
    pub __idx: *mut *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_i32_i32_ptr_i32_ptr_i32_Lambda {
    pub __first: *mut *mut i32,
    pub __idx: *mut *mut i32,
}

#[inline]
pub unsafe fn uninitialized_fill_bool_ptr_bool(__first: *mut bool, __last: *mut bool, __x: *const bool) {
    __uninitialized_fill_bool_bool_ptr_bool_ptr_bool(__first, __last, __x);
}

#[inline]
pub unsafe fn uninitialized_fill_i32_ptr_i32(__first: *mut i32, __last: *mut i32, __x: *const i32) {
    __uninitialized_fill_i32_i32_ptr_i32_ptr_i32(__first, __last, __x);
}

#[inline]
pub unsafe fn uninitialized_fill_OpIndex_ptr_OpIndex(__first: *mut OpIndex, __last: *mut OpIndex, __x: *const OpIndex) {
    __uninitialized_fill_OpIndex_1eba(__first, __last, __x);
}

#[inline]
pub unsafe fn uninitialized_fill_UntaggingKind_ptr_UntaggingKind(
    __first: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __last: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __x: *const MaglevPhiRepresentationSelector_UntaggingKind,
) {
    __uninitialized_fill_UntaggingKind_916d(__first, __last, __x);
}

#[inline]
pub unsafe fn uninitialized_fill_ValueNode_ptr_ptr_ValueNode_ptr(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __x: *const *mut ValueNode,
) {
    __uninitialized_fill_ValueNode_ptr_8a32(__first, __last, __x);
}

#[inline]
pub unsafe fn __uninitialized_fill_n_usize_usize_ptr_usize_usize(
    mut __first: *mut usize,
    mut __n: usize,
    __x: *const usize,
) -> *mut usize {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4e4d8);
    __Cr___make_exception_guard_Lambda_Lambda_135_30d9c(
        &raw mut guard,
        __uninitialized_fill_n_usize_usize_ptr_usize_usize_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4e4d8::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_n_ContextScopeInfo_c322(
    mut __first: *mut ContextScopeInfo,
    mut __n: i32,
    __x: *const ContextScopeInfo,
) -> *mut ContextScopeInfo {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_dcd5a);
    __Cr___make_exception_guard_Lambda_Lambda_135_a9666(
        &raw mut guard,
        __uninitialized_fill_n_ContextScopeInfo_c322_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_dcd5a::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_n_BlockState_a3ec(
    mut __first: *mut NodeRanges_BlockState,
    mut __n: usize,
    __x: *const NodeRanges_BlockState,
) -> *mut NodeRanges_BlockState {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_49605);
    __Cr___make_exception_guard_Lambda_Lambda_135_ce4e5(
        &raw mut guard,
        __uninitialized_fill_n_BlockState_a3ec_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_49605::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_n_ValueNode_ptr_cf99(
    mut __first: *mut *mut ValueNode,
    mut __n: i32,
    __x: *const *mut ValueNode,
) -> *mut *mut ValueNode {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c89e7);
    __Cr___make_exception_guard_Lambda_Lambda_135_5ae21(
        &raw mut guard,
        __uninitialized_fill_n_ValueNode_ptr_cf99_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c89e7::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_n_ContextScopeInfo_c322_Lambda {
    pub __first: *mut *mut ContextScopeInfo,
    pub __idx: *mut *mut ContextScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_n_BlockState_a3ec_Lambda {
    pub __first: *mut *mut NodeRanges_BlockState,
    pub __idx: *mut *mut NodeRanges_BlockState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_n_ValueNode_ptr_cf99_Lambda {
    pub __first: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_n_usize_usize_ptr_usize_usize_Lambda {
    pub __first: *mut *mut usize,
    pub __idx: *mut *mut usize,
}

#[inline]
pub unsafe fn uninitialized_fill_n_usize_ptr_usize_usize(
    __first: *mut usize,
    __n: usize,
    __x: *const usize,
) -> *mut usize {
    __uninitialized_fill_n_usize_usize_ptr_usize_usize(__first, __n, __x)
}

#[inline]
pub unsafe fn uninitialized_fill_n_6685(
    __first: *mut ContextScopeInfo,
    __n: i32,
    __x: *const ContextScopeInfo,
) -> *mut ContextScopeInfo {
    __uninitialized_fill_n_ContextScopeInfo_c322(__first, __n, __x)
}

#[inline]
pub unsafe fn uninitialized_fill_n_BlockState_ptr_usize_BlockState(
    __first: *mut NodeRanges_BlockState,
    __n: usize,
    __x: *const NodeRanges_BlockState,
) -> *mut NodeRanges_BlockState {
    __uninitialized_fill_n_BlockState_a3ec(__first, __n, __x)
}

#[inline]
pub unsafe fn uninitialized_fill_n_3a48(
    __first: *mut *mut ValueNode,
    __n: i32,
    __x: *const *mut ValueNode,
) -> *mut *mut ValueNode {
    __uninitialized_fill_n_ValueNode_ptr_cf99(__first, __n, __x)
}

#[inline]
pub unsafe fn __Cr___deref_move_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_ref_146_674a2(
    __it: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_ref_146_f5a57(
    __it: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
    __it
}

#[inline]
pub unsafe fn __deref_move_RangeUseCount_ptr(
    __it: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
    __it
}

#[inline]
pub unsafe fn __deref_move_ScriptData_ptr(
    __it: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    __it
}

#[inline]
pub unsafe fn __deref_move_bool_ptr(__it: *mut bool) -> *mut bool { __it }

#[inline]
pub unsafe fn __deref_move_i8_ptr(__it: *mut i8) -> *mut i8 { __it }

#[inline]
pub unsafe fn __deref_move_const_i32_ptr(__it: *const i32) -> *const i32 { __it }

#[inline]
pub unsafe fn __deref_move_10c5(__it: *const pair_InstanceType_MapRef) -> *const pair_InstanceType_MapRef { __it }

#[inline]
pub unsafe fn __deref_move_const_AddressRegion_ptr(__it: *const AddressRegion) -> *const AddressRegion { __it }

#[inline]
pub unsafe fn __deref_move_const_Tagged_String__ptr(__it: *const Tagged_String_) -> *const Tagged_String_ { __it }

#[inline]
pub unsafe fn __deref_move_const_MapRef_ptr(__it: *const MapRef) -> *const MapRef { __it }

#[inline]
pub unsafe fn __Cr___deref_move_Block_ptr_ptr_Block_ptr_ptr_ref_146_84026(
    __it: *mut *const Block,
) -> *mut *const Block {
    __it
}

#[inline]
pub unsafe fn __deref_move_FrameStateOp_ptr_ptr(__it: *mut *const FrameStateOp) -> *mut *const FrameStateOp { __it }

#[inline]
pub unsafe fn __deref_move_const_MemoryRepresentation_ptr(
    __it: *const MemoryRepresentation,
) -> *const MemoryRepresentation {
    __it
}

#[inline]
pub unsafe fn __deref_move_const_OpIndex_ptr(__it: *const OpIndex) -> *const OpIndex { __it }

#[inline]
pub unsafe fn __deref_move_Operation_ptr_ptr(__it: *mut *const Operation) -> *mut *const Operation { __it }

#[inline]
pub unsafe fn __deref_move_Simd128ShuffleOp_ptr_ptr(
    __it: *mut *const Simd128ShuffleOp,
) -> *mut *const Simd128ShuffleOp {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_146_2b0c9(
    __it: *mut *const BasicBlock,
) -> *mut *const BasicBlock {
    __it
}

#[inline]
pub unsafe fn __deref_move_f64_ptr(__it: *mut f64) -> *mut f64 { __it }

#[inline]
pub unsafe fn __deref_move_f32_ptr(__it: *mut f32) -> *mut f32 { __it }

#[inline]
pub unsafe fn __deref_move_i32_ptr(__it: *mut i32) -> *mut i32 { __it }

#[inline]
pub unsafe fn __deref_move_b04e(
    __it: *mut pair_const_PhiOp_ptr_const_OpIndex,
) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
    __it
}

#[inline]
pub unsafe fn __deref_move_pair_InstanceType_MapRef_ptr(
    __it: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __it
}

#[inline]
pub unsafe fn __deref_move_pair_ValueNode_ptr_Field_ptr(
    __it: *mut pair_ValueNode_ptr_Field,
) -> *mut pair_ValueNode_ptr_Field {
    __it
}

#[inline]
pub unsafe fn __deref_move_tuple_ValueNode_ptr_i32_ptr(
    __it: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    __it
}

#[inline]
pub unsafe fn __deref_move_u8_ptr(__it: *mut u8) -> *mut u8 { __it }

#[inline]
pub unsafe fn __deref_move_u32_ptr(__it: *mut u32) -> *mut u32 { __it }

#[inline]
pub unsafe fn __deref_move_usize_ptr(__it: *mut usize) -> *mut usize { __it }

#[inline]
pub unsafe fn __deref_move_UseCounterFeature_ptr(
    __it: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    __it
}

#[inline]
pub unsafe fn __deref_move_AddressRegion_ptr(__it: *mut AddressRegion) -> *mut AddressRegion { __it }

#[inline]
pub unsafe fn __deref_move_Vector_const_u8_ptr(__it: *mut Vector_const_u8) -> *mut Vector_const_u8 { __it }

#[inline]
pub unsafe fn __deref_move_ParallelItem_ptr_ptr(__it: *mut *mut ParallelItem) -> *mut *mut ParallelItem { __it }

#[inline]
pub unsafe fn __deref_move_ReplacementPart_ptr(
    __it: *mut CompiledReplacement_ReplacementPart,
) -> *mut CompiledReplacement_ReplacementPart {
    __it
}

#[inline]
pub unsafe fn __deref_move_ContinuationRecord_ptr(__it: *mut ContinuationRecord) -> *mut ContinuationRecord { __it }

#[inline]
pub unsafe fn __deref_move_f1f3(
    __it: *mut DirectHandleUnchecked_JSGeneratorObject,
) -> *mut DirectHandleUnchecked_JSGeneratorObject {
    __it
}

#[inline]
pub unsafe fn __deref_move_DirectHandleUnchecked_Map_ptr(
    __it: *mut DirectHandleUnchecked_Map,
) -> *mut DirectHandleUnchecked_Map {
    __it
}

#[inline]
pub unsafe fn __deref_move_DirectHandleUnchecked_Object_ptr(
    __it: *mut DirectHandleUnchecked_Object,
) -> *mut DirectHandleUnchecked_Object {
    __it
}

#[inline]
pub unsafe fn __deref_move_3257(__it: *mut DirectHandleUnchecked_String_) -> *mut DirectHandleUnchecked_String_ { __it }

#[inline]
pub unsafe fn __deref_move_DirectHandleUnchecked_JSAny_ptr(
    __it: *mut DirectHandleUnchecked_JSAny,
) -> *mut DirectHandleUnchecked_JSAny {
    __it
}

#[inline]
pub unsafe fn __deref_move_FrameSummary_ptr(__it: *mut FrameSummary) -> *mut FrameSummary { __it }

#[inline]
pub unsafe fn __deref_move_Name_ptr(__it: *mut FuncNameInferrer_Name) -> *mut FuncNameInferrer_Name { __it }

#[inline]
pub unsafe fn __deref_move_GCRootsProvider_ptr_ptr(__it: *mut *mut GCRootsProvider) -> *mut *mut GCRootsProvider {
    __it
}

#[inline]
pub unsafe fn __deref_move_Handle_Map_ptr(__it: *mut Handle_Map) -> *mut Handle_Map { __it }

#[inline]
pub unsafe fn __deref_move_Handle_Object_ptr(__it: *mut Handle_Object) -> *mut Handle_Object { __it }

#[inline]
pub unsafe fn __deref_move_HeapObjectReferenceType_ptr(
    __it: *mut HeapObjectReferenceType,
) -> *mut HeapObjectReferenceType {
    __it
}

#[inline]
pub unsafe fn __deref_move_JsonProperty_ptr(__it: *mut JsonProperty) -> *mut JsonProperty { __it }

#[inline]
pub unsafe fn __deref_move_Label_ptr_ptr(__it: *mut *mut Label) -> *mut *mut Label { __it }

#[inline]
pub unsafe fn __deref_move_LocalHeap_ptr_ptr(__it: *mut *mut LocalHeap) -> *mut *mut LocalHeap { __it }

#[inline]
pub unsafe fn __deref_move_MachineRepresentation_ptr(__it: *mut MachineRepresentation) -> *mut MachineRepresentation {
    __it
}

#[inline]
pub unsafe fn __deref_move_MachineType_ptr(__it: *mut MachineType) -> *mut MachineType { __it }

#[inline]
pub unsafe fn __deref_move_ExportClauseData_ptr(__it: *mut Parser_ExportClauseData) -> *mut Parser_ExportClauseData {
    __it
}

#[inline]
pub unsafe fn __deref_move_Tagged_HeapObject_ptr(__it: *mut Tagged_HeapObject) -> *mut Tagged_HeapObject { __it }

#[inline]
pub unsafe fn __deref_move_Tagged_Map_ptr(__it: *mut Tagged_Map) -> *mut Tagged_Map { __it }

#[inline]
pub unsafe fn __deref_move_Tagged_String__ptr(__it: *mut Tagged_String_) -> *mut Tagged_String_ { __it }

#[inline]
pub unsafe fn __deref_move_TranslatedFrame_ptr(__it: *mut TranslatedFrame) -> *mut TranslatedFrame { __it }

#[inline]
pub unsafe fn __deref_move_TranslatedValue_ptr(__it: *mut TranslatedValue) -> *mut TranslatedValue { __it }

#[inline]
pub unsafe fn __Cr___deref_move_Value_ptr_Value_ptr_ref_146_b8d79(
    __it: *mut WasmIntoJSInlinerImpl_Value,
) -> *mut WasmIntoJSInlinerImpl_Value {
    __it
}

#[inline]
pub unsafe fn __deref_move_Edge_ptr(__it: *mut Edge) -> *mut Edge { __it }

#[inline]
pub unsafe fn __deref_move_Instruction_ptr_ptr(__it: *mut *mut Instruction) -> *mut *mut Instruction { __it }

#[inline]
pub unsafe fn __deref_move_InstructionOperand_ptr(__it: *mut InstructionOperand) -> *mut InstructionOperand { __it }

#[inline]
pub unsafe fn __deref_move_ScheduleGraphNode_ptr_ptr(
    __it: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __it
}

#[inline]
pub unsafe fn __deref_move_MapRef_ptr(__it: *mut MapRef) -> *mut MapRef { __it }

#[inline]
pub unsafe fn __deref_move_Node_ptr_ptr(__it: *mut *mut Node) -> *mut *mut Node { __it }

#[inline]
pub unsafe fn __Cr___deref_move_Block_ptr_ptr_Block_ptr_ptr_ref_146_6c26a(__it: *mut *mut Block) -> *mut *mut Block {
    __it
}

#[inline]
pub unsafe fn __deref_move_const_Block_ptr_ptr(__it: *const *mut Block) -> *const *mut Block { __it }

#[inline]
pub unsafe fn __deref_move_Instr_ptr(__it: *mut FrameStateData_Instr) -> *mut FrameStateData_Instr { __it }

#[inline]
pub unsafe fn __deref_move_MemoryRepresentation_ptr(__it: *mut MemoryRepresentation) -> *mut MemoryRepresentation {
    __it
}

#[inline]
pub unsafe fn __deref_move_OpIndex_ptr(__it: *mut OpIndex) -> *mut OpIndex { __it }

#[inline]
pub unsafe fn __deref_move_RegisterRepresentation_ptr(
    __it: *mut RegisterRepresentation,
) -> *mut RegisterRepresentation {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_Snapshot_ptr_Snapshot_ptr_ref_146_b4460(
    __it: *mut FieldValuesTable_Snapshot,
) -> *mut FieldValuesTable_Snapshot {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_Snapshot_ptr_Snapshot_ptr_ref_146_fc3dd(
    __it: *mut SnapshotTable_ValueType_Snapshot,
) -> *mut SnapshotTable_ValueType_Snapshot {
    __it
}

#[inline]
pub unsafe fn __deref_move_Case_ptr(__it: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __it }

#[inline]
pub unsafe fn __deref_move_Type_ptr(__it: *mut Type) -> *mut Type { __it }

#[inline]
pub unsafe fn __deref_move_V_BigInt_ptr(__it: *mut V_BigInt) -> *mut V_BigInt { __it }

#[inline]
pub unsafe fn __deref_move_V_Boolean_ptr(__it: *mut V_Boolean) -> *mut V_Boolean { __it }

#[inline]
pub unsafe fn __deref_move_V_HeapObject_ptr(__it: *mut V_HeapObject) -> *mut V_HeapObject { __it }

#[inline]
pub unsafe fn __deref_move_V_InternalizedString_ptr(__it: *mut V_InternalizedString) -> *mut V_InternalizedString {
    __it
}

#[inline]
pub unsafe fn __deref_move_V_Map_ptr(__it: *mut V_Map) -> *mut V_Map { __it }

#[inline]
pub unsafe fn __deref_move_V_Object_ptr(__it: *mut V_Object) -> *mut V_Object { __it }

#[inline]
pub unsafe fn __deref_move_V_Smi_ptr(__it: *mut V_Smi) -> *mut V_Smi { __it }

#[inline]
pub unsafe fn __deref_move_V_String__ptr(__it: *mut V_String_) -> *mut V_String_ { __it }

#[inline]
pub unsafe fn __deref_move_4166(__it: *mut V_4d42) -> *mut V_4d42 { __it }

#[inline]
pub unsafe fn __deref_move_V_Union_HeapNumber_Undefined_ptr(
    __it: *mut V_Union_HeapNumber_Undefined,
) -> *mut V_Union_HeapNumber_Undefined {
    __it
}

#[inline]
pub unsafe fn __deref_move_2f81(__it: *mut V_Union_Smi_HeapNumber_Undefined) -> *mut V_Union_Smi_HeapNumber_Undefined {
    __it
}

#[inline]
pub unsafe fn __deref_move_V_Number_ptr(__it: *mut V_Number) -> *mut V_Number { __it }

#[inline]
pub unsafe fn __deref_move_V_WasmFuncRef_ptr(__it: *mut V_WasmFuncRef) -> *mut V_WasmFuncRef { __it }

#[inline]
pub unsafe fn __deref_move_V_Any_ptr(__it: *mut V_Any) -> *mut V_Any { __it }

#[inline]
pub unsafe fn __deref_move_V_Float64_ptr(__it: *mut V_Float64) -> *mut V_Float64 { __it }

#[inline]
pub unsafe fn __deref_move_V_Word32_ptr(__it: *mut V_Word32) -> *mut V_Word32 { __it }

#[inline]
pub unsafe fn __deref_move_V_Word64_ptr(__it: *mut V_Word64) -> *mut V_Word64 { __it }

#[inline]
pub unsafe fn __deref_move_DeinterleaveLoadCandidate_ptr(
    __it: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
    __it
}

#[inline]
pub unsafe fn __deref_move_DotCandidate_ptr(
    __it: *mut WasmShuffleAnalyzer_DotCandidate,
) -> *mut WasmShuffleAnalyzer_DotCandidate {
    __it
}

#[inline]
pub unsafe fn __deref_move_NarrowShuffleCandidate_ptr(
    __it: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
    __it
}

#[inline]
pub unsafe fn __deref_move_ShuffleWindow_ptr(
    __it: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __it
}

#[inline]
pub unsafe fn __deref_move_Move_ptr(
    __it: *mut ExceptionHandlerTrampolineBuilder_Move,
) -> *mut ExceptionHandlerTrampolineBuilder_Move {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_146_e3122(
    __it: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    __it
}

#[inline]
pub unsafe fn __deref_move_const_BasicBlock_ptr_ptr(__it: *const *mut BasicBlock) -> *const *mut BasicBlock { __it }

#[inline]
pub unsafe fn __deref_move_ControlNode_ptr_ptr(__it: *mut *mut ControlNode) -> *mut *mut ControlNode { __it }

#[inline]
pub unsafe fn __deref_move_InlinedAllocation_ptr_ptr(__it: *mut *mut InlinedAllocation) -> *mut *mut InlinedAllocation {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_482f8(
    __it: *mut *mut KnaMap_58f6_LeafNode,
) -> *mut *mut KnaMap_58f6_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_5d956(
    __it: *mut *mut KnaMap_58f6_TreeNodeBase,
) -> *mut *mut KnaMap_58f6_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_c6c4b(
    __it: *mut *mut KnaMap_0f6e_LeafNode,
) -> *mut *mut KnaMap_0f6e_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_89920(
    __it: *mut *mut KnaMap_0f6e_TreeNodeBase,
) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_b95f5(
    __it: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_648bf(
    __it: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_3a7cd(
    __it: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_bee28(
    __it: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_36ac8(
    __it: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_455c6(
    __it: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_222ae(
    __it: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_afb0b(
    __it: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __deref_move_UntaggingKind_ptr(
    __it: *mut MaglevPhiRepresentationSelector_UntaggingKind,
) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
    __it
}

#[inline]
pub unsafe fn __deref_move_ValueNode_ptr_ptr(__it: *mut *mut ValueNode) -> *mut *mut ValueNode { __it }

#[inline]
pub unsafe fn __deref_move_const_ValueNode_ptr_ptr(__it: *const *mut ValueNode) -> *const *mut ValueNode { __it }

#[inline]
pub unsafe fn __deref_move_CharacterRange_ptr(__it: *mut CharacterRange) -> *mut CharacterRange { __it }

#[inline]
pub unsafe fn __deref_move_Interval_ptr(__it: *mut Interval) -> *mut Interval { __it }

#[inline]
pub unsafe fn __deref_move_Tree_ptr_ptr(__it: *mut *mut Tree) -> *mut *mut Tree { __it }

#[inline]
pub unsafe fn __Cr___deref_move_Value_ptr_Value_ptr_ref_146_b3772(__it: *mut Value) -> *mut Value { __it }

#[inline]
pub unsafe fn __deref_move_CallTarget_ptr(__it: *mut CallTarget) -> *mut CallTarget { __it }

#[inline]
pub unsafe fn __Cr___deref_move_Value_ptr_Value_ptr_ref_146_d4f1f(
    __it: *mut ConstantExpressionInterface_Value,
) -> *mut ConstantExpressionInterface_Value {
    __it
}

#[inline]
pub unsafe fn __deref_move_LiftoffRegister_ptr(__it: *mut LiftoffRegister) -> *mut LiftoffRegister { __it }

#[inline]
pub unsafe fn __deref_move_Slot_ptr(__it: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot { __it }

#[inline]
pub unsafe fn __deref_move_LiftoffVarState_ptr(__it: *mut LiftoffVarState) -> *mut LiftoffVarState { __it }

#[inline]
pub unsafe fn __deref_move_ValueType_ptr(__it: *mut ValueType) -> *mut ValueType { __it }

#[inline]
pub unsafe fn __uninitialized_default_construct_9e82(
    mut __first: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __last: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4704c);
    __Cr___make_exception_guard_Lambda_Lambda_135_9d048(
        &raw mut guard,
        __uninitialized_default_construct_9e82_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4704c::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_4d53(
    mut __first: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __last: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_47306);
    __Cr___make_exception_guard_Lambda_Lambda_135_77afb(
        &raw mut guard,
        __uninitialized_default_construct_4d53_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_47306::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Vector_const_u8_8630(
    mut __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
) -> *mut Vector_const_u8 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ba5be);
    __Cr___make_exception_guard_Lambda_Lambda_135_4fdc1(
        &raw mut guard,
        __uninitialized_default_construct_Vector_const_u8_8630_Lambda {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, Vector_const_u8::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ba5be::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Name_Name_ptr_Name_ptr(
    mut __first: *mut FuncNameInferrer_Name,
    __last: *mut FuncNameInferrer_Name,
) -> *mut FuncNameInferrer_Name {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e6029);
    __Cr___make_exception_guard_Lambda_Lambda_135_1ecc7(
        &raw mut guard,
        __uninitialized_default_construct_Name_Name_ptr_Name_ptr_Lambda {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, FuncNameInferrer_Name::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e6029::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Handle_Object_68ed(
    mut __first: *mut Handle_Object,
    __last: *mut Handle_Object,
) -> *mut Handle_Object {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5909f);
    __Cr___make_exception_guard_Lambda_Lambda_135_7ece6(
        &raw mut guard,
        __uninitialized_default_construct_Handle_Object_68ed_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, Handle_Object::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5909f::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_JsonProperty_aeb0(
    mut __first: *mut JsonProperty,
    __last: *mut JsonProperty,
) -> *mut JsonProperty {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_bfe42);
    __Cr___make_exception_guard_Lambda_Lambda_135_12e95(
        &raw mut guard,
        __uninitialized_default_construct_JsonProperty_aeb0_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, JsonProperty::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_bfe42::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr(
    mut __first: *mut OpIndex,
    __last: *mut OpIndex,
) -> *mut OpIndex {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_9f34b);
    __Cr___make_exception_guard_Lambda_Lambda_135_572dd(
        &raw mut guard,
        __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr_Lambda {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, OpIndex::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_9f34b::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Interval_853e(
    mut __first: *mut Interval,
    __last: *mut Interval,
) -> *mut Interval {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_664bb);
    __Cr___make_exception_guard_Lambda_Lambda_135_01093(
        &raw mut guard,
        __uninitialized_default_construct_Interval_853e_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, Interval::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_664bb::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_ValueType_55a1(
    mut __first: *mut ValueType,
    __last: *mut ValueType,
) -> *mut ValueType {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4c065);
    __Cr___make_exception_guard_Lambda_Lambda_135_7aab3(
        &raw mut guard,
        __uninitialized_default_construct_ValueType_55a1_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, ValueType::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4c065::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_Name_Name_ptr_Name_ptr_Lambda {
    pub __first: *mut *mut FuncNameInferrer_Name,
    pub __idx: *mut *mut FuncNameInferrer_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_Vector_const_u8_8630_Lambda {
    pub __first: *mut *mut Vector_const_u8,
    pub __idx: *mut *mut Vector_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_Interval_853e_Lambda {
    pub __first: *mut *mut Interval,
    pub __idx: *mut *mut Interval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_9e82_Lambda {
    pub __first: *mut *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __idx: *mut *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_Handle_Object_68ed_Lambda {
    pub __first: *mut *mut Handle_Object,
    pub __idx: *mut *mut Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_ValueType_55a1_Lambda {
    pub __first: *mut *mut ValueType,
    pub __idx: *mut *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_4d53_Lambda {
    pub __first: *mut *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __idx: *mut *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_JsonProperty_aeb0_Lambda {
    pub __first: *mut *mut JsonProperty,
    pub __idx: *mut *mut JsonProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr_Lambda {
    pub __first: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[inline]
pub unsafe fn __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_f4776(
    __first: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __last: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
) {
    __uninitialized_default_construct_9e82(__first, __last);
}

#[inline]
pub unsafe fn __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_2ce0d(
    __first: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __last: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
) {
    __uninitialized_default_construct_4d53(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Vector_const_u8_ptr(
    __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
) {
    __uninitialized_default_construct_Vector_const_u8_8630(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Name_ptr(
    __first: *mut FuncNameInferrer_Name,
    __last: *mut FuncNameInferrer_Name,
) {
    __uninitialized_default_construct_Name_Name_ptr_Name_ptr(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Handle_Object_ptr(
    __first: *mut Handle_Object,
    __last: *mut Handle_Object,
) {
    __uninitialized_default_construct_Handle_Object_68ed(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_JsonProperty_ptr(__first: *mut JsonProperty, __last: *mut JsonProperty) {
    __uninitialized_default_construct_JsonProperty_aeb0(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_OpIndex_ptr(__first: *mut OpIndex, __last: *mut OpIndex) {
    __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Interval_ptr(__first: *mut Interval, __last: *mut Interval) {
    __uninitialized_default_construct_Interval_853e(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_ValueType_ptr(__first: *mut ValueType, __last: *mut ValueType) {
    __uninitialized_default_construct_ValueType_55a1(__first, __last);
}

#[inline]
pub unsafe fn __uninitialized_value_construct_n_3266(
    mut __first: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    mut __n: usize,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0f611);
    __Cr___make_exception_guard_Lambda_Lambda_135_cd9a3(
        &raw mut guard,
        __uninitialized_value_construct_n_3266_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        let p_1 = idx;
        ThreadedListBase_LessEqualConstraint_EmptyBase::ctor(p_1);
        p_1;
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0f611::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ab4c8(
    mut __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    mut __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_43616);
    __Cr___make_exception_guard_Lambda_Lambda_135_8e645(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_44980 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_43616::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_cab68(
    mut __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    mut __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e3b9f);
    __Cr___make_exception_guard_Lambda_Lambda_135_4b717(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_8866c {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e3b9f::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_7a2f8(
    mut __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
    mut __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_36a82);
    __Cr___make_exception_guard_Lambda_Lambda_135_45167(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_bc92d {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_36a82::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_42f1c(
    mut __first: *mut ValueNumberingReducer_ee82_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_ee82_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a6954);
    __Cr___make_exception_guard_Lambda_Lambda_135_c88dd(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_47904 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_ee82_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a6954::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_864aa(
    mut __first: *mut ValueNumberingReducer_ed69_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_ed69_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e0735);
    __Cr___make_exception_guard_Lambda_Lambda_135_84686(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c22e {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_ed69_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e0735::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_26178(
    mut __first: *mut ValueNumberingReducer_d617_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_d617_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_079f7);
    __Cr___make_exception_guard_Lambda_Lambda_135_a187b(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_f917a {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_d617_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_079f7::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e61c2(
    mut __first: *mut ValueNumberingReducer_584f_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_584f_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_62ce1);
    __Cr___make_exception_guard_Lambda_Lambda_135_61500(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e3adb {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_584f_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_62ce1::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_958d3(
    mut __first: *mut ValueNumberingReducer_490a_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_490a_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a0634);
    __Cr___make_exception_guard_Lambda_Lambda_135_f8fba(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_59839 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_490a_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a0634::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ed9fc(
    mut __first: *mut ValueNumberingReducer_60ea_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_60ea_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_51a01);
    __Cr___make_exception_guard_Lambda_Lambda_135_66c2c(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_cf52b {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_60ea_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_51a01::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_d0c2a(
    mut __first: *mut ValueNumberingReducer_22df_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_22df_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3a1f7);
    __Cr___make_exception_guard_Lambda_Lambda_135_c5af1(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c760 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_22df_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3a1f7::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e506d(
    mut __first: *mut ValueNumberingReducer_5969_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_5969_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_04824);
    __Cr___make_exception_guard_Lambda_Lambda_135_d8c24(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e6f1a {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_5969_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_04824::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ee862(
    mut __first: *mut ValueNumberingReducer_d082_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_d082_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0d831);
    __Cr___make_exception_guard_Lambda_Lambda_135_41206(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_6f639 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_d082_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0d831::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_d413c(
    mut __first: *mut ValueNumberingReducer_6aca_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_6aca_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_156df);
    __Cr___make_exception_guard_Lambda_Lambda_135_97240(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_23425 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_6aca_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_156df::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e145c(
    mut __first: *mut ValueNumberingReducer_dc90_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_dc90_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_36dca);
    __Cr___make_exception_guard_Lambda_Lambda_135_390b7(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_ea75c {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_dc90_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_36dca::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_30b47(
    mut __first: *mut ValueNumberingReducer_6f0a_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_6f0a_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_dfe65);
    __Cr___make_exception_guard_Lambda_Lambda_135_3633d(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_0113c {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_6f0a_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_dfe65::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e4b80(
    mut __first: *mut ValueNumberingReducer_eec5_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_eec5_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ba44e);
    __Cr___make_exception_guard_Lambda_Lambda_135_7a493(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_48c85 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_eec5_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ba44e::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_fa58b(
    mut __first: *mut ValueNumberingReducer_8925_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_8925_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_bdf9c);
    __Cr___make_exception_guard_Lambda_Lambda_135_f2977(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_63e96 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_8925_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_bdf9c::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_9d9dc(
    mut __first: *mut ValueNumberingReducer_5545_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_5545_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_cfcfa);
    __Cr___make_exception_guard_Lambda_Lambda_135_9919a(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_d5e37 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_5545_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_cfcfa::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_574ac(
    mut __first: *mut ValueNumberingReducer_5f26_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_5f26_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b69e5);
    __Cr___make_exception_guard_Lambda_Lambda_135_470bb(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_c930d {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_5f26_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b69e5::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_aaf27(
    mut __first: *mut ValueNumberingReducer_0d5c_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_0d5c_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_47f1c);
    __Cr___make_exception_guard_Lambda_Lambda_135_d5f79(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_15574 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_0d5c_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_47f1c::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_b5547(
    mut __first: *mut ValueNumberingReducer_0cb1_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_0cb1_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_60af0);
    __Cr___make_exception_guard_Lambda_Lambda_135_4935d(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_b5e64 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_0cb1_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_60af0::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_0d192(
    mut __first: *mut ValueNumberingReducer_40e2_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_40e2_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_27f0f);
    __Cr___make_exception_guard_Lambda_Lambda_135_82b66(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_aa25e {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_40e2_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_27f0f::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_value_construct_n_4c7f(
    mut __first: *mut HAMT_ValueNode_ptr_Range,
    mut __n: usize,
) -> *mut HAMT_ValueNode_ptr_Range {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_80fec);
    __Cr___make_exception_guard_Lambda_Lambda_135_5e0b3(
        &raw mut guard,
        __uninitialized_value_construct_n_4c7f_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, HAMT_ValueNode_ptr_Range::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_80fec::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_cf52b {
    pub __first: *mut *mut ValueNumberingReducer_60ea_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_60ea_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e6f1a {
    pub __first: *mut *mut ValueNumberingReducer_5969_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_5969_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_48c85 {
    pub __first: *mut *mut ValueNumberingReducer_eec5_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_eec5_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_47904 {
    pub __first: *mut *mut ValueNumberingReducer_ee82_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_ee82_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_44980 {
    pub __first: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    pub __idx: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_d5e37 {
    pub __first: *mut *mut ValueNumberingReducer_5545_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_5545_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_b5e64 {
    pub __first: *mut *mut ValueNumberingReducer_0cb1_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_0cb1_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_aa25e {
    pub __first: *mut *mut ValueNumberingReducer_40e2_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_40e2_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_0113c {
    pub __first: *mut *mut ValueNumberingReducer_6f0a_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_6f0a_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_value_construct_n_3266_Lambda {
    pub __first: *mut *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    pub __idx: *mut *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_63e96 {
    pub __first: *mut *mut ValueNumberingReducer_8925_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_8925_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_59839 {
    pub __first: *mut *mut ValueNumberingReducer_490a_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_490a_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_value_construct_n_4c7f_Lambda {
    pub __first: *mut *mut HAMT_ValueNode_ptr_Range,
    pub __idx: *mut *mut HAMT_ValueNode_ptr_Range,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_ea75c {
    pub __first: *mut *mut ValueNumberingReducer_dc90_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_dc90_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_23425 {
    pub __first: *mut *mut ValueNumberingReducer_6aca_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_6aca_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_bc92d {
    pub __first: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
    pub __idx: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c760 {
    pub __first: *mut *mut ValueNumberingReducer_22df_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_22df_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_6f639 {
    pub __first: *mut *mut ValueNumberingReducer_d082_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_d082_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_8866c {
    pub __first: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    pub __idx: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e3adb {
    pub __first: *mut *mut ValueNumberingReducer_584f_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_584f_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_15574 {
    pub __first: *mut *mut ValueNumberingReducer_0d5c_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_0d5c_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c22e {
    pub __first: *mut *mut ValueNumberingReducer_ed69_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_ed69_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_f917a {
    pub __first: *mut *mut ValueNumberingReducer_d617_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_d617_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_c930d {
    pub __first: *mut *mut ValueNumberingReducer_5f26_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_5f26_Entry,
}

#[inline]
pub unsafe fn uninitialized_value_construct_n_b47f(
    __first: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    __n: usize,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    __uninitialized_value_construct_n_3266(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_dadd1(
    __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ab4c8(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_135e0(
    __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_cab68(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_6059b(
    __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
    __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_7a2f8(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_d05aa(
    __first: *mut ValueNumberingReducer_ee82_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_ee82_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_42f1c(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_bb2bd(
    __first: *mut ValueNumberingReducer_ed69_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_ed69_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_864aa(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_7be67(
    __first: *mut ValueNumberingReducer_d617_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_d617_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_26178(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_3973b(
    __first: *mut ValueNumberingReducer_584f_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_584f_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e61c2(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_e7c91(
    __first: *mut ValueNumberingReducer_490a_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_490a_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_958d3(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_f1265(
    __first: *mut ValueNumberingReducer_60ea_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_60ea_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ed9fc(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_7e3f7(
    __first: *mut ValueNumberingReducer_22df_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_22df_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_d0c2a(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_9d357(
    __first: *mut ValueNumberingReducer_5969_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_5969_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e506d(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_daccf(
    __first: *mut ValueNumberingReducer_d082_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_d082_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_ee862(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_760bd(
    __first: *mut ValueNumberingReducer_6aca_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_6aca_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_d413c(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_7c83c(
    __first: *mut ValueNumberingReducer_dc90_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_dc90_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e145c(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_df0e5(
    __first: *mut ValueNumberingReducer_6f0a_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_6f0a_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_30b47(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_1131d(
    __first: *mut ValueNumberingReducer_eec5_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_eec5_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_e4b80(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_dac07(
    __first: *mut ValueNumberingReducer_8925_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_8925_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_fa58b(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_d48de(
    __first: *mut ValueNumberingReducer_5545_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_5545_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_9d9dc(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_af6aa(
    __first: *mut ValueNumberingReducer_5f26_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_5f26_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_574ac(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_e08e2(
    __first: *mut ValueNumberingReducer_0d5c_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_0d5c_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_aaf27(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_3e68f(
    __first: *mut ValueNumberingReducer_0cb1_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_0cb1_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_b5547(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_2534c(
    __first: *mut ValueNumberingReducer_40e2_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_40e2_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_0d192(__first, __n)
}

#[inline]
pub unsafe fn uninitialized_value_construct_n_b39c(
    __first: *mut HAMT_ValueNode_ptr_Range,
    __n: usize,
) -> *mut HAMT_ValueNode_ptr_Range {
    __uninitialized_value_construct_n_4c7f(__first, __n)
}

#[inline]
pub unsafe fn __uninitialized_move_4c0c(
    mut __ifirst: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __ilast: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    mut __ofirst: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_de54_Lambda,
) -> __in_out_result_1449 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d0270);
    __Cr___make_exception_guard_Lambda_Lambda_135_97f9c(
        &raw mut guard,
        __uninitialized_move_4c0c_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_DecodedLocalEntry_ptr_ref_DecodedLocalEntry_ptr_ref_const_49_e71c9(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_de54_Lambda::call_DecodedLocalEntry_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d0270::__complete(&raw mut guard);
    __in_out_result_1449 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_5d5a(
    mut __ifirst: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __ilast: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    mut __ofirst: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_097e_Lambda,
) -> __in_out_result_2954 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d4d7b);
    __Cr___make_exception_guard_Lambda_Lambda_135_e7f75(
        &raw mut guard,
        __uninitialized_move_5d5a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_DecodedLocalEntry_ptr_ref_DecodedLocalEntry_ptr_ref_const_49_bba93(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_097e_Lambda::call_DecodedLocalEntry_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d4d7b::__complete(&raw mut guard);
    __in_out_result_2954 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_RangeUseCount_8623(
    mut __ifirst: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    __ilast: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    mut __ofirst: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_4210_Lambda,
) -> __in_out_result_874e {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b26ba);
    __Cr___make_exception_guard_Lambda_Lambda_135_02868(
        &raw mut guard,
        __uninitialized_move_RangeUseCount_8623_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_RangeUseCount_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_4210_Lambda::call_RangeUseCount_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b26ba::__complete(&raw mut guard);
    __in_out_result_874e { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ScriptData_72ab(
    mut __ifirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ilast: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    mut __ofirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_ScriptData_ptr_ScriptData_ptr_Lambda,
) -> __in_out_result_ScriptData_ptr_ScriptData_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_6f709);
    __Cr___make_exception_guard_Lambda_Lambda_135_1962e(
        &raw mut guard,
        __uninitialized_move_ScriptData_72ab_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ScriptData_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            WasmEngine_LogOutstandingCodesForIsolate_ScriptData::new(
                uninitialized_move_ScriptData_ptr_ScriptData_ptr_Lambda::call_ScriptData_ptr_ref(
                    &raw const __iter_move,
                    __ifirst,
                ),
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_6f709::__complete(&raw mut guard);
    __in_out_result_ScriptData_ptr_ScriptData_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_bool_bool_ptr_defd(
    mut __ifirst: *mut bool,
    __ilast: *mut bool,
    mut __ofirst: *mut bool,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_bool_ptr_bool_ptr_Lambda,
) -> __in_out_result_bool_ptr_bool_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_91618);
    __Cr___make_exception_guard_Lambda_Lambda_135_1e0d7(
        &raw mut guard,
        __uninitialized_move_bool_bool_ptr_defd_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_bool_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_bool_ptr_bool_ptr_Lambda::call_bool_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_91618::__complete(&raw mut guard);
    __in_out_result_bool_ptr_bool_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_i8_i8_ptr_i8_ptr_c3af(
    mut __ifirst: *mut i8,
    __ilast: *mut i8,
    mut __ofirst: *mut i8,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_i8_ptr_i8_ptr_Lambda,
) -> __in_out_result_i8_ptr_i8_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b9e94);
    __Cr___make_exception_guard_Lambda_Lambda_135_9769e(
        &raw mut guard,
        __uninitialized_move_i8_i8_ptr_i8_ptr_c3af_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_i8_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_i8_ptr_i8_ptr_Lambda::call_i8_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b9e94::__complete(&raw mut guard);
    __in_out_result_i8_ptr_i8_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_const_Block_ptr_9a18(
    mut __ifirst: *mut *const Block,
    __ilast: *mut *const Block,
    mut __ofirst: *mut *const Block,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_f685a,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3a16c);
    __Cr___make_exception_guard_Lambda_Lambda_135_7ac30(
        &raw mut guard,
        __uninitialized_move_const_Block_ptr_9a18_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_b88c7(&raw mut idx)
    {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_f685a::call_Block_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3a16c::__complete(&raw mut guard);
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_4d5e(
    mut __ifirst: *mut *const FrameStateOp,
    __ilast: *mut *const FrameStateOp,
    mut __ofirst: *mut *const FrameStateOp,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_c6e0_Lambda,
) -> __in_out_result_1551 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a8e0d);
    __Cr___make_exception_guard_Lambda_Lambda_135_022a2(
        &raw mut guard,
        __uninitialized_move_4d5e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_FrameStateOp_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_c6e0_Lambda::call_FrameStateOp_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a8e0d::__complete(&raw mut guard);
    __in_out_result_1551 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_306e(
    mut __ifirst: *mut *const Operation,
    __ilast: *mut *const Operation,
    mut __ofirst: *mut *const Operation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_e532_Lambda,
) -> __in_out_result_4b61 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_fca3d);
    __Cr___make_exception_guard_Lambda_Lambda_135_4035e(
        &raw mut guard,
        __uninitialized_move_306e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Operation_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_e532_Lambda::call_Operation_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_fca3d::__complete(&raw mut guard);
    __in_out_result_4b61 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_73a7(
    mut __ifirst: *mut *const Simd128ShuffleOp,
    __ilast: *mut *const Simd128ShuffleOp,
    mut __ofirst: *mut *const Simd128ShuffleOp,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_1be6_Lambda,
) -> __in_out_result_ac8b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_df3b5);
    __Cr___make_exception_guard_Lambda_Lambda_135_5b342(
        &raw mut guard,
        __uninitialized_move_73a7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Simd128ShuffleOp_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_1be6_Lambda::call_Simd128ShuffleOp_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_df3b5::__complete(&raw mut guard);
    __in_out_result_ac8b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_1a0e(
    mut __ifirst: *mut *const BasicBlock,
    __ilast: *mut *const BasicBlock,
    mut __ofirst: *mut *const BasicBlock,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_88f4_Lambda,
) -> __in_out_result_b1dc {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0f3b8);
    __Cr___make_exception_guard_Lambda_Lambda_135_da51b(
        &raw mut guard,
        __uninitialized_move_1a0e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_const_49_aecda(&raw mut idx)
    {
        rt::new_at(idx, *uninitialized_move_88f4_Lambda::call_BasicBlock_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0f3b8::__complete(&raw mut guard);
    __in_out_result_b1dc { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_f64_f64_ptr_c268(
    mut __ifirst: *mut f64,
    __ilast: *mut f64,
    mut __ofirst: *mut f64,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f64_ptr_f64_ptr_Lambda,
) -> __in_out_result_f64_ptr_f64_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_73065);
    __Cr___make_exception_guard_Lambda_Lambda_135_a8bed(
        &raw mut guard,
        __uninitialized_move_f64_f64_ptr_c268_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_f64_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_f64_ptr_f64_ptr_Lambda::call_f64_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_73065::__complete(&raw mut guard);
    __in_out_result_f64_ptr_f64_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_f32_f32_ptr_8481(
    mut __ifirst: *mut f32,
    __ilast: *mut f32,
    mut __ofirst: *mut f32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f32_ptr_f32_ptr_Lambda,
) -> __in_out_result_f32_ptr_f32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_54b9c);
    __Cr___make_exception_guard_Lambda_Lambda_135_7dbfb(
        &raw mut guard,
        __uninitialized_move_f32_f32_ptr_8481_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_f32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_f32_ptr_f32_ptr_Lambda::call_f32_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_54b9c::__complete(&raw mut guard);
    __in_out_result_f32_ptr_f32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_i32_2679(
    mut __ifirst: *const i32,
    __ilast: *const i32,
    mut __ofirst: *mut i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_i32_ptr_i32_ptr_Lambda,
) -> __in_out_result_const_i32_ptr_i32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_13bfe);
    __Cr___make_exception_guard_Lambda_Lambda_135_8f313(
        &raw mut guard,
        __uninitialized_move_i32_2679_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_i32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_i32_ptr_i32_ptr_Lambda::call_i32_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_13bfe::__complete(&raw mut guard);
    __in_out_result_const_i32_ptr_i32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_i32_i32_ptr_f0d2(
    mut __ifirst: *mut i32,
    __ilast: *mut i32,
    mut __ofirst: *mut i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_i32_ptr_i32_ptr_Lambda,
) -> __in_out_result_i32_ptr_i32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_cea3a);
    __Cr___make_exception_guard_Lambda_Lambda_135_46467(
        &raw mut guard,
        __uninitialized_move_i32_i32_ptr_f0d2_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_i32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_i32_ptr_i32_ptr_Lambda::call_i32_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_cea3a::__complete(&raw mut guard);
    __in_out_result_i32_ptr_i32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_354f(
    mut __ifirst: *mut pair_const_PhiOp_ptr_const_OpIndex,
    __ilast: *mut pair_const_PhiOp_ptr_const_OpIndex,
    mut __ofirst: *mut pair_const_PhiOp_ptr_const_OpIndex,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_4ab1_Lambda,
) -> __in_out_result_5388 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_777dd);
    __Cr___make_exception_guard_Lambda_Lambda_135_73983(
        &raw mut guard,
        __uninitialized_move_354f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_18ba(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_4ab1_Lambda::call_834a(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_777dd::__complete(&raw mut guard);
    __in_out_result_5388 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_8522(
    mut __ifirst: *const pair_InstanceType_MapRef,
    __ilast: *const pair_InstanceType_MapRef,
    mut __ofirst: *mut pair_InstanceType_MapRef,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_a067_Lambda,
) -> __in_out_result_5cf0 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_393c1);
    __Cr___make_exception_guard_Lambda_Lambda_135_91645(
        &raw mut guard,
        __uninitialized_move_8522_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_pair_InstanceType_MapRef_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_a067_Lambda::call_pair_InstanceType_MapRef_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_393c1::__complete(&raw mut guard);
    __in_out_result_5cf0 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_2c7c(
    mut __ifirst: *mut pair_InstanceType_MapRef,
    __ilast: *mut pair_InstanceType_MapRef,
    mut __ofirst: *mut pair_InstanceType_MapRef,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_e007_Lambda,
) -> __in_out_result_e21d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a3f10);
    __Cr___make_exception_guard_Lambda_Lambda_135_60314(
        &raw mut guard,
        __uninitialized_move_2c7c_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_pair_InstanceType_MapRef_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_e007_Lambda::call_pair_InstanceType_MapRef_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a3f10::__complete(&raw mut guard);
    __in_out_result_e21d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_2875(
    mut __ifirst: *mut pair_ValueNode_ptr_Field,
    __ilast: *mut pair_ValueNode_ptr_Field,
    mut __ofirst: *mut pair_ValueNode_ptr_Field,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_749b_Lambda,
) -> __in_out_result_c02b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_efb70);
    __Cr___make_exception_guard_Lambda_Lambda_135_3e49b(
        &raw mut guard,
        __uninitialized_move_2875_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_pair_ValueNode_ptr_Field_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_749b_Lambda::call_pair_ValueNode_ptr_Field_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_efb70::__complete(&raw mut guard);
    __in_out_result_c02b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_c54e(
    mut __ifirst: *mut tuple_ValueNode_ptr_i32,
    __ilast: *mut tuple_ValueNode_ptr_i32,
    mut __ofirst: *mut tuple_ValueNode_ptr_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_6b38_Lambda,
) -> __in_out_result_cb32 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ee818);
    __Cr___make_exception_guard_Lambda_Lambda_135_55fac(
        &raw mut guard,
        __uninitialized_move_c54e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_tuple_ValueNode_ptr_i32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_6b38_Lambda::call_tuple_ValueNode_ptr_i32_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ee818::__complete(&raw mut guard);
    __in_out_result_cb32 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_u8_u8_ptr_u8_ptr_ee34(
    mut __ifirst: *mut u8,
    __ilast: *mut u8,
    mut __ofirst: *mut u8,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_u8_ptr_u8_ptr_Lambda,
) -> __in_out_result_u8_ptr_u8_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_90835);
    __Cr___make_exception_guard_Lambda_Lambda_135_2bfae(
        &raw mut guard,
        __uninitialized_move_u8_u8_ptr_u8_ptr_ee34_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_u8_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_u8_ptr_u8_ptr_Lambda::call_u8_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_90835::__complete(&raw mut guard);
    __in_out_result_u8_ptr_u8_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_u32_u32_ptr_8f25(
    mut __ifirst: *mut u32,
    __ilast: *mut u32,
    mut __ofirst: *mut u32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_u32_ptr_u32_ptr_Lambda,
) -> __in_out_result_u32_ptr_u32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a2a3b);
    __Cr___make_exception_guard_Lambda_Lambda_135_330d2(
        &raw mut guard,
        __uninitialized_move_u32_u32_ptr_8f25_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_u32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_u32_ptr_u32_ptr_Lambda::call_u32_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a2a3b::__complete(&raw mut guard);
    __in_out_result_u32_ptr_u32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_usize_usize_ptr_3e91(
    mut __ifirst: *mut usize,
    __ilast: *mut usize,
    mut __ofirst: *mut usize,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_usize_ptr_usize_ptr_Lambda,
) -> __in_out_result_usize_ptr_usize_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a36ed);
    __Cr___make_exception_guard_Lambda_Lambda_135_a52fc(
        &raw mut guard,
        __uninitialized_move_usize_usize_ptr_3e91_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_usize_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_usize_ptr_usize_ptr_Lambda::call_usize_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a36ed::__complete(&raw mut guard);
    __in_out_result_usize_ptr_usize_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_757b(
    mut __ifirst: *mut Isolate_UseCounterFeature,
    __ilast: *mut Isolate_UseCounterFeature,
    mut __ofirst: *mut Isolate_UseCounterFeature,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_2624_Lambda,
) -> __in_out_result_0344 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_71dc3);
    __Cr___make_exception_guard_Lambda_Lambda_135_f6034(
        &raw mut guard,
        __uninitialized_move_757b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_UseCounterFeature_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_2624_Lambda::call_UseCounterFeature_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_71dc3::__complete(&raw mut guard);
    __in_out_result_0344 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_AddressRegion_d533(
    mut __ifirst: *const AddressRegion,
    __ilast: *const AddressRegion,
    mut __ofirst: *mut AddressRegion,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_4fc4_Lambda,
) -> __in_out_result_58a2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_860a1);
    __Cr___make_exception_guard_Lambda_Lambda_135_4f8b0(
        &raw mut guard,
        __uninitialized_move_AddressRegion_d533_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_AddressRegion_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_4fc4_Lambda::call_AddressRegion_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_860a1::__complete(&raw mut guard);
    __in_out_result_58a2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_AddressRegion_79bb(
    mut __ifirst: *mut AddressRegion,
    __ilast: *mut AddressRegion,
    mut __ofirst: *mut AddressRegion,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_b3dd_Lambda,
) -> __in_out_result_0c40 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_567b1);
    __Cr___make_exception_guard_Lambda_Lambda_135_d6848(
        &raw mut guard,
        __uninitialized_move_AddressRegion_79bb_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_AddressRegion_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_b3dd_Lambda::call_AddressRegion_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_567b1::__complete(&raw mut guard);
    __in_out_result_0c40 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Vector_const_u8_0f99(
    mut __ifirst: *mut Vector_const_u8,
    __ilast: *mut Vector_const_u8,
    mut __ofirst: *mut Vector_const_u8,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_bf48_Lambda,
) -> __in_out_result_2e7b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7f991);
    __Cr___make_exception_guard_Lambda_Lambda_135_13c60(
        &raw mut guard,
        __uninitialized_move_Vector_const_u8_0f99_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Vector_const_u8_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_bf48_Lambda::call_Vector_const_u8_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_7f991::__complete(&raw mut guard);
    __in_out_result_2e7b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ParallelItem_ptr_4cbd(
    mut __ifirst: *mut *mut ParallelItem,
    __ilast: *mut *mut ParallelItem,
    mut __ofirst: *mut *mut ParallelItem,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_ec5a_Lambda,
) -> __in_out_result_7d04 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_86118);
    __Cr___make_exception_guard_Lambda_Lambda_135_fb13a(
        &raw mut guard,
        __uninitialized_move_ParallelItem_ptr_4cbd_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ParallelItem_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_ec5a_Lambda::call_ParallelItem_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_86118::__complete(&raw mut guard);
    __in_out_result_7d04 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ReplacementPart_1fcd(
    mut __ifirst: *mut CompiledReplacement_ReplacementPart,
    __ilast: *mut CompiledReplacement_ReplacementPart,
    mut __ofirst: *mut CompiledReplacement_ReplacementPart,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_01c4_Lambda,
) -> __in_out_result_ccca {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f1783);
    __Cr___make_exception_guard_Lambda_Lambda_135_e00e9(
        &raw mut guard,
        __uninitialized_move_ReplacementPart_1fcd_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ReplacementPart_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_01c4_Lambda::call_ReplacementPart_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f1783::__complete(&raw mut guard);
    __in_out_result_ccca { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_4fbf(
    mut __ifirst: *mut ContinuationRecord,
    __ilast: *mut ContinuationRecord,
    mut __ofirst: *mut ContinuationRecord,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_a3e1_Lambda,
) -> __in_out_result_f707 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_17d14);
    __Cr___make_exception_guard_Lambda_Lambda_135_c024c(
        &raw mut guard,
        __uninitialized_move_4fbf_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ContinuationRecord_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_a3e1_Lambda::call_ContinuationRecord_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_17d14::__complete(&raw mut guard);
    __in_out_result_f707 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_dc3d(
    mut __ifirst: *mut DirectHandleUnchecked_JSGeneratorObject,
    __ilast: *mut DirectHandleUnchecked_JSGeneratorObject,
    mut __ofirst: *mut DirectHandleUnchecked_JSGeneratorObject,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_76a7_Lambda,
) -> __in_out_result_8b26 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ddd07);
    __Cr___make_exception_guard_Lambda_Lambda_135_9725b(
        &raw mut guard,
        __uninitialized_move_dc3d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_fe01(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_76a7_Lambda::call_5bfa(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ddd07::__complete(&raw mut guard);
    __in_out_result_8b26 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_18ea(
    mut __ifirst: *mut DirectHandleUnchecked_Map,
    __ilast: *mut DirectHandleUnchecked_Map,
    mut __ofirst: *mut DirectHandleUnchecked_Map,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_dc8e_Lambda,
) -> __in_out_result_ce0b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b1f96);
    __Cr___make_exception_guard_Lambda_Lambda_135_b43b2(
        &raw mut guard,
        __uninitialized_move_18ea_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_bd96(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_dc8e_Lambda::call_7e47(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b1f96::__complete(&raw mut guard);
    __in_out_result_ce0b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_092e(
    mut __ifirst: *mut DirectHandleUnchecked_Object,
    __ilast: *mut DirectHandleUnchecked_Object,
    mut __ofirst: *mut DirectHandleUnchecked_Object,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_42cf_Lambda,
) -> __in_out_result_e1c7 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_11f34);
    __Cr___make_exception_guard_Lambda_Lambda_135_0c936(
        &raw mut guard,
        __uninitialized_move_092e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_0b06(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_42cf_Lambda::call_fc49(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_11f34::__complete(&raw mut guard);
    __in_out_result_e1c7 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_a141(
    mut __ifirst: *mut DirectHandleUnchecked_String_,
    __ilast: *mut DirectHandleUnchecked_String_,
    mut __ofirst: *mut DirectHandleUnchecked_String_,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_e4cf_Lambda,
) -> __in_out_result_60ae {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a8790);
    __Cr___make_exception_guard_Lambda_Lambda_135_f714e(
        &raw mut guard,
        __uninitialized_move_a141_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_efe9(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_e4cf_Lambda::call_aebd(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a8790::__complete(&raw mut guard);
    __in_out_result_60ae { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_98b9(
    mut __ifirst: *mut DirectHandleUnchecked_JSAny,
    __ilast: *mut DirectHandleUnchecked_JSAny,
    mut __ofirst: *mut DirectHandleUnchecked_JSAny,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_cf9f_Lambda,
) -> __in_out_result_a617 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_575c8);
    __Cr___make_exception_guard_Lambda_Lambda_135_ae050(
        &raw mut guard,
        __uninitialized_move_98b9_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_56c2(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_cf9f_Lambda::call_f237(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_575c8::__complete(&raw mut guard);
    __in_out_result_a617 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_FrameSummary_c92a(
    mut __ifirst: *mut FrameSummary,
    __ilast: *mut FrameSummary,
    mut __ofirst: *mut FrameSummary,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_FrameSummary_ptr_e2f6_Lambda,
) -> __in_out_result_FrameSummary_ptr_993d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_6d048);
    __Cr___make_exception_guard_Lambda_Lambda_135_ff8f6(
        &raw mut guard,
        __uninitialized_move_FrameSummary_c92a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_FrameSummary_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_FrameSummary_ptr_e2f6_Lambda::call_FrameSummary_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_6d048::__complete(&raw mut guard);
    __in_out_result_FrameSummary_ptr_993d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Name_Name_ptr_019f(
    mut __ifirst: *mut FuncNameInferrer_Name,
    __ilast: *mut FuncNameInferrer_Name,
    mut __ofirst: *mut FuncNameInferrer_Name,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Name_ptr_Name_ptr_Lambda,
) -> __in_out_result_Name_ptr_Name_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_74f58);
    __Cr___make_exception_guard_Lambda_Lambda_135_baeb8(
        &raw mut guard,
        __uninitialized_move_Name_Name_ptr_019f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Name_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Name_ptr_Name_ptr_Lambda::call_Name_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_74f58::__complete(&raw mut guard);
    __in_out_result_Name_ptr_Name_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_cce6(
    mut __ifirst: *mut *mut GCRootsProvider,
    __ilast: *mut *mut GCRootsProvider,
    mut __ofirst: *mut *mut GCRootsProvider,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_13d0_Lambda,
) -> __in_out_result_52bd {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8628c);
    __Cr___make_exception_guard_Lambda_Lambda_135_dc852(
        &raw mut guard,
        __uninitialized_move_cce6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_GCRootsProvider_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_13d0_Lambda::call_GCRootsProvider_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_8628c::__complete(&raw mut guard);
    __in_out_result_52bd { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Handle_Map_89c1(
    mut __ifirst: *mut Handle_Map,
    __ilast: *mut Handle_Map,
    mut __ofirst: *mut Handle_Map,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda,
) -> __in_out_result_Handle_Map_ptr_Handle_Map_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_52af6);
    __Cr___make_exception_guard_Lambda_Lambda_135_f2b3b(
        &raw mut guard,
        __uninitialized_move_Handle_Map_89c1_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Handle_Map_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda::call_Handle_Map_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_52af6::__complete(&raw mut guard);
    __in_out_result_Handle_Map_ptr_Handle_Map_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Handle_Object_9f8f(
    mut __ifirst: *mut Handle_Object,
    __ilast: *mut Handle_Object,
    mut __ofirst: *mut Handle_Object,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_2db6_Lambda,
) -> __in_out_result_53e1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a4ddd);
    __Cr___make_exception_guard_Lambda_Lambda_135_e448e(
        &raw mut guard,
        __uninitialized_move_Handle_Object_9f8f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Handle_Object_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_2db6_Lambda::call_Handle_Object_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a4ddd::__complete(&raw mut guard);
    __in_out_result_53e1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_acb0(
    mut __ifirst: *mut HeapObjectReferenceType,
    __ilast: *mut HeapObjectReferenceType,
    mut __ofirst: *mut HeapObjectReferenceType,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f010_Lambda,
) -> __in_out_result_93d2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3668b);
    __Cr___make_exception_guard_Lambda_Lambda_135_31765(
        &raw mut guard,
        __uninitialized_move_acb0_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_HeapObjectReferenceType_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_f010_Lambda::call_HeapObjectReferenceType_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3668b::__complete(&raw mut guard);
    __in_out_result_93d2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_JsonProperty_59b7(
    mut __ifirst: *mut JsonProperty,
    __ilast: *mut JsonProperty,
    mut __ofirst: *mut JsonProperty,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_JsonProperty_ptr_ba54_Lambda,
) -> __in_out_result_JsonProperty_ptr_814c {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d62b4);
    __Cr___make_exception_guard_Lambda_Lambda_135_7ed1d(
        &raw mut guard,
        __uninitialized_move_JsonProperty_59b7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_JsonProperty_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_JsonProperty_ptr_ba54_Lambda::call_JsonProperty_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d62b4::__complete(&raw mut guard);
    __in_out_result_JsonProperty_ptr_814c { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Label_ptr_62d1(
    mut __ifirst: *mut *mut Label,
    __ilast: *mut *mut Label,
    mut __ofirst: *mut *mut Label,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Label_ptr_ptr_Label_ptr_ptr_Lambda,
) -> __in_out_result_Label_ptr_ptr_Label_ptr_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_15521);
    __Cr___make_exception_guard_Lambda_Lambda_135_efe86(
        &raw mut guard,
        __uninitialized_move_Label_ptr_62d1_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Label_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Label_ptr_ptr_Label_ptr_ptr_Lambda::call_Label_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_15521::__complete(&raw mut guard);
    __in_out_result_Label_ptr_ptr_Label_ptr_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LocalHeap_ptr_a724(
    mut __ifirst: *mut *mut LocalHeap,
    __ilast: *mut *mut LocalHeap,
    mut __ofirst: *mut *mut LocalHeap,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_b1a8_Lambda,
) -> __in_out_result_d19e {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_83668);
    __Cr___make_exception_guard_Lambda_Lambda_135_a1942(
        &raw mut guard,
        __uninitialized_move_LocalHeap_ptr_a724_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_LocalHeap_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_b1a8_Lambda::call_LocalHeap_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_83668::__complete(&raw mut guard);
    __in_out_result_d19e { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_8f4b(
    mut __ifirst: *mut MachineRepresentation,
    __ilast: *mut MachineRepresentation,
    mut __ofirst: *mut MachineRepresentation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_86a2_Lambda,
) -> __in_out_result_f99d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b3a8e);
    __Cr___make_exception_guard_Lambda_Lambda_135_a6dda(
        &raw mut guard,
        __uninitialized_move_8f4b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MachineRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_86a2_Lambda::call_MachineRepresentation_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b3a8e::__complete(&raw mut guard);
    __in_out_result_f99d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_MachineType_988d(
    mut __ifirst: *mut MachineType,
    __ilast: *mut MachineType,
    mut __ofirst: *mut MachineType,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_MachineType_ptr_MachineType_ptr_Lambda,
) -> __in_out_result_MachineType_ptr_MachineType_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e79fa);
    __Cr___make_exception_guard_Lambda_Lambda_135_66a12(
        &raw mut guard,
        __uninitialized_move_MachineType_988d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MachineType_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_MachineType_ptr_MachineType_ptr_Lambda::call_MachineType_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e79fa::__complete(&raw mut guard);
    __in_out_result_MachineType_ptr_MachineType_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ExportClauseData_aad4(
    mut __ifirst: *mut Parser_ExportClauseData,
    __ilast: *mut Parser_ExportClauseData,
    mut __ofirst: *mut Parser_ExportClauseData,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_2b53_Lambda,
) -> __in_out_result_05d4 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_42424);
    __Cr___make_exception_guard_Lambda_Lambda_135_ebb7b(
        &raw mut guard,
        __uninitialized_move_ExportClauseData_aad4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ExportClauseData_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_2b53_Lambda::call_ExportClauseData_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_42424::__complete(&raw mut guard);
    __in_out_result_05d4 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_0898(
    mut __ifirst: *mut Tagged_HeapObject,
    __ilast: *mut Tagged_HeapObject,
    mut __ofirst: *mut Tagged_HeapObject,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_3638_Lambda,
) -> __in_out_result_1bf5 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5a386);
    __Cr___make_exception_guard_Lambda_Lambda_135_216b7(
        &raw mut guard,
        __uninitialized_move_0898_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Tagged_HeapObject_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_3638_Lambda::call_Tagged_HeapObject_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5a386::__complete(&raw mut guard);
    __in_out_result_1bf5 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Tagged_Map_72fc(
    mut __ifirst: *mut Tagged_Map,
    __ilast: *mut Tagged_Map,
    mut __ofirst: *mut Tagged_Map,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda,
) -> __in_out_result_Tagged_Map_ptr_Tagged_Map_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_119a5);
    __Cr___make_exception_guard_Lambda_Lambda_135_1d2a4(
        &raw mut guard,
        __uninitialized_move_Tagged_Map_72fc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Tagged_Map_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda::call_Tagged_Map_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_119a5::__complete(&raw mut guard);
    __in_out_result_Tagged_Map_ptr_Tagged_Map_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Tagged_String__c3f9(
    mut __ifirst: *const Tagged_String_,
    __ilast: *const Tagged_String_,
    mut __ofirst: *mut Tagged_String_,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_99ed_Lambda,
) -> __in_out_result_b0c8 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_eb258);
    __Cr___make_exception_guard_Lambda_Lambda_135_f5758(
        &raw mut guard,
        __uninitialized_move_Tagged_String__c3f9_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Tagged_String__ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_99ed_Lambda::call_Tagged_String__ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_eb258::__complete(&raw mut guard);
    __in_out_result_b0c8 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Tagged_String__2115(
    mut __ifirst: *mut Tagged_String_,
    __ilast: *mut Tagged_String_,
    mut __ofirst: *mut Tagged_String_,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_266f_Lambda,
) -> __in_out_result_1fa1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_fcf30);
    __Cr___make_exception_guard_Lambda_Lambda_135_21a44(
        &raw mut guard,
        __uninitialized_move_Tagged_String__2115_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Tagged_String__ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_266f_Lambda::call_Tagged_String__ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_fcf30::__complete(&raw mut guard);
    __in_out_result_1fa1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TranslatedFrame_4cb4(
    mut __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    mut __ofirst: *mut TranslatedFrame,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_0aff_Lambda,
) -> __in_out_result_d73f {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_741fb);
    __Cr___make_exception_guard_Lambda_Lambda_135_16e1e(
        &raw mut guard,
        __uninitialized_move_TranslatedFrame_4cb4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_TranslatedFrame_ptr_ref(&raw mut idx) {
        let p_1 = idx;
        TranslatedFrame::ctor(
            p_1,
            uninitialized_move_0aff_Lambda::call_TranslatedFrame_ptr_ref(&raw const __iter_move, __ifirst),
        );
        p_1;
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_741fb::__complete(&raw mut guard);
    __in_out_result_d73f { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TranslatedValue_383f(
    mut __ifirst: *mut TranslatedValue,
    __ilast: *mut TranslatedValue,
    mut __ofirst: *mut TranslatedValue,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_8d75_Lambda,
) -> __in_out_result_9373 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3e812);
    __Cr___make_exception_guard_Lambda_Lambda_135_70d69(
        &raw mut guard,
        __uninitialized_move_TranslatedValue_383f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_TranslatedValue_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_8d75_Lambda::call_TranslatedValue_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3e812::__complete(&raw mut guard);
    __in_out_result_9373 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Value_Value_ptr_08b4(
    mut __ifirst: *mut WasmIntoJSInlinerImpl_Value,
    __ilast: *mut WasmIntoJSInlinerImpl_Value,
    mut __ofirst: *mut WasmIntoJSInlinerImpl_Value,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_c44f6,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_b78d5 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_6ba94);
    __Cr___make_exception_guard_Lambda_Lambda_135_f5e66(
        &raw mut guard,
        __uninitialized_move_Value_Value_ptr_08b4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.__Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_fde45(&raw mut idx) {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_c44f6::call_Value_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_6ba94::__complete(&raw mut guard);
    __Cr___in_out_result_Value_ptr_Value_ptr_b78d5 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Edge_Edge_ptr_2c4d(
    mut __ifirst: *mut Edge,
    __ilast: *mut Edge,
    mut __ofirst: *mut Edge,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Edge_ptr_Edge_ptr_Lambda,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a6882);
    __Cr___make_exception_guard_Lambda_Lambda_135_b203c(
        &raw mut guard,
        __uninitialized_move_Edge_Edge_ptr_2c4d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Edge_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Edge_ptr_Edge_ptr_Lambda::call_Edge_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a6882::__complete(&raw mut guard);
    __in_out_result_Edge_ptr_Edge_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Instruction_ptr_57f8(
    mut __ifirst: *mut *mut Instruction,
    __ilast: *mut *mut Instruction,
    mut __ofirst: *mut *mut Instruction,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_ac0c_Lambda,
) -> __in_out_result_eae9 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_81409);
    __Cr___make_exception_guard_Lambda_Lambda_135_65601(
        &raw mut guard,
        __uninitialized_move_Instruction_ptr_57f8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Instruction_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_ac0c_Lambda::call_Instruction_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_81409::__complete(&raw mut guard);
    __in_out_result_eae9 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_c90d(
    mut __ifirst: *mut InstructionOperand,
    __ilast: *mut InstructionOperand,
    mut __ofirst: *mut InstructionOperand,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_5b6e_Lambda,
) -> __in_out_result_c888 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_647ea);
    __Cr___make_exception_guard_Lambda_Lambda_135_ff86d(
        &raw mut guard,
        __uninitialized_move_c90d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_InstructionOperand_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_5b6e_Lambda::call_InstructionOperand_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_647ea::__complete(&raw mut guard);
    __in_out_result_c888 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_37f2(
    mut __ifirst: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __ilast: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __ofirst: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_b8a7_Lambda,
) -> __in_out_result_6091 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3c775);
    __Cr___make_exception_guard_Lambda_Lambda_135_2d0d0(
        &raw mut guard,
        __uninitialized_move_37f2_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ScheduleGraphNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_b8a7_Lambda::call_ScheduleGraphNode_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3c775::__complete(&raw mut guard);
    __in_out_result_6091 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_MapRef_fac9(
    mut __ifirst: *const MapRef,
    __ilast: *const MapRef,
    mut __ofirst: *mut MapRef,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_MapRef_ptr_MapRef_ptr_Lambda,
) -> __in_out_result_const_MapRef_ptr_MapRef_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_15e14);
    __Cr___make_exception_guard_Lambda_Lambda_135_e3ebb(
        &raw mut guard,
        __uninitialized_move_MapRef_fac9_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MapRef_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_MapRef_ptr_MapRef_ptr_Lambda::call_MapRef_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_15e14::__complete(&raw mut guard);
    __in_out_result_const_MapRef_ptr_MapRef_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_MapRef_598c(
    mut __ifirst: *mut MapRef,
    __ilast: *mut MapRef,
    mut __ofirst: *mut MapRef,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_MapRef_ptr_MapRef_ptr_Lambda,
) -> __in_out_result_MapRef_ptr_MapRef_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_df606);
    __Cr___make_exception_guard_Lambda_Lambda_135_6c2e3(
        &raw mut guard,
        __uninitialized_move_MapRef_598c_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MapRef_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_MapRef_ptr_MapRef_ptr_Lambda::call_MapRef_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_df606::__complete(&raw mut guard);
    __in_out_result_MapRef_ptr_MapRef_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Node_ptr_444d(
    mut __ifirst: *mut *mut Node,
    __ilast: *mut *mut Node,
    mut __ofirst: *mut *mut Node,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Node_ptr_ptr_Node_ptr_ptr_Lambda,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_01af0);
    __Cr___make_exception_guard_Lambda_Lambda_135_a0117(
        &raw mut guard,
        __uninitialized_move_Node_ptr_444d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Node_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Node_ptr_ptr_Node_ptr_ptr_Lambda::call_Node_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_01af0::__complete(&raw mut guard);
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Block_ptr_e66a(
    mut __ifirst: *mut *mut Block,
    __ilast: *mut *mut Block,
    mut __ofirst: *mut *mut Block,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_67f2a,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c3e70);
    __Cr___make_exception_guard_Lambda_Lambda_135_b39c3(
        &raw mut guard,
        __uninitialized_move_Block_ptr_e66a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_fed7e(&raw mut idx)
    {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_67f2a::call_Block_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c3e70::__complete(&raw mut guard);
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Block_ptr_60d5(
    mut __ifirst: *const *mut Block,
    __ilast: *const *mut Block,
    mut __ofirst: *mut *mut Block,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_cb8f_Lambda,
) -> __in_out_result_e688 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_47a94);
    __Cr___make_exception_guard_Lambda_Lambda_135_3c8aa(
        &raw mut guard,
        __uninitialized_move_Block_ptr_60d5_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_Block_ptr_ptr_ref_Block_ptr_ptr_ref_const_49_fed7e(&raw mut idx)
    {
        rt::new_at(idx, *uninitialized_move_cb8f_Lambda::call_Block_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_47a94::__complete(&raw mut guard);
    __in_out_result_e688 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Instr_Instr_ptr_3d04(
    mut __ifirst: *mut FrameStateData_Instr,
    __ilast: *mut FrameStateData_Instr,
    mut __ofirst: *mut FrameStateData_Instr,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Instr_ptr_Instr_ptr_Lambda,
) -> __in_out_result_Instr_ptr_Instr_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_640d7);
    __Cr___make_exception_guard_Lambda_Lambda_135_a4a3a(
        &raw mut guard,
        __uninitialized_move_Instr_Instr_ptr_3d04_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Instr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Instr_ptr_Instr_ptr_Lambda::call_Instr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_640d7::__complete(&raw mut guard);
    __in_out_result_Instr_ptr_Instr_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_bbd6(
    mut __ifirst: *const MemoryRepresentation,
    __ilast: *const MemoryRepresentation,
    mut __ofirst: *mut MemoryRepresentation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_6611_Lambda,
) -> __in_out_result_6852 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_82a6d);
    __Cr___make_exception_guard_Lambda_Lambda_135_559e9(
        &raw mut guard,
        __uninitialized_move_bbd6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MemoryRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_6611_Lambda::call_MemoryRepresentation_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_82a6d::__complete(&raw mut guard);
    __in_out_result_6852 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_e61d(
    mut __ifirst: *mut MemoryRepresentation,
    __ilast: *mut MemoryRepresentation,
    mut __ofirst: *mut MemoryRepresentation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_3947_Lambda,
) -> __in_out_result_537e {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_fad83);
    __Cr___make_exception_guard_Lambda_Lambda_135_6fecc(
        &raw mut guard,
        __uninitialized_move_e61d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_MemoryRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_3947_Lambda::call_MemoryRepresentation_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_fad83::__complete(&raw mut guard);
    __in_out_result_537e { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_OpIndex_d2e7(
    mut __ifirst: *const OpIndex,
    __ilast: *const OpIndex,
    mut __ofirst: *mut OpIndex,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_OpIndex_ptr_OpIndex_ptr_Lambda,
) -> __in_out_result_const_OpIndex_ptr_OpIndex_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5c93f);
    __Cr___make_exception_guard_Lambda_Lambda_135_1d17a(
        &raw mut guard,
        __uninitialized_move_OpIndex_d2e7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_OpIndex_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_OpIndex_ptr_OpIndex_ptr_Lambda::call_OpIndex_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5c93f::__complete(&raw mut guard);
    __in_out_result_const_OpIndex_ptr_OpIndex_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_OpIndex_de4a(
    mut __ifirst: *mut OpIndex,
    __ilast: *mut OpIndex,
    mut __ofirst: *mut OpIndex,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_OpIndex_ptr_OpIndex_ptr_Lambda,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8b76c);
    __Cr___make_exception_guard_Lambda_Lambda_135_95dd8(
        &raw mut guard,
        __uninitialized_move_OpIndex_de4a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_OpIndex_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_OpIndex_ptr_OpIndex_ptr_Lambda::call_OpIndex_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_8b76c::__complete(&raw mut guard);
    __in_out_result_OpIndex_ptr_OpIndex_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_d667(
    mut __ifirst: *mut RegisterRepresentation,
    __ilast: *mut RegisterRepresentation,
    mut __ofirst: *mut RegisterRepresentation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_1cfd_Lambda,
) -> __in_out_result_46a3 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_26b3d);
    __Cr___make_exception_guard_Lambda_Lambda_135_b7847(
        &raw mut guard,
        __uninitialized_move_d667_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_RegisterRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_1cfd_Lambda::call_RegisterRepresentation_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_26b3d::__complete(&raw mut guard);
    __in_out_result_46a3 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Snapshot_c3f5(
    mut __ifirst: *mut FieldValuesTable_Snapshot,
    __ilast: *mut FieldValuesTable_Snapshot,
    mut __ofirst: *mut FieldValuesTable_Snapshot,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa,
) -> __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_5ca1d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a5b6a);
    __Cr___make_exception_guard_Lambda_Lambda_135_023cc(
        &raw mut guard,
        __uninitialized_move_Snapshot_c3f5_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.__Cr_call_Snapshot_ptr_ref_Snapshot_ptr_ref_const_49_d7429(&raw mut idx)
    {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa::call_Snapshot_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a5b6a::__complete(&raw mut guard);
    __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_5ca1d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Snapshot_0754(
    mut __ifirst: *mut SnapshotTable_ValueType_Snapshot,
    __ilast: *mut SnapshotTable_ValueType_Snapshot,
    mut __ofirst: *mut SnapshotTable_ValueType_Snapshot,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614,
) -> __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_b38d9 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e0e8f);
    __Cr___make_exception_guard_Lambda_Lambda_135_03b52(
        &raw mut guard,
        __uninitialized_move_Snapshot_0754_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.__Cr_call_Snapshot_ptr_ref_Snapshot_ptr_ref_const_49_e1e84(&raw mut idx)
    {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614::call_Snapshot_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e0e8f::__complete(&raw mut guard);
    __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_b38d9 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Case_Case_ptr_68ef(
    mut __ifirst: *mut SwitchOp_Case,
    __ilast: *mut SwitchOp_Case,
    mut __ofirst: *mut SwitchOp_Case,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Case_ptr_Case_ptr_Lambda,
) -> __in_out_result_Case_ptr_Case_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_58c26);
    __Cr___make_exception_guard_Lambda_Lambda_135_476b5(
        &raw mut guard,
        __uninitialized_move_Case_Case_ptr_68ef_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Case_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Case_ptr_Case_ptr_Lambda::call_Case_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_58c26::__complete(&raw mut guard);
    __in_out_result_Case_ptr_Case_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Type_Type_ptr_a497(
    mut __ifirst: *mut Type,
    __ilast: *mut Type,
    mut __ofirst: *mut Type,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Type_ptr_Type_ptr_Lambda,
) -> __in_out_result_Type_ptr_Type_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_027c1);
    __Cr___make_exception_guard_Lambda_Lambda_135_69850(
        &raw mut guard,
        __uninitialized_move_Type_Type_ptr_a497_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Type_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Type_ptr_Type_ptr_Lambda::call_Type_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_027c1::__complete(&raw mut guard);
    __in_out_result_Type_ptr_Type_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_BigInt_a04e(
    mut __ifirst: *mut V_BigInt,
    __ilast: *mut V_BigInt,
    mut __ofirst: *mut V_BigInt,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda,
) -> __in_out_result_V_BigInt_ptr_V_BigInt_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_71b9f);
    __Cr___make_exception_guard_Lambda_Lambda_135_bf553(
        &raw mut guard,
        __uninitialized_move_V_BigInt_a04e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_BigInt_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda::call_V_BigInt_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_71b9f::__complete(&raw mut guard);
    __in_out_result_V_BigInt_ptr_V_BigInt_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Boolean_c299(
    mut __ifirst: *mut V_Boolean,
    __ilast: *mut V_Boolean,
    mut __ofirst: *mut V_Boolean,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda,
) -> __in_out_result_V_Boolean_ptr_V_Boolean_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7c3a2);
    __Cr___make_exception_guard_Lambda_Lambda_135_f54fd(
        &raw mut guard,
        __uninitialized_move_V_Boolean_c299_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Boolean_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda::call_V_Boolean_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_7c3a2::__complete(&raw mut guard);
    __in_out_result_V_Boolean_ptr_V_Boolean_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_HeapObject_fbf8(
    mut __ifirst: *mut V_HeapObject,
    __ilast: *mut V_HeapObject,
    mut __ofirst: *mut V_HeapObject,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_HeapObject_ptr_72ee_Lambda,
) -> __in_out_result_V_HeapObject_ptr_2457 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_67824);
    __Cr___make_exception_guard_Lambda_Lambda_135_ac350(
        &raw mut guard,
        __uninitialized_move_V_HeapObject_fbf8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_HeapObject_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_HeapObject_ptr_72ee_Lambda::call_V_HeapObject_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_67824::__complete(&raw mut guard);
    __in_out_result_V_HeapObject_ptr_2457 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_e184(
    mut __ifirst: *mut V_InternalizedString,
    __ilast: *mut V_InternalizedString,
    mut __ofirst: *mut V_InternalizedString,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_1bd9_Lambda,
) -> __in_out_result_6698 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_48464);
    __Cr___make_exception_guard_Lambda_Lambda_135_fdbc8(
        &raw mut guard,
        __uninitialized_move_e184_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_InternalizedString_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_1bd9_Lambda::call_V_InternalizedString_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_48464::__complete(&raw mut guard);
    __in_out_result_6698 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Map_V_Map_ptr_c8f6(
    mut __ifirst: *mut V_Map,
    __ilast: *mut V_Map,
    mut __ofirst: *mut V_Map,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda,
) -> __in_out_result_V_Map_ptr_V_Map_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3173b);
    __Cr___make_exception_guard_Lambda_Lambda_135_88282(
        &raw mut guard,
        __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Map_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda::call_V_Map_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3173b::__complete(&raw mut guard);
    __in_out_result_V_Map_ptr_V_Map_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Object_5942(
    mut __ifirst: *mut V_Object,
    __ilast: *mut V_Object,
    mut __ofirst: *mut V_Object,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda,
) -> __in_out_result_V_Object_ptr_V_Object_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d47a2);
    __Cr___make_exception_guard_Lambda_Lambda_135_ac5ef(
        &raw mut guard,
        __uninitialized_move_V_Object_5942_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Object_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda::call_V_Object_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d47a2::__complete(&raw mut guard);
    __in_out_result_V_Object_ptr_V_Object_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Smi_V_Smi_ptr_28fe(
    mut __ifirst: *mut V_Smi,
    __ilast: *mut V_Smi,
    mut __ofirst: *mut V_Smi,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda,
) -> __in_out_result_V_Smi_ptr_V_Smi_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_9ea8d);
    __Cr___make_exception_guard_Lambda_Lambda_135_f372f(
        &raw mut guard,
        __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Smi_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda::call_V_Smi_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_9ea8d::__complete(&raw mut guard);
    __in_out_result_V_Smi_ptr_V_Smi_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_String__c91e(
    mut __ifirst: *mut V_String_,
    __ilast: *mut V_String_,
    mut __ofirst: *mut V_String_,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_String__ptr_V_String__ptr_Lambda,
) -> __in_out_result_V_String__ptr_V_String__ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_69049);
    __Cr___make_exception_guard_Lambda_Lambda_135_ee9fb(
        &raw mut guard,
        __uninitialized_move_V_String__c91e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_String__ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_String__ptr_V_String__ptr_Lambda::call_V_String__ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_69049::__complete(&raw mut guard);
    __in_out_result_V_String__ptr_V_String__ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_dd57(
    mut __ifirst: *mut V_4d42,
    __ilast: *mut V_4d42,
    mut __ofirst: *mut V_4d42,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_3d3f_Lambda,
) -> __in_out_result_91d0 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d7a0e);
    __Cr___make_exception_guard_Lambda_Lambda_135_5d672(
        &raw mut guard,
        __uninitialized_move_dd57_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_0595(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_3d3f_Lambda::call_2aa6(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d7a0e::__complete(&raw mut guard);
    __in_out_result_91d0 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_d71b(
    mut __ifirst: *mut V_Union_HeapNumber_Undefined,
    __ilast: *mut V_Union_HeapNumber_Undefined,
    mut __ofirst: *mut V_Union_HeapNumber_Undefined,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_5dfd_Lambda,
) -> __in_out_result_dc2b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f5fe9);
    __Cr___make_exception_guard_Lambda_Lambda_135_c968e(
        &raw mut guard,
        __uninitialized_move_d71b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_0d25(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_5dfd_Lambda::call_c0de(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f5fe9::__complete(&raw mut guard);
    __in_out_result_dc2b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_e808(
    mut __ifirst: *mut V_Union_Smi_HeapNumber_Undefined,
    __ilast: *mut V_Union_Smi_HeapNumber_Undefined,
    mut __ofirst: *mut V_Union_Smi_HeapNumber_Undefined,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_8713_Lambda,
) -> __in_out_result_563d {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d40e3);
    __Cr___make_exception_guard_Lambda_Lambda_135_98635(
        &raw mut guard,
        __uninitialized_move_e808_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_31c5(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_8713_Lambda::call_75cf(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d40e3::__complete(&raw mut guard);
    __in_out_result_563d { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Number_ee65(
    mut __ifirst: *mut V_Number,
    __ilast: *mut V_Number,
    mut __ofirst: *mut V_Number,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Number_ptr_V_Number_ptr_Lambda,
) -> __in_out_result_V_Number_ptr_V_Number_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d6e15);
    __Cr___make_exception_guard_Lambda_Lambda_135_edfab(
        &raw mut guard,
        __uninitialized_move_V_Number_ee65_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Number_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Number_ptr_V_Number_ptr_Lambda::call_V_Number_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d6e15::__complete(&raw mut guard);
    __in_out_result_V_Number_ptr_V_Number_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_WasmFuncRef_81f7(
    mut __ifirst: *mut V_WasmFuncRef,
    __ilast: *mut V_WasmFuncRef,
    mut __ofirst: *mut V_WasmFuncRef,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_add5_Lambda,
) -> __in_out_result_d7aa {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_66519);
    __Cr___make_exception_guard_Lambda_Lambda_135_efe68(
        &raw mut guard,
        __uninitialized_move_V_WasmFuncRef_81f7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_WasmFuncRef_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_add5_Lambda::call_V_WasmFuncRef_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_66519::__complete(&raw mut guard);
    __in_out_result_d7aa { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Any_V_Any_ptr_67b7(
    mut __ifirst: *mut V_Any,
    __ilast: *mut V_Any,
    mut __ofirst: *mut V_Any,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda,
) -> __in_out_result_V_Any_ptr_V_Any_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3b8f5);
    __Cr___make_exception_guard_Lambda_Lambda_135_3928b(
        &raw mut guard,
        __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Any_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda::call_V_Any_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3b8f5::__complete(&raw mut guard);
    __in_out_result_V_Any_ptr_V_Any_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Float64_7c9a(
    mut __ifirst: *mut V_Float64,
    __ilast: *mut V_Float64,
    mut __ofirst: *mut V_Float64,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda,
) -> __in_out_result_V_Float64_ptr_V_Float64_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_98bde);
    __Cr___make_exception_guard_Lambda_Lambda_135_31bb6(
        &raw mut guard,
        __uninitialized_move_V_Float64_7c9a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Float64_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda::call_V_Float64_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_98bde::__complete(&raw mut guard);
    __in_out_result_V_Float64_ptr_V_Float64_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Word32_f28a(
    mut __ifirst: *mut V_Word32,
    __ilast: *mut V_Word32,
    mut __ofirst: *mut V_Word32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda,
) -> __in_out_result_V_Word32_ptr_V_Word32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e4b1f);
    __Cr___make_exception_guard_Lambda_Lambda_135_d7a18(
        &raw mut guard,
        __uninitialized_move_V_Word32_f28a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Word32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda::call_V_Word32_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e4b1f::__complete(&raw mut guard);
    __in_out_result_V_Word32_ptr_V_Word32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_V_Word64_2ccc(
    mut __ifirst: *mut V_Word64,
    __ilast: *mut V_Word64,
    mut __ofirst: *mut V_Word64,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda,
) -> __in_out_result_V_Word64_ptr_V_Word64_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3f34a);
    __Cr___make_exception_guard_Lambda_Lambda_135_7c636(
        &raw mut guard,
        __uninitialized_move_V_Word64_2ccc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_V_Word64_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda::call_V_Word64_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3f34a::__complete(&raw mut guard);
    __in_out_result_V_Word64_ptr_V_Word64_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_f5b2(
    mut __ifirst: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    __ilast: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    mut __ofirst: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_d392_Lambda,
) -> __in_out_result_3ac8 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_35a7a);
    __Cr___make_exception_guard_Lambda_Lambda_135_c581e(
        &raw mut guard,
        __uninitialized_move_f5b2_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_401b(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_d392_Lambda::call_2077(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_35a7a::__complete(&raw mut guard);
    __in_out_result_3ac8 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_DotCandidate_67c4(
    mut __ifirst: *mut WasmShuffleAnalyzer_DotCandidate,
    __ilast: *mut WasmShuffleAnalyzer_DotCandidate,
    mut __ofirst: *mut WasmShuffleAnalyzer_DotCandidate,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_DotCandidate_ptr_b792_Lambda,
) -> __in_out_result_DotCandidate_ptr_47ec {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_867d9);
    __Cr___make_exception_guard_Lambda_Lambda_135_9e7b4(
        &raw mut guard,
        __uninitialized_move_DotCandidate_67c4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_DotCandidate_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_DotCandidate_ptr_b792_Lambda::call_DotCandidate_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_867d9::__complete(&raw mut guard);
    __in_out_result_DotCandidate_ptr_47ec { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_6124(
    mut __ifirst: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __ilast: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    mut __ofirst: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_fbcc_Lambda,
) -> __in_out_result_c592 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_96e4d);
    __Cr___make_exception_guard_Lambda_Lambda_135_b92e6(
        &raw mut guard,
        __uninitialized_move_6124_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_NarrowShuffleCandidate_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_fbcc_Lambda::call_NarrowShuffleCandidate_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_96e4d::__complete(&raw mut guard);
    __in_out_result_c592 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ShuffleWindow_f546(
    mut __ifirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ilast: *mut WasmShuffleAnalyzer_ShuffleWindow,
    mut __ofirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_1c34_Lambda,
) -> __in_out_result_62d3 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_efd3f);
    __Cr___make_exception_guard_Lambda_Lambda_135_1ee4e(
        &raw mut guard,
        __uninitialized_move_ShuffleWindow_f546_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ShuffleWindow_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_1c34_Lambda::call_ShuffleWindow_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_efd3f::__complete(&raw mut guard);
    __in_out_result_62d3 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Move_Move_ptr_52cc(
    mut __ifirst: *mut ExceptionHandlerTrampolineBuilder_Move,
    __ilast: *mut ExceptionHandlerTrampolineBuilder_Move,
    mut __ofirst: *mut ExceptionHandlerTrampolineBuilder_Move,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Move_ptr_Move_ptr_Lambda,
) -> __in_out_result_Move_ptr_Move_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8b5dd);
    __Cr___make_exception_guard_Lambda_Lambda_135_d918e(
        &raw mut guard,
        __uninitialized_move_Move_Move_ptr_52cc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Move_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Move_ptr_Move_ptr_Lambda::call_Move_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_8b5dd::__complete(&raw mut guard);
    __in_out_result_Move_ptr_Move_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_BasicBlock_ptr_82eb(
    mut __ifirst: *mut *mut BasicBlock,
    __ilast: *mut *mut BasicBlock,
    mut __ofirst: *mut *mut BasicBlock,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_130a_Lambda,
) -> __in_out_result_bbb5 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_25334);
    __Cr___make_exception_guard_Lambda_Lambda_135_d2924(
        &raw mut guard,
        __uninitialized_move_BasicBlock_ptr_82eb_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_const_49_d65fc(&raw mut idx)
    {
        rt::new_at(idx, *uninitialized_move_130a_Lambda::call_BasicBlock_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_25334::__complete(&raw mut guard);
    __in_out_result_bbb5 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_BasicBlock_ptr_88bf(
    mut __ifirst: *const *mut BasicBlock,
    __ilast: *const *mut BasicBlock,
    mut __ofirst: *mut *mut BasicBlock,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_c66b_Lambda,
) -> __in_out_result_0651 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_1508f);
    __Cr___make_exception_guard_Lambda_Lambda_135_5ae5c(
        &raw mut guard,
        __uninitialized_move_BasicBlock_ptr_88bf_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_BasicBlock_ptr_ptr_ref_BasicBlock_ptr_ptr_ref_const_49_d65fc(&raw mut idx)
    {
        rt::new_at(idx, *uninitialized_move_c66b_Lambda::call_BasicBlock_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_1508f::__complete(&raw mut guard);
    __in_out_result_0651 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ControlNode_ptr_5787(
    mut __ifirst: *mut *mut ControlNode,
    __ilast: *mut *mut ControlNode,
    mut __ofirst: *mut *mut ControlNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_8803_Lambda,
) -> __in_out_result_4002 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b37fb);
    __Cr___make_exception_guard_Lambda_Lambda_135_a9f2c(
        &raw mut guard,
        __uninitialized_move_ControlNode_ptr_5787_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ControlNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_8803_Lambda::call_ControlNode_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b37fb::__complete(&raw mut guard);
    __in_out_result_4002 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_3d69(
    mut __ifirst: *mut *mut InlinedAllocation,
    __ilast: *mut *mut InlinedAllocation,
    mut __ofirst: *mut *mut InlinedAllocation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_c022_Lambda,
) -> __in_out_result_bb83 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_b1b67);
    __Cr___make_exception_guard_Lambda_Lambda_135_9b216(
        &raw mut guard,
        __uninitialized_move_3d69_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_InlinedAllocation_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_c022_Lambda::call_InlinedAllocation_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_b1b67::__complete(&raw mut guard);
    __in_out_result_bb83 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_3319(
    mut __ifirst: *mut *mut KnaMap_58f6_LeafNode,
    __ilast: *mut *mut KnaMap_58f6_LeafNode,
    mut __ofirst: *mut *mut KnaMap_58f6_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_155c_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_81c8 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e9fa6);
    __Cr___make_exception_guard_Lambda_Lambda_135_bee1b(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_3319_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_ae13b(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_155c_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e9fa6::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_81c8 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_6ab6(
    mut __ifirst: *mut *mut KnaMap_58f6_TreeNodeBase,
    __ilast: *mut *mut KnaMap_58f6_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_58f6_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_547e_Lambda,
) -> __in_out_result_cbe7 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_44b9f);
    __Cr___make_exception_guard_Lambda_Lambda_135_784ca(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_6ab6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_15a26(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_547e_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_44b9f::__complete(&raw mut guard);
    __in_out_result_cbe7 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_e430(
    mut __ifirst: *mut *mut KnaMap_0f6e_LeafNode,
    __ilast: *mut *mut KnaMap_0f6e_LeafNode,
    mut __ofirst: *mut *mut KnaMap_0f6e_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_cc15 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_2a86f);
    __Cr___make_exception_guard_Lambda_Lambda_135_c01d8(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_e430_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_d7d69(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_2a86f::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_cc15 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_baa3(
    mut __ifirst: *mut *mut KnaMap_0f6e_TreeNodeBase,
    __ilast: *mut *mut KnaMap_0f6e_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_0f6e_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_b912_Lambda,
) -> __in_out_result_d874 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_70525);
    __Cr___make_exception_guard_Lambda_Lambda_135_db734(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_96dfe(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_b912_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_70525::__complete(&raw mut guard);
    __in_out_result_d874 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_ce71(
    mut __ifirst: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    __ilast: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    mut __ofirst: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_811d_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_65d8 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_85eb9);
    __Cr___make_exception_guard_Lambda_Lambda_135_1bc94(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_ce71_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_e6c05(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_811d_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_85eb9::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_65d8 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_9389(
    mut __ifirst: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    __ilast: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_d44d_Lambda,
) -> __in_out_result_5930 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_2eb8a);
    __Cr___make_exception_guard_Lambda_Lambda_135_3930f(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_9389_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_6e60b(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_d44d_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_2eb8a::__complete(&raw mut guard);
    __in_out_result_5930 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_ecd8(
    mut __ifirst: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    __ilast: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    mut __ofirst: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_5660 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_448b7);
    __Cr___make_exception_guard_Lambda_Lambda_135_5dd7c(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_ecd8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_de462(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_448b7::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_5660 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_b33e(
    mut __ifirst: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    __ilast: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_9c27_Lambda,
) -> __in_out_result_d06c {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_70f6d);
    __Cr___make_exception_guard_Lambda_Lambda_135_e7032(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_61058(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_9c27_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_70f6d::__complete(&raw mut guard);
    __in_out_result_d06c { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_6da6(
    mut __ifirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    mut __ofirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_2651_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_dac5 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7b330);
    __Cr___make_exception_guard_Lambda_Lambda_135_9671b(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_6da6_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_b8ea2(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_2651_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_7b330::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_dac5 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_2dca(
    mut __ifirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_2999_Lambda,
) -> __in_out_result_5443 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_54f7b);
    __Cr___make_exception_guard_Lambda_Lambda_135_2a984(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_051fc(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_2999_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_54f7b::__complete(&raw mut guard);
    __in_out_result_5443 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_c95a(
    mut __ifirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    mut __ofirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_c1c5 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_53c37);
    __Cr___make_exception_guard_Lambda_Lambda_135_c1177(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_c95a_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_8ffad(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_53c37::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_c1c5 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_31cc(
    mut __ifirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_eefd_Lambda,
) -> __in_out_result_a253 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_269ce);
    __Cr___make_exception_guard_Lambda_Lambda_135_d6574(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_71c6e(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_eefd_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_269ce::__complete(&raw mut guard);
    __in_out_result_a253 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_UntaggingKind_5c2b(
    mut __ifirst: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __ilast: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    mut __ofirst: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f62b_Lambda,
) -> __in_out_result_d2db {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3616c);
    __Cr___make_exception_guard_Lambda_Lambda_135_69c16(
        &raw mut guard,
        __uninitialized_move_UntaggingKind_5c2b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_UntaggingKind_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_f62b_Lambda::call_UntaggingKind_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_3616c::__complete(&raw mut guard);
    __in_out_result_d2db { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ValueNode_ptr_1952(
    mut __ifirst: *mut *mut ValueNode,
    __ilast: *mut *mut ValueNode,
    mut __ofirst: *mut *mut ValueNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_20f7_Lambda,
) -> __in_out_result_23f2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_37528);
    __Cr___make_exception_guard_Lambda_Lambda_135_c52b5(
        &raw mut guard,
        __uninitialized_move_ValueNode_ptr_1952_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ValueNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_20f7_Lambda::call_ValueNode_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_37528::__complete(&raw mut guard);
    __in_out_result_23f2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ValueNode_ptr_456e(
    mut __ifirst: *const *mut ValueNode,
    __ilast: *const *mut ValueNode,
    mut __ofirst: *mut *mut ValueNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_12f2_Lambda,
) -> __in_out_result_c0b7 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8025b);
    __Cr___make_exception_guard_Lambda_Lambda_135_5b2d5(
        &raw mut guard,
        __uninitialized_move_ValueNode_ptr_456e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ValueNode_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_12f2_Lambda::call_ValueNode_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_8025b::__complete(&raw mut guard);
    __in_out_result_c0b7 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_CharacterRange_caf4(
    mut __ifirst: *mut CharacterRange,
    __ilast: *mut CharacterRange,
    mut __ofirst: *mut CharacterRange,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_9307_Lambda,
) -> __in_out_result_bf4b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_da31f);
    __Cr___make_exception_guard_Lambda_Lambda_135_652b8(
        &raw mut guard,
        __uninitialized_move_CharacterRange_caf4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_CharacterRange_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_9307_Lambda::call_CharacterRange_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_da31f::__complete(&raw mut guard);
    __in_out_result_bf4b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Interval_5a16(
    mut __ifirst: *mut Interval,
    __ilast: *mut Interval,
    mut __ofirst: *mut Interval,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Interval_ptr_Interval_ptr_Lambda,
) -> __in_out_result_Interval_ptr_Interval_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4f5a3);
    __Cr___make_exception_guard_Lambda_Lambda_135_01215(
        &raw mut guard,
        __uninitialized_move_Interval_5a16_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Interval_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Interval_ptr_Interval_ptr_Lambda::call_Interval_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4f5a3::__complete(&raw mut guard);
    __in_out_result_Interval_ptr_Interval_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Tree_ptr_66ce(
    mut __ifirst: *mut *mut Tree,
    __ilast: *mut *mut Tree,
    mut __ofirst: *mut *mut Tree,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr_Lambda,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f16b4);
    __Cr___make_exception_guard_Lambda_Lambda_135_5b1e3(
        &raw mut guard,
        __uninitialized_move_Tree_ptr_66ce_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Tree_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr_Lambda::call_Tree_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f16b4::__complete(&raw mut guard);
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Value_Value_ptr_c59e(
    mut __ifirst: *mut Value,
    __ilast: *mut Value,
    mut __ofirst: *mut Value,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_29f09,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_46cb2 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_9aaf4);
    __Cr___make_exception_guard_Lambda_Lambda_135_f237f(
        &raw mut guard,
        __uninitialized_move_Value_Value_ptr_c59e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.__Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_612ef(&raw mut idx) {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_29f09::call_Value_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_9aaf4::__complete(&raw mut guard);
    __Cr___in_out_result_Value_ptr_Value_ptr_46cb2 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_CallTarget_c4e0(
    mut __ifirst: *mut CallTarget,
    __ilast: *mut CallTarget,
    mut __ofirst: *mut CallTarget,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_CallTarget_ptr_CallTarget_ptr_Lambda,
) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_73ce5);
    __Cr___make_exception_guard_Lambda_Lambda_135_54922(
        &raw mut guard,
        __uninitialized_move_CallTarget_c4e0_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_CallTarget_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_CallTarget_ptr_CallTarget_ptr_Lambda::call_CallTarget_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_73ce5::__complete(&raw mut guard);
    __in_out_result_CallTarget_ptr_CallTarget_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Value_Value_ptr_1670(
    mut __ifirst: *mut ConstantExpressionInterface_Value,
    __ilast: *mut ConstantExpressionInterface_Value,
    mut __ofirst: *mut ConstantExpressionInterface_Value,
    __stop_moving: __always_false,
    __iter_move: __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_18dd5,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_1260b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_101cd);
    __Cr___make_exception_guard_Lambda_Lambda_135_ae65b(
        &raw mut guard,
        __uninitialized_move_Value_Value_ptr_1670_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.__Cr_call_Value_ptr_ref_Value_ptr_ref_const_49_44b93(&raw mut idx) {
        rt::new_at(
            idx,
            *__Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_18dd5::call_Value_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_101cd::__complete(&raw mut guard);
    __Cr___in_out_result_Value_ptr_Value_ptr_1260b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LiftoffRegister_8f1d(
    mut __ifirst: *mut LiftoffRegister,
    __ilast: *mut LiftoffRegister,
    mut __ofirst: *mut LiftoffRegister,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_6e55_Lambda,
) -> __in_out_result_1101 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0f590);
    __Cr___make_exception_guard_Lambda_Lambda_135_ef6d7(
        &raw mut guard,
        __uninitialized_move_LiftoffRegister_8f1d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_LiftoffRegister_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_6e55_Lambda::call_LiftoffRegister_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0f590::__complete(&raw mut guard);
    __in_out_result_1101 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Slot_Slot_ptr_497b(
    mut __ifirst: *mut LiftoffStackSlots_Slot,
    __ilast: *mut LiftoffStackSlots_Slot,
    mut __ofirst: *mut LiftoffStackSlots_Slot,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Slot_ptr_Slot_ptr_Lambda,
) -> __in_out_result_Slot_ptr_Slot_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_020ed);
    __Cr___make_exception_guard_Lambda_Lambda_135_da011(
        &raw mut guard,
        __uninitialized_move_Slot_Slot_ptr_497b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Slot_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Slot_ptr_Slot_ptr_Lambda::call_Slot_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_020ed::__complete(&raw mut guard);
    __in_out_result_Slot_ptr_Slot_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LiftoffVarState_1ddc(
    mut __ifirst: *mut LiftoffVarState,
    __ilast: *mut LiftoffVarState,
    mut __ofirst: *mut LiftoffVarState,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_ac8b_Lambda,
) -> __in_out_result_654a {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4a6f9);
    __Cr___make_exception_guard_Lambda_Lambda_135_02f43(
        &raw mut guard,
        __uninitialized_move_LiftoffVarState_1ddc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_LiftoffVarState_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_ac8b_Lambda::call_LiftoffVarState_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4a6f9::__complete(&raw mut guard);
    __in_out_result_654a { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_ValueType_eb35(
    mut __ifirst: *mut ValueType,
    __ilast: *mut ValueType,
    mut __ofirst: *mut ValueType,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_ValueType_ptr_ValueType_ptr_Lambda,
) -> __in_out_result_ValueType_ptr_ValueType_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5626e);
    __Cr___make_exception_guard_Lambda_Lambda_135_8cfca(
        &raw mut guard,
        __uninitialized_move_ValueType_eb35_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_ValueType_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_ValueType_ptr_ValueType_ptr_Lambda::call_ValueType_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5626e::__complete(&raw mut guard);
    __in_out_result_ValueType_ptr_ValueType_ptr { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_BigInt_a04e_Lambda {
    pub __ofirst: *mut *mut V_BigInt,
    pub __idx: *mut *mut V_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_2875_Lambda {
    pub __ofirst: *mut *mut pair_ValueNode_ptr_Field,
    pub __idx: *mut *mut pair_ValueNode_ptr_Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda {
    pub __ofirst: *mut *mut V_Map,
    pub __idx: *mut *mut V_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Tagged_Map_72fc_Lambda {
    pub __ofirst: *mut *mut Tagged_Map,
    pub __idx: *mut *mut Tagged_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_d667_Lambda {
    pub __ofirst: *mut *mut RegisterRepresentation,
    pub __idx: *mut *mut RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_092e_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_Object,
    pub __idx: *mut *mut DirectHandleUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_FrameSummary_c92a_Lambda {
    pub __ofirst: *mut *mut FrameSummary,
    pub __idx: *mut *mut FrameSummary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_d71b_Lambda {
    pub __ofirst: *mut *mut V_Union_HeapNumber_Undefined,
    pub __idx: *mut *mut V_Union_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Boolean_c299_Lambda {
    pub __ofirst: *mut *mut V_Boolean,
    pub __idx: *mut *mut V_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_8522_Lambda {
    pub __ofirst: *mut *mut pair_InstanceType_MapRef,
    pub __idx: *mut *mut pair_InstanceType_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_2c7c_Lambda {
    pub __ofirst: *mut *mut pair_InstanceType_MapRef,
    pub __idx: *mut *mut pair_InstanceType_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Type_Type_ptr_a497_Lambda {
    pub __ofirst: *mut *mut Type,
    pub __idx: *mut *mut Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_e808_Lambda {
    pub __ofirst: *mut *mut V_Union_Smi_HeapNumber_Undefined,
    pub __idx: *mut *mut V_Union_Smi_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Name_Name_ptr_019f_Lambda {
    pub __ofirst: *mut *mut FuncNameInferrer_Name,
    pub __idx: *mut *mut FuncNameInferrer_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Vector_const_u8_0f99_Lambda {
    pub __ofirst: *mut *mut Vector_const_u8,
    pub __idx: *mut *mut Vector_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_6124_Lambda {
    pub __ofirst: *mut *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    pub __idx: *mut *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Value_Value_ptr_08b4_Lambda {
    pub __ofirst: *mut *mut WasmIntoJSInlinerImpl_Value,
    pub __idx: *mut *mut WasmIntoJSInlinerImpl_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Move_Move_ptr_52cc_Lambda {
    pub __ofirst: *mut *mut ExceptionHandlerTrampolineBuilder_Move,
    pub __idx: *mut *mut ExceptionHandlerTrampolineBuilder_Move,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_RangeUseCount_8623_Lambda {
    pub __ofirst: *mut *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    pub __idx: *mut *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_WasmFuncRef_81f7_Lambda {
    pub __ofirst: *mut *mut V_WasmFuncRef,
    pub __idx: *mut *mut V_WasmFuncRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Float64_7c9a_Lambda {
    pub __ofirst: *mut *mut V_Float64,
    pub __idx: *mut *mut V_Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_f5b2_Lambda {
    pub __ofirst: *mut *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    pub __idx: *mut *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_CharacterRange_caf4_Lambda {
    pub __ofirst: *mut *mut CharacterRange,
    pub __idx: *mut *mut CharacterRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TranslatedValue_383f_Lambda {
    pub __ofirst: *mut *mut TranslatedValue,
    pub __idx: *mut *mut TranslatedValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Snapshot_c3f5_Lambda {
    pub __ofirst: *mut *mut FieldValuesTable_Snapshot,
    pub __idx: *mut *mut FieldValuesTable_Snapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_4fbf_Lambda {
    pub __ofirst: *mut *mut ContinuationRecord,
    pub __idx: *mut *mut ContinuationRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Interval_5a16_Lambda {
    pub __ofirst: *mut *mut Interval,
    pub __idx: *mut *mut Interval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_98b9_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_JSAny,
    pub __idx: *mut *mut DirectHandleUnchecked_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_4c0c_Lambda {
    pub __ofirst: *mut *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __idx: *mut *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Number_ee65_Lambda {
    pub __ofirst: *mut *mut V_Number,
    pub __idx: *mut *mut V_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Edge_Edge_ptr_2c4d_Lambda {
    pub __ofirst: *mut *mut Edge,
    pub __idx: *mut *mut Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_bbd6_Lambda {
    pub __ofirst: *mut *mut MemoryRepresentation,
    pub __idx: *mut *mut MemoryRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_e61d_Lambda {
    pub __ofirst: *mut *mut MemoryRepresentation,
    pub __idx: *mut *mut MemoryRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_UntaggingKind_5c2b_Lambda {
    pub __ofirst: *mut *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub __idx: *mut *mut MaglevPhiRepresentationSelector_UntaggingKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Handle_Object_9f8f_Lambda {
    pub __ofirst: *mut *mut Handle_Object,
    pub __idx: *mut *mut Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ValueType_eb35_Lambda {
    pub __ofirst: *mut *mut ValueType,
    pub __idx: *mut *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ReplacementPart_1fcd_Lambda {
    pub __ofirst: *mut *mut CompiledReplacement_ReplacementPart,
    pub __idx: *mut *mut CompiledReplacement_ReplacementPart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_c54e_Lambda {
    pub __ofirst: *mut *mut tuple_ValueNode_ptr_i32,
    pub __idx: *mut *mut tuple_ValueNode_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Snapshot_0754_Lambda {
    pub __ofirst: *mut *mut SnapshotTable_ValueType_Snapshot,
    pub __idx: *mut *mut SnapshotTable_ValueType_Snapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Object_5942_Lambda {
    pub __ofirst: *mut *mut V_Object,
    pub __idx: *mut *mut V_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Word64_2ccc_Lambda {
    pub __ofirst: *mut *mut V_Word64,
    pub __idx: *mut *mut V_Word64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_8f4b_Lambda {
    pub __ofirst: *mut *mut MachineRepresentation,
    pub __idx: *mut *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Word32_f28a_Lambda {
    pub __ofirst: *mut *mut V_Word32,
    pub __idx: *mut *mut V_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Value_Value_ptr_c59e_Lambda {
    pub __ofirst: *mut *mut Value,
    pub __idx: *mut *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Handle_Map_89c1_Lambda {
    pub __ofirst: *mut *mut Handle_Map,
    pub __idx: *mut *mut Handle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_MapRef_598c_Lambda {
    pub __ofirst: *mut *mut MapRef,
    pub __idx: *mut *mut MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_MapRef_fac9_Lambda {
    pub __ofirst: *mut *mut MapRef,
    pub __idx: *mut *mut MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_c90d_Lambda {
    pub __ofirst: *mut *mut InstructionOperand,
    pub __idx: *mut *mut InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LiftoffVarState_1ddc_Lambda {
    pub __ofirst: *mut *mut LiftoffVarState,
    pub __idx: *mut *mut LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_354f_Lambda {
    pub __ofirst: *mut *mut pair_const_PhiOp_ptr_const_OpIndex,
    pub __idx: *mut *mut pair_const_PhiOp_ptr_const_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LiftoffRegister_8f1d_Lambda {
    pub __ofirst: *mut *mut LiftoffRegister,
    pub __idx: *mut *mut LiftoffRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_18ea_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_Map,
    pub __idx: *mut *mut DirectHandleUnchecked_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_e184_Lambda {
    pub __ofirst: *mut *mut V_InternalizedString,
    pub __idx: *mut *mut V_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Value_Value_ptr_1670_Lambda {
    pub __ofirst: *mut *mut ConstantExpressionInterface_Value,
    pub __idx: *mut *mut ConstantExpressionInterface_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ScriptData_72ab_Lambda {
    pub __ofirst: *mut *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    pub __idx: *mut *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_CallTarget_c4e0_Lambda {
    pub __ofirst: *mut *mut CallTarget,
    pub __idx: *mut *mut CallTarget,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_MachineType_988d_Lambda {
    pub __ofirst: *mut *mut MachineType,
    pub __idx: *mut *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_0898_Lambda {
    pub __ofirst: *mut *mut Tagged_HeapObject,
    pub __idx: *mut *mut Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Case_Case_ptr_68ef_Lambda {
    pub __ofirst: *mut *mut SwitchOp_Case,
    pub __idx: *mut *mut SwitchOp_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ExportClauseData_aad4_Lambda {
    pub __ofirst: *mut *mut Parser_ExportClauseData,
    pub __idx: *mut *mut Parser_ExportClauseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_dd57_Lambda {
    pub __ofirst: *mut *mut V_4d42,
    pub __idx: *mut *mut V_4d42,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_String__c91e_Lambda {
    pub __ofirst: *mut *mut V_String_,
    pub __idx: *mut *mut V_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_DotCandidate_67c4_Lambda {
    pub __ofirst: *mut *mut WasmShuffleAnalyzer_DotCandidate,
    pub __idx: *mut *mut WasmShuffleAnalyzer_DotCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda {
    pub __ofirst: *mut *mut V_Smi,
    pub __idx: *mut *mut V_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ShuffleWindow_f546_Lambda {
    pub __ofirst: *mut *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub __idx: *mut *mut WasmShuffleAnalyzer_ShuffleWindow,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Slot_Slot_ptr_497b_Lambda {
    pub __ofirst: *mut *mut LiftoffStackSlots_Slot,
    pub __idx: *mut *mut LiftoffStackSlots_Slot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Instr_Instr_ptr_3d04_Lambda {
    pub __ofirst: *mut *mut FrameStateData_Instr,
    pub __idx: *mut *mut FrameStateData_Instr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TranslatedFrame_4cb4_Lambda {
    pub __ofirst: *mut *mut TranslatedFrame,
    pub __idx: *mut *mut TranslatedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_HeapObject_fbf8_Lambda {
    pub __ofirst: *mut *mut V_HeapObject,
    pub __idx: *mut *mut V_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_dc3d_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_JSGeneratorObject,
    pub __idx: *mut *mut DirectHandleUnchecked_JSGeneratorObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda {
    pub __ofirst: *mut *mut V_Any,
    pub __idx: *mut *mut V_Any,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_757b_Lambda {
    pub __ofirst: *mut *mut Isolate_UseCounterFeature,
    pub __idx: *mut *mut Isolate_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_AddressRegion_79bb_Lambda {
    pub __ofirst: *mut *mut AddressRegion,
    pub __idx: *mut *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_AddressRegion_d533_Lambda {
    pub __ofirst: *mut *mut AddressRegion,
    pub __idx: *mut *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_5d5a_Lambda {
    pub __ofirst: *mut *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __idx: *mut *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_acb0_Lambda {
    pub __ofirst: *mut *mut HeapObjectReferenceType,
    pub __idx: *mut *mut HeapObjectReferenceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_JsonProperty_59b7_Lambda {
    pub __ofirst: *mut *mut JsonProperty,
    pub __idx: *mut *mut JsonProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Tagged_String__c3f9_Lambda {
    pub __ofirst: *mut *mut Tagged_String_,
    pub __idx: *mut *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Tagged_String__2115_Lambda {
    pub __ofirst: *mut *mut Tagged_String_,
    pub __idx: *mut *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_a141_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_String_,
    pub __idx: *mut *mut DirectHandleUnchecked_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_OpIndex_d2e7_Lambda {
    pub __ofirst: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_OpIndex_de4a_Lambda {
    pub __ofirst: *mut *mut OpIndex,
    pub __idx: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_73a7_Lambda {
    pub __ofirst: *mut *mut *const Simd128ShuffleOp,
    pub __idx: *mut *mut *const Simd128ShuffleOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_1a0e_Lambda {
    pub __ofirst: *mut *mut *const BasicBlock,
    pub __idx: *mut *mut *const BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_const_Block_ptr_9a18_Lambda {
    pub __ofirst: *mut *mut *const Block,
    pub __idx: *mut *mut *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_306e_Lambda {
    pub __ofirst: *mut *mut *const Operation,
    pub __idx: *mut *mut *const Operation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_4d5e_Lambda {
    pub __ofirst: *mut *mut *const FrameStateOp,
    pub __idx: *mut *mut *const FrameStateOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ParallelItem_ptr_4cbd_Lambda {
    pub __ofirst: *mut *mut *mut ParallelItem,
    pub __idx: *mut *mut *mut ParallelItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_cce6_Lambda {
    pub __ofirst: *mut *mut *mut GCRootsProvider,
    pub __idx: *mut *mut *mut GCRootsProvider,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_37f2_Lambda {
    pub __ofirst: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub __idx: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Node_ptr_444d_Lambda {
    pub __ofirst: *mut *mut *mut Node,
    pub __idx: *mut *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Instruction_ptr_57f8_Lambda {
    pub __ofirst: *mut *mut *mut Instruction,
    pub __idx: *mut *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ControlNode_ptr_5787_Lambda {
    pub __ofirst: *mut *mut *mut ControlNode,
    pub __idx: *mut *mut *mut ControlNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_BasicBlock_ptr_82eb_Lambda {
    pub __ofirst: *mut *mut *mut BasicBlock,
    pub __idx: *mut *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_BasicBlock_ptr_88bf_Lambda {
    pub __ofirst: *mut *mut *mut BasicBlock,
    pub __idx: *mut *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_ce71_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_3319_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_58f6_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_58f6_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Label_ptr_62d1_Lambda {
    pub __ofirst: *mut *mut *mut Label,
    pub __idx: *mut *mut *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_e430_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_0f6e_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_0f6e_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Tree_ptr_66ce_Lambda {
    pub __ofirst: *mut *mut *mut Tree,
    pub __idx: *mut *mut *mut Tree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_0f6e_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_0f6e_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ValueNode_ptr_1952_Lambda {
    pub __ofirst: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_ValueNode_ptr_456e_Lambda {
    pub __ofirst: *mut *mut *mut ValueNode,
    pub __idx: *mut *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_6da6_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LocalHeap_ptr_a724_Lambda {
    pub __ofirst: *mut *mut *mut LocalHeap,
    pub __idx: *mut *mut *mut LocalHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_6ab6_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_58f6_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_58f6_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Block_ptr_60d5_Lambda {
    pub __ofirst: *mut *mut *mut Block,
    pub __idx: *mut *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Block_ptr_e66a_Lambda {
    pub __ofirst: *mut *mut *mut Block,
    pub __idx: *mut *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_9389_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_3d69_Lambda {
    pub __ofirst: *mut *mut *mut InlinedAllocation,
    pub __idx: *mut *mut *mut InlinedAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_ecd8_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_PropertyKey_959f_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_c95a_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_bool_bool_ptr_defd_Lambda {
    pub __ofirst: *mut *mut bool,
    pub __idx: *mut *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_f32_f32_ptr_8481_Lambda {
    pub __ofirst: *mut *mut f32,
    pub __idx: *mut *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_f64_f64_ptr_c268_Lambda {
    pub __ofirst: *mut *mut f64,
    pub __idx: *mut *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_i32_2679_Lambda {
    pub __ofirst: *mut *mut i32,
    pub __idx: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_i32_i32_ptr_f0d2_Lambda {
    pub __ofirst: *mut *mut i32,
    pub __idx: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_i8_i8_ptr_i8_ptr_c3af_Lambda {
    pub __ofirst: *mut *mut i8,
    pub __idx: *mut *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_u32_u32_ptr_8f25_Lambda {
    pub __ofirst: *mut *mut u32,
    pub __idx: *mut *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_u8_u8_ptr_u8_ptr_ee34_Lambda {
    pub __ofirst: *mut *mut u8,
    pub __idx: *mut *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_usize_usize_ptr_3e91_Lambda {
    pub __ofirst: *mut *mut usize,
    pub __idx: *mut *mut usize,
}

#[inline]
pub unsafe fn uninitialized_move_de54(
    __ifirst: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __ilast: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    __ofirst: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
    let iter_move = uninitialized_move_de54_Lambda { _empty: 0 };
    let result = __uninitialized_move_4c0c(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_097e(
    __ifirst: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __ilast: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    __ofirst: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
    let iter_move = uninitialized_move_097e_Lambda { _empty: 0 };
    let result = __uninitialized_move_5d5a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_4210(
    __ifirst: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    __ilast: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    __ofirst: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
    let iter_move = uninitialized_move_4210_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_RangeUseCount_8623(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_ScriptData_ptr_ScriptData_ptr(
    __ifirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ilast: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ofirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    let iter_move = uninitialized_move_ScriptData_ptr_ScriptData_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ScriptData_72ab(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_bool_ptr_bool_ptr(
    __ifirst: *mut bool,
    __ilast: *mut bool,
    __ofirst: *mut bool,
) -> *mut bool {
    let iter_move = uninitialized_move_bool_ptr_bool_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_bool_bool_ptr_defd(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_i8_ptr_i8_ptr(__ifirst: *mut i8, __ilast: *mut i8, __ofirst: *mut i8) -> *mut i8 {
    let iter_move = uninitialized_move_i8_ptr_i8_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_i8_i8_ptr_i8_ptr_c3af(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_const_i32_ptr_i32_ptr(
    __ifirst: *const i32,
    __ilast: *const i32,
    __ofirst: *mut i32,
) -> *mut i32 {
    let iter_move = uninitialized_move_const_i32_ptr_i32_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_i32_2679(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_a067(
    __ifirst: *const pair_InstanceType_MapRef,
    __ilast: *const pair_InstanceType_MapRef,
    __ofirst: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    let iter_move = uninitialized_move_a067_Lambda { _empty: 0 };
    let result = __uninitialized_move_8522(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_4fc4(
    __ifirst: *const AddressRegion,
    __ilast: *const AddressRegion,
    __ofirst: *mut AddressRegion,
) -> *mut AddressRegion {
    let iter_move = uninitialized_move_4fc4_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_AddressRegion_d533(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_99ed(
    __ifirst: *const Tagged_String_,
    __ilast: *const Tagged_String_,
    __ofirst: *mut Tagged_String_,
) -> *mut Tagged_String_ {
    let iter_move = uninitialized_move_99ed_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Tagged_String__c3f9(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_const_MapRef_ptr_MapRef_ptr(
    __ifirst: *const MapRef,
    __ilast: *const MapRef,
    __ofirst: *mut MapRef,
) -> *mut MapRef {
    let iter_move = uninitialized_move_const_MapRef_ptr_MapRef_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_MapRef_fac9(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_aa8f8(
    __ifirst: *mut *const Block,
    __ilast: *mut *const Block,
    __ofirst: *mut *const Block,
) -> *mut *const Block {
    let iter_move = __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_f685a { _empty: 0 };
    let result =
        __uninitialized_move_const_Block_ptr_9a18(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_c6e0(
    __ifirst: *mut *const FrameStateOp,
    __ilast: *mut *const FrameStateOp,
    __ofirst: *mut *const FrameStateOp,
) -> *mut *const FrameStateOp {
    let iter_move = uninitialized_move_c6e0_Lambda { _empty: 0 };
    let result = __uninitialized_move_4d5e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_6611(
    __ifirst: *const MemoryRepresentation,
    __ilast: *const MemoryRepresentation,
    __ofirst: *mut MemoryRepresentation,
) -> *mut MemoryRepresentation {
    let iter_move = uninitialized_move_6611_Lambda { _empty: 0 };
    let result = __uninitialized_move_bbd6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(
    __ifirst: *const OpIndex,
    __ilast: *const OpIndex,
    __ofirst: *mut OpIndex,
) -> *mut OpIndex {
    let iter_move = uninitialized_move_const_OpIndex_ptr_OpIndex_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_OpIndex_d2e7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_e532(
    __ifirst: *mut *const Operation,
    __ilast: *mut *const Operation,
    __ofirst: *mut *const Operation,
) -> *mut *const Operation {
    let iter_move = uninitialized_move_e532_Lambda { _empty: 0 };
    let result = __uninitialized_move_306e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_1be6(
    __ifirst: *mut *const Simd128ShuffleOp,
    __ilast: *mut *const Simd128ShuffleOp,
    __ofirst: *mut *const Simd128ShuffleOp,
) -> *mut *const Simd128ShuffleOp {
    let iter_move = uninitialized_move_1be6_Lambda { _empty: 0 };
    let result = __uninitialized_move_73a7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_88f4(
    __ifirst: *mut *const BasicBlock,
    __ilast: *mut *const BasicBlock,
    __ofirst: *mut *const BasicBlock,
) -> *mut *const BasicBlock {
    let iter_move = uninitialized_move_88f4_Lambda { _empty: 0 };
    let result = __uninitialized_move_1a0e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f64_ptr_f64_ptr(
    __ifirst: *mut f64,
    __ilast: *mut f64,
    __ofirst: *mut f64,
) -> *mut f64 {
    let iter_move = uninitialized_move_f64_ptr_f64_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_f64_f64_ptr_c268(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f32_ptr_f32_ptr(
    __ifirst: *mut f32,
    __ilast: *mut f32,
    __ofirst: *mut f32,
) -> *mut f32 {
    let iter_move = uninitialized_move_f32_ptr_f32_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_f32_f32_ptr_8481(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_i32_ptr_i32_ptr(
    __ifirst: *mut i32,
    __ilast: *mut i32,
    __ofirst: *mut i32,
) -> *mut i32 {
    let iter_move = uninitialized_move_i32_ptr_i32_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_i32_i32_ptr_f0d2(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_4ab1(
    __ifirst: *mut pair_const_PhiOp_ptr_const_OpIndex,
    __ilast: *mut pair_const_PhiOp_ptr_const_OpIndex,
    __ofirst: *mut pair_const_PhiOp_ptr_const_OpIndex,
) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
    let iter_move = uninitialized_move_4ab1_Lambda { _empty: 0 };
    let result = __uninitialized_move_354f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_e007(
    __ifirst: *mut pair_InstanceType_MapRef,
    __ilast: *mut pair_InstanceType_MapRef,
    __ofirst: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    let iter_move = uninitialized_move_e007_Lambda { _empty: 0 };
    let result = __uninitialized_move_2c7c(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_749b(
    __ifirst: *mut pair_ValueNode_ptr_Field,
    __ilast: *mut pair_ValueNode_ptr_Field,
    __ofirst: *mut pair_ValueNode_ptr_Field,
) -> *mut pair_ValueNode_ptr_Field {
    let iter_move = uninitialized_move_749b_Lambda { _empty: 0 };
    let result = __uninitialized_move_2875(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_6b38(
    __ifirst: *mut tuple_ValueNode_ptr_i32,
    __ilast: *mut tuple_ValueNode_ptr_i32,
    __ofirst: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    let iter_move = uninitialized_move_6b38_Lambda { _empty: 0 };
    let result = __uninitialized_move_c54e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_u8_ptr_u8_ptr(__ifirst: *mut u8, __ilast: *mut u8, __ofirst: *mut u8) -> *mut u8 {
    let iter_move = uninitialized_move_u8_ptr_u8_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_u8_u8_ptr_u8_ptr_ee34(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_u32_ptr_u32_ptr(
    __ifirst: *mut u32,
    __ilast: *mut u32,
    __ofirst: *mut u32,
) -> *mut u32 {
    let iter_move = uninitialized_move_u32_ptr_u32_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_u32_u32_ptr_8f25(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_usize_ptr_usize_ptr(
    __ifirst: *mut usize,
    __ilast: *mut usize,
    __ofirst: *mut usize,
) -> *mut usize {
    let iter_move = uninitialized_move_usize_ptr_usize_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_usize_usize_ptr_3e91(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_2624(
    __ifirst: *mut Isolate_UseCounterFeature,
    __ilast: *mut Isolate_UseCounterFeature,
    __ofirst: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    let iter_move = uninitialized_move_2624_Lambda { _empty: 0 };
    let result = __uninitialized_move_757b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b3dd(
    __ifirst: *mut AddressRegion,
    __ilast: *mut AddressRegion,
    __ofirst: *mut AddressRegion,
) -> *mut AddressRegion {
    let iter_move = uninitialized_move_b3dd_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_AddressRegion_79bb(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_bf48(
    __ifirst: *mut Vector_const_u8,
    __ilast: *mut Vector_const_u8,
    __ofirst: *mut Vector_const_u8,
) -> *mut Vector_const_u8 {
    let iter_move = uninitialized_move_bf48_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Vector_const_u8_0f99(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_ec5a(
    __ifirst: *mut *mut ParallelItem,
    __ilast: *mut *mut ParallelItem,
    __ofirst: *mut *mut ParallelItem,
) -> *mut *mut ParallelItem {
    let iter_move = uninitialized_move_ec5a_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ParallelItem_ptr_4cbd(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_01c4(
    __ifirst: *mut CompiledReplacement_ReplacementPart,
    __ilast: *mut CompiledReplacement_ReplacementPart,
    __ofirst: *mut CompiledReplacement_ReplacementPart,
) -> *mut CompiledReplacement_ReplacementPart {
    let iter_move = uninitialized_move_01c4_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ReplacementPart_1fcd(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_a3e1(
    __ifirst: *mut ContinuationRecord,
    __ilast: *mut ContinuationRecord,
    __ofirst: *mut ContinuationRecord,
) -> *mut ContinuationRecord {
    let iter_move = uninitialized_move_a3e1_Lambda { _empty: 0 };
    let result = __uninitialized_move_4fbf(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_76a7(
    __ifirst: *mut DirectHandleUnchecked_JSGeneratorObject,
    __ilast: *mut DirectHandleUnchecked_JSGeneratorObject,
    __ofirst: *mut DirectHandleUnchecked_JSGeneratorObject,
) -> *mut DirectHandleUnchecked_JSGeneratorObject {
    let iter_move = uninitialized_move_76a7_Lambda { _empty: 0 };
    let result = __uninitialized_move_dc3d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_dc8e(
    __ifirst: *mut DirectHandleUnchecked_Map,
    __ilast: *mut DirectHandleUnchecked_Map,
    __ofirst: *mut DirectHandleUnchecked_Map,
) -> *mut DirectHandleUnchecked_Map {
    let iter_move = uninitialized_move_dc8e_Lambda { _empty: 0 };
    let result = __uninitialized_move_18ea(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_42cf(
    __ifirst: *mut DirectHandleUnchecked_Object,
    __ilast: *mut DirectHandleUnchecked_Object,
    __ofirst: *mut DirectHandleUnchecked_Object,
) -> *mut DirectHandleUnchecked_Object {
    let iter_move = uninitialized_move_42cf_Lambda { _empty: 0 };
    let result = __uninitialized_move_092e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_e4cf(
    __ifirst: *mut DirectHandleUnchecked_String_,
    __ilast: *mut DirectHandleUnchecked_String_,
    __ofirst: *mut DirectHandleUnchecked_String_,
) -> *mut DirectHandleUnchecked_String_ {
    let iter_move = uninitialized_move_e4cf_Lambda { _empty: 0 };
    let result = __uninitialized_move_a141(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_cf9f(
    __ifirst: *mut DirectHandleUnchecked_JSAny,
    __ilast: *mut DirectHandleUnchecked_JSAny,
    __ofirst: *mut DirectHandleUnchecked_JSAny,
) -> *mut DirectHandleUnchecked_JSAny {
    let iter_move = uninitialized_move_cf9f_Lambda { _empty: 0 };
    let result = __uninitialized_move_98b9(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_FrameSummary_ptr_e2f6(
    __ifirst: *mut FrameSummary,
    __ilast: *mut FrameSummary,
    __ofirst: *mut FrameSummary,
) -> *mut FrameSummary {
    let iter_move = uninitialized_move_FrameSummary_ptr_e2f6_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_FrameSummary_c92a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Name_ptr_Name_ptr(
    __ifirst: *mut FuncNameInferrer_Name,
    __ilast: *mut FuncNameInferrer_Name,
    __ofirst: *mut FuncNameInferrer_Name,
) -> *mut FuncNameInferrer_Name {
    let iter_move = uninitialized_move_Name_ptr_Name_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Name_Name_ptr_019f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_13d0(
    __ifirst: *mut *mut GCRootsProvider,
    __ilast: *mut *mut GCRootsProvider,
    __ofirst: *mut *mut GCRootsProvider,
) -> *mut *mut GCRootsProvider {
    let iter_move = uninitialized_move_13d0_Lambda { _empty: 0 };
    let result = __uninitialized_move_cce6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Handle_Map_ptr_Handle_Map_ptr(
    __ifirst: *mut Handle_Map,
    __ilast: *mut Handle_Map,
    __ofirst: *mut Handle_Map,
) -> *mut Handle_Map {
    let iter_move = uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Handle_Map_89c1(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_2db6(
    __ifirst: *mut Handle_Object,
    __ilast: *mut Handle_Object,
    __ofirst: *mut Handle_Object,
) -> *mut Handle_Object {
    let iter_move = uninitialized_move_2db6_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Handle_Object_9f8f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f010(
    __ifirst: *mut HeapObjectReferenceType,
    __ilast: *mut HeapObjectReferenceType,
    __ofirst: *mut HeapObjectReferenceType,
) -> *mut HeapObjectReferenceType {
    let iter_move = uninitialized_move_f010_Lambda { _empty: 0 };
    let result = __uninitialized_move_acb0(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_JsonProperty_ptr_ba54(
    __ifirst: *mut JsonProperty,
    __ilast: *mut JsonProperty,
    __ofirst: *mut JsonProperty,
) -> *mut JsonProperty {
    let iter_move = uninitialized_move_JsonProperty_ptr_ba54_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_JsonProperty_59b7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Label_ptr_ptr_Label_ptr_ptr(
    __ifirst: *mut *mut Label,
    __ilast: *mut *mut Label,
    __ofirst: *mut *mut Label,
) -> *mut *mut Label {
    let iter_move = uninitialized_move_Label_ptr_ptr_Label_ptr_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Label_ptr_62d1(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b1a8(
    __ifirst: *mut *mut LocalHeap,
    __ilast: *mut *mut LocalHeap,
    __ofirst: *mut *mut LocalHeap,
) -> *mut *mut LocalHeap {
    let iter_move = uninitialized_move_b1a8_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LocalHeap_ptr_a724(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_86a2(
    __ifirst: *mut MachineRepresentation,
    __ilast: *mut MachineRepresentation,
    __ofirst: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    let iter_move = uninitialized_move_86a2_Lambda { _empty: 0 };
    let result = __uninitialized_move_8f4b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_MachineType_ptr_MachineType_ptr(
    __ifirst: *mut MachineType,
    __ilast: *mut MachineType,
    __ofirst: *mut MachineType,
) -> *mut MachineType {
    let iter_move = uninitialized_move_MachineType_ptr_MachineType_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_MachineType_988d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_2b53(
    __ifirst: *mut Parser_ExportClauseData,
    __ilast: *mut Parser_ExportClauseData,
    __ofirst: *mut Parser_ExportClauseData,
) -> *mut Parser_ExportClauseData {
    let iter_move = uninitialized_move_2b53_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ExportClauseData_aad4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_3638(
    __ifirst: *mut Tagged_HeapObject,
    __ilast: *mut Tagged_HeapObject,
    __ofirst: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    let iter_move = uninitialized_move_3638_Lambda { _empty: 0 };
    let result = __uninitialized_move_0898(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr(
    __ifirst: *mut Tagged_Map,
    __ilast: *mut Tagged_Map,
    __ofirst: *mut Tagged_Map,
) -> *mut Tagged_Map {
    let iter_move = uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Tagged_Map_72fc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_266f(
    __ifirst: *mut Tagged_String_,
    __ilast: *mut Tagged_String_,
    __ofirst: *mut Tagged_String_,
) -> *mut Tagged_String_ {
    let iter_move = uninitialized_move_266f_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Tagged_String__2115(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_0aff(
    __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    __ofirst: *mut TranslatedFrame,
) -> *mut TranslatedFrame {
    let iter_move = uninitialized_move_0aff_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TranslatedFrame_4cb4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_8d75(
    __ifirst: *mut TranslatedValue,
    __ilast: *mut TranslatedValue,
    __ofirst: *mut TranslatedValue,
) -> *mut TranslatedValue {
    let iter_move = uninitialized_move_8d75_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TranslatedValue_383f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_24fa2(
    __ifirst: *mut WasmIntoJSInlinerImpl_Value,
    __ilast: *mut WasmIntoJSInlinerImpl_Value,
    __ofirst: *mut WasmIntoJSInlinerImpl_Value,
) -> *mut WasmIntoJSInlinerImpl_Value {
    let iter_move = __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_c44f6 { _empty: 0 };
    let result =
        __uninitialized_move_Value_Value_ptr_08b4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Edge_ptr_Edge_ptr(
    __ifirst: *mut Edge,
    __ilast: *mut Edge,
    __ofirst: *mut Edge,
) -> *mut Edge {
    let iter_move = uninitialized_move_Edge_ptr_Edge_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Edge_Edge_ptr_2c4d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_ac0c(
    __ifirst: *mut *mut Instruction,
    __ilast: *mut *mut Instruction,
    __ofirst: *mut *mut Instruction,
) -> *mut *mut Instruction {
    let iter_move = uninitialized_move_ac0c_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Instruction_ptr_57f8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_5b6e(
    __ifirst: *mut InstructionOperand,
    __ilast: *mut InstructionOperand,
    __ofirst: *mut InstructionOperand,
) -> *mut InstructionOperand {
    let iter_move = uninitialized_move_5b6e_Lambda { _empty: 0 };
    let result = __uninitialized_move_c90d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b8a7(
    __ifirst: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __ilast: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __ofirst: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let iter_move = uninitialized_move_b8a7_Lambda { _empty: 0 };
    let result = __uninitialized_move_37f2(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_MapRef_ptr_MapRef_ptr(
    __ifirst: *mut MapRef,
    __ilast: *mut MapRef,
    __ofirst: *mut MapRef,
) -> *mut MapRef {
    let iter_move = uninitialized_move_MapRef_ptr_MapRef_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_MapRef_598c(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Node_ptr_ptr_Node_ptr_ptr(
    __ifirst: *mut *mut Node,
    __ilast: *mut *mut Node,
    __ofirst: *mut *mut Node,
) -> *mut *mut Node {
    let iter_move = uninitialized_move_Node_ptr_ptr_Node_ptr_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Node_ptr_444d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
    __ifirst: *mut *mut Block,
    __ilast: *mut *mut Block,
    __ofirst: *mut *mut Block,
) -> *mut *mut Block {
    let iter_move = __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_67f2a { _empty: 0 };
    let result =
        __uninitialized_move_Block_ptr_e66a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_cb8f(
    __ifirst: *const *mut Block,
    __ilast: *const *mut Block,
    __ofirst: *mut *mut Block,
) -> *mut *mut Block {
    let iter_move = uninitialized_move_cb8f_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Block_ptr_60d5(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Instr_ptr_Instr_ptr(
    __ifirst: *mut FrameStateData_Instr,
    __ilast: *mut FrameStateData_Instr,
    __ofirst: *mut FrameStateData_Instr,
) -> *mut FrameStateData_Instr {
    let iter_move = uninitialized_move_Instr_ptr_Instr_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Instr_Instr_ptr_3d04(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_3947(
    __ifirst: *mut MemoryRepresentation,
    __ilast: *mut MemoryRepresentation,
    __ofirst: *mut MemoryRepresentation,
) -> *mut MemoryRepresentation {
    let iter_move = uninitialized_move_3947_Lambda { _empty: 0 };
    let result = __uninitialized_move_e61d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_OpIndex_ptr_OpIndex_ptr(
    __ifirst: *mut OpIndex,
    __ilast: *mut OpIndex,
    __ofirst: *mut OpIndex,
) -> *mut OpIndex {
    let iter_move = uninitialized_move_OpIndex_ptr_OpIndex_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_OpIndex_de4a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_1cfd(
    __ifirst: *mut RegisterRepresentation,
    __ilast: *mut RegisterRepresentation,
    __ofirst: *mut RegisterRepresentation,
) -> *mut RegisterRepresentation {
    let iter_move = uninitialized_move_1cfd_Lambda { _empty: 0 };
    let result = __uninitialized_move_d667(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_d151e(
    __ifirst: *mut FieldValuesTable_Snapshot,
    __ilast: *mut FieldValuesTable_Snapshot,
    __ofirst: *mut FieldValuesTable_Snapshot,
) -> *mut FieldValuesTable_Snapshot {
    let iter_move = __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa { _empty: 0 };
    let result =
        __uninitialized_move_Snapshot_c3f5(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_28cb5(
    __ifirst: *mut SnapshotTable_ValueType_Snapshot,
    __ilast: *mut SnapshotTable_ValueType_Snapshot,
    __ofirst: *mut SnapshotTable_ValueType_Snapshot,
) -> *mut SnapshotTable_ValueType_Snapshot {
    let iter_move = __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614 { _empty: 0 };
    let result =
        __uninitialized_move_Snapshot_0754(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Case_ptr_Case_ptr(
    __ifirst: *mut SwitchOp_Case,
    __ilast: *mut SwitchOp_Case,
    __ofirst: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    let iter_move = uninitialized_move_Case_ptr_Case_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Case_Case_ptr_68ef(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Type_ptr_Type_ptr(
    __ifirst: *mut Type,
    __ilast: *mut Type,
    __ofirst: *mut Type,
) -> *mut Type {
    let iter_move = uninitialized_move_Type_ptr_Type_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Type_Type_ptr_a497(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_BigInt_ptr_V_BigInt_ptr(
    __ifirst: *mut V_BigInt,
    __ilast: *mut V_BigInt,
    __ofirst: *mut V_BigInt,
) -> *mut V_BigInt {
    let iter_move = uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_BigInt_a04e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Boolean_ptr_V_Boolean_ptr(
    __ifirst: *mut V_Boolean,
    __ilast: *mut V_Boolean,
    __ofirst: *mut V_Boolean,
) -> *mut V_Boolean {
    let iter_move = uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Boolean_c299(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_HeapObject_ptr_72ee(
    __ifirst: *mut V_HeapObject,
    __ilast: *mut V_HeapObject,
    __ofirst: *mut V_HeapObject,
) -> *mut V_HeapObject {
    let iter_move = uninitialized_move_V_HeapObject_ptr_72ee_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_HeapObject_fbf8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_1bd9(
    __ifirst: *mut V_InternalizedString,
    __ilast: *mut V_InternalizedString,
    __ofirst: *mut V_InternalizedString,
) -> *mut V_InternalizedString {
    let iter_move = uninitialized_move_1bd9_Lambda { _empty: 0 };
    let result = __uninitialized_move_e184(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Map_ptr_V_Map_ptr(
    __ifirst: *mut V_Map,
    __ilast: *mut V_Map,
    __ofirst: *mut V_Map,
) -> *mut V_Map {
    let iter_move = uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Map_V_Map_ptr_c8f6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Object_ptr_V_Object_ptr(
    __ifirst: *mut V_Object,
    __ilast: *mut V_Object,
    __ofirst: *mut V_Object,
) -> *mut V_Object {
    let iter_move = uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Object_5942(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Smi_ptr_V_Smi_ptr(
    __ifirst: *mut V_Smi,
    __ilast: *mut V_Smi,
    __ofirst: *mut V_Smi,
) -> *mut V_Smi {
    let iter_move = uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Smi_V_Smi_ptr_28fe(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_String__ptr_V_String__ptr(
    __ifirst: *mut V_String_,
    __ilast: *mut V_String_,
    __ofirst: *mut V_String_,
) -> *mut V_String_ {
    let iter_move = uninitialized_move_V_String__ptr_V_String__ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_String__c91e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_3d3f(
    __ifirst: *mut V_4d42,
    __ilast: *mut V_4d42,
    __ofirst: *mut V_4d42,
) -> *mut V_4d42 {
    let iter_move = uninitialized_move_3d3f_Lambda { _empty: 0 };
    let result = __uninitialized_move_dd57(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_5dfd(
    __ifirst: *mut V_Union_HeapNumber_Undefined,
    __ilast: *mut V_Union_HeapNumber_Undefined,
    __ofirst: *mut V_Union_HeapNumber_Undefined,
) -> *mut V_Union_HeapNumber_Undefined {
    let iter_move = uninitialized_move_5dfd_Lambda { _empty: 0 };
    let result = __uninitialized_move_d71b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_8713(
    __ifirst: *mut V_Union_Smi_HeapNumber_Undefined,
    __ilast: *mut V_Union_Smi_HeapNumber_Undefined,
    __ofirst: *mut V_Union_Smi_HeapNumber_Undefined,
) -> *mut V_Union_Smi_HeapNumber_Undefined {
    let iter_move = uninitialized_move_8713_Lambda { _empty: 0 };
    let result = __uninitialized_move_e808(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Number_ptr_V_Number_ptr(
    __ifirst: *mut V_Number,
    __ilast: *mut V_Number,
    __ofirst: *mut V_Number,
) -> *mut V_Number {
    let iter_move = uninitialized_move_V_Number_ptr_V_Number_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Number_ee65(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_add5(
    __ifirst: *mut V_WasmFuncRef,
    __ilast: *mut V_WasmFuncRef,
    __ofirst: *mut V_WasmFuncRef,
) -> *mut V_WasmFuncRef {
    let iter_move = uninitialized_move_add5_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_WasmFuncRef_81f7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Any_ptr_V_Any_ptr(
    __ifirst: *mut V_Any,
    __ilast: *mut V_Any,
    __ofirst: *mut V_Any,
) -> *mut V_Any {
    let iter_move = uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Any_V_Any_ptr_67b7(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Float64_ptr_V_Float64_ptr(
    __ifirst: *mut V_Float64,
    __ilast: *mut V_Float64,
    __ofirst: *mut V_Float64,
) -> *mut V_Float64 {
    let iter_move = uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Float64_7c9a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Word32_ptr_V_Word32_ptr(
    __ifirst: *mut V_Word32,
    __ilast: *mut V_Word32,
    __ofirst: *mut V_Word32,
) -> *mut V_Word32 {
    let iter_move = uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Word32_f28a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_V_Word64_ptr_V_Word64_ptr(
    __ifirst: *mut V_Word64,
    __ilast: *mut V_Word64,
    __ofirst: *mut V_Word64,
) -> *mut V_Word64 {
    let iter_move = uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_V_Word64_2ccc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_d392(
    __ifirst: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    __ilast: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    __ofirst: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
    let iter_move = uninitialized_move_d392_Lambda { _empty: 0 };
    let result = __uninitialized_move_f5b2(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_DotCandidate_ptr_b792(
    __ifirst: *mut WasmShuffleAnalyzer_DotCandidate,
    __ilast: *mut WasmShuffleAnalyzer_DotCandidate,
    __ofirst: *mut WasmShuffleAnalyzer_DotCandidate,
) -> *mut WasmShuffleAnalyzer_DotCandidate {
    let iter_move = uninitialized_move_DotCandidate_ptr_b792_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_DotCandidate_67c4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_fbcc(
    __ifirst: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __ilast: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __ofirst: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
    let iter_move = uninitialized_move_fbcc_Lambda { _empty: 0 };
    let result = __uninitialized_move_6124(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_1c34(
    __ifirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ilast: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __ofirst: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    let iter_move = uninitialized_move_1c34_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ShuffleWindow_f546(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Move_ptr_Move_ptr(
    __ifirst: *mut ExceptionHandlerTrampolineBuilder_Move,
    __ilast: *mut ExceptionHandlerTrampolineBuilder_Move,
    __ofirst: *mut ExceptionHandlerTrampolineBuilder_Move,
) -> *mut ExceptionHandlerTrampolineBuilder_Move {
    let iter_move = uninitialized_move_Move_ptr_Move_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Move_Move_ptr_52cc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_130a(
    __ifirst: *mut *mut BasicBlock,
    __ilast: *mut *mut BasicBlock,
    __ofirst: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    let iter_move = uninitialized_move_130a_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_BasicBlock_ptr_82eb(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_c66b(
    __ifirst: *const *mut BasicBlock,
    __ilast: *const *mut BasicBlock,
    __ofirst: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    let iter_move = uninitialized_move_c66b_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_BasicBlock_ptr_88bf(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_8803(
    __ifirst: *mut *mut ControlNode,
    __ilast: *mut *mut ControlNode,
    __ofirst: *mut *mut ControlNode,
) -> *mut *mut ControlNode {
    let iter_move = uninitialized_move_8803_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ControlNode_ptr_5787(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_c022(
    __ifirst: *mut *mut InlinedAllocation,
    __ilast: *mut *mut InlinedAllocation,
    __ofirst: *mut *mut InlinedAllocation,
) -> *mut *mut InlinedAllocation {
    let iter_move = uninitialized_move_c022_Lambda { _empty: 0 };
    let result = __uninitialized_move_3d69(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_155c(
    __ifirst: *mut *mut KnaMap_58f6_LeafNode,
    __ilast: *mut *mut KnaMap_58f6_LeafNode,
    __ofirst: *mut *mut KnaMap_58f6_LeafNode,
) -> *mut *mut KnaMap_58f6_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_155c_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_3319(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_547e(
    __ifirst: *mut *mut KnaMap_58f6_TreeNodeBase,
    __ilast: *mut *mut KnaMap_58f6_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_58f6_TreeNodeBase,
) -> *mut *mut KnaMap_58f6_TreeNodeBase {
    let iter_move = uninitialized_move_547e_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_6ab6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_93c8(
    __ifirst: *mut *mut KnaMap_0f6e_LeafNode,
    __ilast: *mut *mut KnaMap_0f6e_LeafNode,
    __ofirst: *mut *mut KnaMap_0f6e_LeafNode,
) -> *mut *mut KnaMap_0f6e_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_e430(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b912(
    __ifirst: *mut *mut KnaMap_0f6e_TreeNodeBase,
    __ilast: *mut *mut KnaMap_0f6e_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_0f6e_TreeNodeBase,
) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
    let iter_move = uninitialized_move_b912_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_baa3(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_811d(
    __ifirst: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    __ilast: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    __ofirst: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_811d_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_ce71(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_d44d(
    __ifirst: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    __ilast: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
    let iter_move = uninitialized_move_d44d_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_9389(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_60a8(
    __ifirst: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    __ilast: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    __ofirst: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_ecd8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_9c27(
    __ifirst: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    __ilast: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
    let iter_move = uninitialized_move_9c27_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_b33e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_2651(
    __ifirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    __ofirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_2651_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_6da6(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_2999(
    __ifirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
    let iter_move = uninitialized_move_2999_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_2dca(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_bdcc(
    __ifirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    __ofirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_c95a(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_eefd(
    __ifirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    __ilast: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
    let iter_move = uninitialized_move_eefd_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_31cc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f62b(
    __ifirst: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __ilast: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    __ofirst: *mut MaglevPhiRepresentationSelector_UntaggingKind,
) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
    let iter_move = uninitialized_move_f62b_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_UntaggingKind_5c2b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_20f7(
    __ifirst: *mut *mut ValueNode,
    __ilast: *mut *mut ValueNode,
    __ofirst: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    let iter_move = uninitialized_move_20f7_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ValueNode_ptr_1952(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_12f2(
    __ifirst: *const *mut ValueNode,
    __ilast: *const *mut ValueNode,
    __ofirst: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    let iter_move = uninitialized_move_12f2_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ValueNode_ptr_456e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_9307(
    __ifirst: *mut CharacterRange,
    __ilast: *mut CharacterRange,
    __ofirst: *mut CharacterRange,
) -> *mut CharacterRange {
    let iter_move = uninitialized_move_9307_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_CharacterRange_caf4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Interval_ptr_Interval_ptr(
    __ifirst: *mut Interval,
    __ilast: *mut Interval,
    __ofirst: *mut Interval,
) -> *mut Interval {
    let iter_move = uninitialized_move_Interval_ptr_Interval_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Interval_5a16(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr(
    __ifirst: *mut *mut Tree,
    __ilast: *mut *mut Tree,
    __ofirst: *mut *mut Tree,
) -> *mut *mut Tree {
    let iter_move = uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Tree_ptr_66ce(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0f6b7(
    __ifirst: *mut Value,
    __ilast: *mut Value,
    __ofirst: *mut Value,
) -> *mut Value {
    let iter_move = __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_29f09 { _empty: 0 };
    let result =
        __uninitialized_move_Value_Value_ptr_c59e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_CallTarget_ptr_CallTarget_ptr(
    __ifirst: *mut CallTarget,
    __ilast: *mut CallTarget,
    __ofirst: *mut CallTarget,
) -> *mut CallTarget {
    let iter_move = uninitialized_move_CallTarget_ptr_CallTarget_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_CallTarget_c4e0(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0346d(
    __ifirst: *mut ConstantExpressionInterface_Value,
    __ilast: *mut ConstantExpressionInterface_Value,
    __ofirst: *mut ConstantExpressionInterface_Value,
) -> *mut ConstantExpressionInterface_Value {
    let iter_move = __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_18dd5 { _empty: 0 };
    let result =
        __uninitialized_move_Value_Value_ptr_1670(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_6e55(
    __ifirst: *mut LiftoffRegister,
    __ilast: *mut LiftoffRegister,
    __ofirst: *mut LiftoffRegister,
) -> *mut LiftoffRegister {
    let iter_move = uninitialized_move_6e55_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LiftoffRegister_8f1d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Slot_ptr_Slot_ptr(
    __ifirst: *mut LiftoffStackSlots_Slot,
    __ilast: *mut LiftoffStackSlots_Slot,
    __ofirst: *mut LiftoffStackSlots_Slot,
) -> *mut LiftoffStackSlots_Slot {
    let iter_move = uninitialized_move_Slot_ptr_Slot_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_Slot_Slot_ptr_497b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_ac8b(
    __ifirst: *mut LiftoffVarState,
    __ilast: *mut LiftoffVarState,
    __ofirst: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    let iter_move = uninitialized_move_ac8b_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LiftoffVarState_1ddc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_ValueType_ptr_ValueType_ptr(
    __ifirst: *mut ValueType,
    __ilast: *mut ValueType,
    __ofirst: *mut ValueType,
) -> *mut ValueType {
    let iter_move = uninitialized_move_ValueType_ptr_ValueType_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_ValueType_eb35(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_c44f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_i32_ptr_i32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_FrameSummary_ptr_e2f6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_3638_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Slot_ptr_Slot_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_eefd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f010_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_cf9f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_8803_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_ac8b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_29f09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_u8_ptr_u8_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_9c27_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_fbcc_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_20f7_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_6b38_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_1be6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_u32_ptr_u32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_a3e1_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_i8_ptr_i8_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_01c4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_547e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Number_ptr_V_Number_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_6611_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_MachineType_ptr_MachineType_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_2651_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_097e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_88f4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_JsonProperty_ptr_ba54_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f64_ptr_f64_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_OpIndex_ptr_OpIndex_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_d392_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_usize_ptr_usize_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Move_ptr_Move_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_a067_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_2b53_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_2db6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Name_ptr_Name_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_5dfd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_i32_ptr_i32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_811d_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_ValueType_ptr_ValueType_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_b1a8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_9307_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_String__ptr_V_String__ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_ScriptData_ptr_ScriptData_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_2999_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Label_ptr_ptr_Label_ptr_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_13d0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_MapRef_ptr_MapRef_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_de54_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_ac0c_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_c66b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_18dd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_1c34_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f62b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_8d75_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f32_ptr_f32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_e007_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_ec5a_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_4210_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_4ab1_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_12f2_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_MapRef_ptr_MapRef_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_749b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_5b6e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_2624_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_OpIndex_ptr_OpIndex_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_add5_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_86a2_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_HeapObject_ptr_72ee_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_CallTarget_ptr_CallTarget_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_bf48_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_1cfd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_d44d_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_6e55_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_e532_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_c022_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_f685a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_c6e0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Interval_ptr_Interval_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_e4cf_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Instr_ptr_Instr_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_76a7_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_155c_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_1bd9_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_cb8f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_3947_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_bool_ptr_bool_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_42cf_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Edge_ptr_Edge_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_b8a7_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_DotCandidate_ptr_b792_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_8713_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Node_ptr_ptr_Node_ptr_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_67f2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_266f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_99ed_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_3d3f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_b912_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_dc8e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Case_ptr_Case_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Type_ptr_Type_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_b3dd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_0aff_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_4fc4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_130a_Lambda {
    pub _empty: u8,
}

impl uninitialized_move_097e_Lambda {
    #[inline]
    pub unsafe fn call_DecodedLocalEntry_ptr_ref(
        this: *const Self,
        __iter: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    ) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        __Cr___deref_move_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_ref_146_f5a57(__iter)
    }
}

impl uninitialized_move_de54_Lambda {
    #[inline]
    pub unsafe fn call_DecodedLocalEntry_ptr_ref(
        this: *const Self,
        __iter: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    ) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        __Cr___deref_move_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_ref_146_674a2(__iter)
    }
}

impl uninitialized_move_4210_Lambda {
    #[inline]
    pub unsafe fn call_RangeUseCount_ptr_ref(
        this: *const Self,
        __iter: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    ) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        __deref_move_RangeUseCount_ptr(__iter)
    }
}

impl uninitialized_move_ScriptData_ptr_ScriptData_ptr_Lambda {
    #[inline]
    pub unsafe fn call_ScriptData_ptr_ref(
        this: *const Self,
        __iter: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    ) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
        __deref_move_ScriptData_ptr(__iter)
    }
}

impl uninitialized_move_bool_ptr_bool_ptr_Lambda {
    #[inline]
    pub unsafe fn call_bool_ptr_ref(this: *const Self, __iter: *mut bool) -> *mut bool { __deref_move_bool_ptr(__iter) }
}

impl uninitialized_move_i8_ptr_i8_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(this: *const Self, __iter: *mut i8) -> *mut i8 { __deref_move_i8_ptr(__iter) }
}

impl uninitialized_move_const_i32_ptr_i32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32_ptr_ref(this: *const Self, __iter: *const i32) -> *const i32 {
        __deref_move_const_i32_ptr(__iter)
    }
}

impl uninitialized_move_a067_Lambda {
    #[inline]
    pub unsafe fn call_pair_InstanceType_MapRef_ptr_ref(
        this: *const Self,
        __iter: *const pair_InstanceType_MapRef,
    ) -> *const pair_InstanceType_MapRef {
        __deref_move_10c5(__iter)
    }
}

impl uninitialized_move_4fc4_Lambda {
    #[inline]
    pub unsafe fn call_AddressRegion_ptr_ref(this: *const Self, __iter: *const AddressRegion) -> *const AddressRegion {
        __deref_move_const_AddressRegion_ptr(__iter)
    }
}

impl uninitialized_move_99ed_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_String__ptr_ref(
        this: *const Self,
        __iter: *const Tagged_String_,
    ) -> *const Tagged_String_ {
        __deref_move_const_Tagged_String__ptr(__iter)
    }
}

impl uninitialized_move_const_MapRef_ptr_MapRef_ptr_Lambda {
    #[inline]
    pub unsafe fn call_MapRef_ptr_ref(this: *const Self, __iter: *const MapRef) -> *const MapRef {
        __deref_move_const_MapRef_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_f685a {
    #[inline]
    pub unsafe fn call_Block_ptr_ptr_ref(this: *const Self, __iter: *mut *const Block) -> *mut *const Block {
        __Cr___deref_move_Block_ptr_ptr_Block_ptr_ptr_ref_146_84026(__iter)
    }
}

impl uninitialized_move_c6e0_Lambda {
    #[inline]
    pub unsafe fn call_FrameStateOp_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *const FrameStateOp,
    ) -> *mut *const FrameStateOp {
        __deref_move_FrameStateOp_ptr_ptr(__iter)
    }
}

impl uninitialized_move_6611_Lambda {
    #[inline]
    pub unsafe fn call_MemoryRepresentation_ptr_ref(
        this: *const Self,
        __iter: *const MemoryRepresentation,
    ) -> *const MemoryRepresentation {
        __deref_move_const_MemoryRepresentation_ptr(__iter)
    }
}

impl uninitialized_move_const_OpIndex_ptr_OpIndex_ptr_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ptr_ref(this: *const Self, __iter: *const OpIndex) -> *const OpIndex {
        __deref_move_const_OpIndex_ptr(__iter)
    }
}

impl uninitialized_move_e532_Lambda {
    #[inline]
    pub unsafe fn call_Operation_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *const Operation,
    ) -> *mut *const Operation {
        __deref_move_Operation_ptr_ptr(__iter)
    }
}

impl uninitialized_move_1be6_Lambda {
    #[inline]
    pub unsafe fn call_Simd128ShuffleOp_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *const Simd128ShuffleOp,
    ) -> *mut *const Simd128ShuffleOp {
        __deref_move_Simd128ShuffleOp_ptr_ptr(__iter)
    }
}

impl uninitialized_move_88f4_Lambda {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *const BasicBlock,
    ) -> *mut *const BasicBlock {
        __Cr___deref_move_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_146_2b0c9(__iter)
    }
}

impl uninitialized_move_f64_ptr_f64_ptr_Lambda {
    #[inline]
    pub unsafe fn call_f64_ptr_ref(this: *const Self, __iter: *mut f64) -> *mut f64 { __deref_move_f64_ptr(__iter) }
}

impl uninitialized_move_f32_ptr_f32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_f32_ptr_ref(this: *const Self, __iter: *mut f32) -> *mut f32 { __deref_move_f32_ptr(__iter) }
}

impl uninitialized_move_i32_ptr_i32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32_ptr_ref(this: *const Self, __iter: *mut i32) -> *mut i32 { __deref_move_i32_ptr(__iter) }
}

impl uninitialized_move_4ab1_Lambda {
    #[inline]
    pub unsafe fn call_834a(
        this: *const Self,
        __iter: *mut pair_const_PhiOp_ptr_const_OpIndex,
    ) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
        __deref_move_b04e(__iter)
    }
}

impl uninitialized_move_e007_Lambda {
    #[inline]
    pub unsafe fn call_pair_InstanceType_MapRef_ptr_ref(
        this: *const Self,
        __iter: *mut pair_InstanceType_MapRef,
    ) -> *mut pair_InstanceType_MapRef {
        __deref_move_pair_InstanceType_MapRef_ptr(__iter)
    }
}

impl uninitialized_move_749b_Lambda {
    #[inline]
    pub unsafe fn call_pair_ValueNode_ptr_Field_ptr_ref(
        this: *const Self,
        __iter: *mut pair_ValueNode_ptr_Field,
    ) -> *mut pair_ValueNode_ptr_Field {
        __deref_move_pair_ValueNode_ptr_Field_ptr(__iter)
    }
}

impl uninitialized_move_6b38_Lambda {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ptr_ref(
        this: *const Self,
        __iter: *mut tuple_ValueNode_ptr_i32,
    ) -> *mut tuple_ValueNode_ptr_i32 {
        __deref_move_tuple_ValueNode_ptr_i32_ptr(__iter)
    }
}

impl uninitialized_move_u8_ptr_u8_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u8_ptr_ref(this: *const Self, __iter: *mut u8) -> *mut u8 { __deref_move_u8_ptr(__iter) }
}

impl uninitialized_move_u32_ptr_u32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32_ptr_ref(this: *const Self, __iter: *mut u32) -> *mut u32 { __deref_move_u32_ptr(__iter) }
}

impl uninitialized_move_usize_ptr_usize_ptr_Lambda {
    #[inline]
    pub unsafe fn call_usize_ptr_ref(this: *const Self, __iter: *mut usize) -> *mut usize {
        __deref_move_usize_ptr(__iter)
    }
}

impl uninitialized_move_2624_Lambda {
    #[inline]
    pub unsafe fn call_UseCounterFeature_ptr_ref(
        this: *const Self,
        __iter: *mut Isolate_UseCounterFeature,
    ) -> *mut Isolate_UseCounterFeature {
        __deref_move_UseCounterFeature_ptr(__iter)
    }
}

impl uninitialized_move_b3dd_Lambda {
    #[inline]
    pub unsafe fn call_AddressRegion_ptr_ref(this: *const Self, __iter: *mut AddressRegion) -> *mut AddressRegion {
        __deref_move_AddressRegion_ptr(__iter)
    }
}

impl uninitialized_move_bf48_Lambda {
    #[inline]
    pub unsafe fn call_Vector_const_u8_ptr_ref(
        this: *const Self,
        __iter: *mut Vector_const_u8,
    ) -> *mut Vector_const_u8 {
        __deref_move_Vector_const_u8_ptr(__iter)
    }
}

impl uninitialized_move_ec5a_Lambda {
    #[inline]
    pub unsafe fn call_ParallelItem_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut ParallelItem,
    ) -> *mut *mut ParallelItem {
        __deref_move_ParallelItem_ptr_ptr(__iter)
    }
}

impl uninitialized_move_01c4_Lambda {
    #[inline]
    pub unsafe fn call_ReplacementPart_ptr_ref(
        this: *const Self,
        __iter: *mut CompiledReplacement_ReplacementPart,
    ) -> *mut CompiledReplacement_ReplacementPart {
        __deref_move_ReplacementPart_ptr(__iter)
    }
}

impl uninitialized_move_a3e1_Lambda {
    #[inline]
    pub unsafe fn call_ContinuationRecord_ptr_ref(
        this: *const Self,
        __iter: *mut ContinuationRecord,
    ) -> *mut ContinuationRecord {
        __deref_move_ContinuationRecord_ptr(__iter)
    }
}

impl uninitialized_move_76a7_Lambda {
    #[inline]
    pub unsafe fn call_5bfa(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_JSGeneratorObject,
    ) -> *mut DirectHandleUnchecked_JSGeneratorObject {
        __deref_move_f1f3(__iter)
    }
}

impl uninitialized_move_dc8e_Lambda {
    #[inline]
    pub unsafe fn call_7e47(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_Map,
    ) -> *mut DirectHandleUnchecked_Map {
        __deref_move_DirectHandleUnchecked_Map_ptr(__iter)
    }
}

impl uninitialized_move_42cf_Lambda {
    #[inline]
    pub unsafe fn call_fc49(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_Object,
    ) -> *mut DirectHandleUnchecked_Object {
        __deref_move_DirectHandleUnchecked_Object_ptr(__iter)
    }
}

impl uninitialized_move_e4cf_Lambda {
    #[inline]
    pub unsafe fn call_aebd(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_String_,
    ) -> *mut DirectHandleUnchecked_String_ {
        __deref_move_3257(__iter)
    }
}

impl uninitialized_move_cf9f_Lambda {
    #[inline]
    pub unsafe fn call_f237(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_JSAny,
    ) -> *mut DirectHandleUnchecked_JSAny {
        __deref_move_DirectHandleUnchecked_JSAny_ptr(__iter)
    }
}

impl uninitialized_move_FrameSummary_ptr_e2f6_Lambda {
    #[inline]
    pub unsafe fn call_FrameSummary_ptr_ref(this: *const Self, __iter: *mut FrameSummary) -> *mut FrameSummary {
        __deref_move_FrameSummary_ptr(__iter)
    }
}

impl uninitialized_move_Name_ptr_Name_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Name_ptr_ref(
        this: *const Self,
        __iter: *mut FuncNameInferrer_Name,
    ) -> *mut FuncNameInferrer_Name {
        __deref_move_Name_ptr(__iter)
    }
}

impl uninitialized_move_13d0_Lambda {
    #[inline]
    pub unsafe fn call_GCRootsProvider_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut GCRootsProvider,
    ) -> *mut *mut GCRootsProvider {
        __deref_move_GCRootsProvider_ptr_ptr(__iter)
    }
}

impl uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Map_ptr_ref(this: *const Self, __iter: *mut Handle_Map) -> *mut Handle_Map {
        __deref_move_Handle_Map_ptr(__iter)
    }
}

impl uninitialized_move_2db6_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Object_ptr_ref(this: *const Self, __iter: *mut Handle_Object) -> *mut Handle_Object {
        __deref_move_Handle_Object_ptr(__iter)
    }
}

impl uninitialized_move_f010_Lambda {
    #[inline]
    pub unsafe fn call_HeapObjectReferenceType_ptr_ref(
        this: *const Self,
        __iter: *mut HeapObjectReferenceType,
    ) -> *mut HeapObjectReferenceType {
        __deref_move_HeapObjectReferenceType_ptr(__iter)
    }
}

impl uninitialized_move_JsonProperty_ptr_ba54_Lambda {
    #[inline]
    pub unsafe fn call_JsonProperty_ptr_ref(this: *const Self, __iter: *mut JsonProperty) -> *mut JsonProperty {
        __deref_move_JsonProperty_ptr(__iter)
    }
}

impl uninitialized_move_Label_ptr_ptr_Label_ptr_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr_ptr_ref(this: *const Self, __iter: *mut *mut Label) -> *mut *mut Label {
        __deref_move_Label_ptr_ptr(__iter)
    }
}

impl uninitialized_move_b1a8_Lambda {
    #[inline]
    pub unsafe fn call_LocalHeap_ptr_ptr_ref(this: *const Self, __iter: *mut *mut LocalHeap) -> *mut *mut LocalHeap {
        __deref_move_LocalHeap_ptr_ptr(__iter)
    }
}

impl uninitialized_move_86a2_Lambda {
    #[inline]
    pub unsafe fn call_MachineRepresentation_ptr_ref(
        this: *const Self,
        __iter: *mut MachineRepresentation,
    ) -> *mut MachineRepresentation {
        __deref_move_MachineRepresentation_ptr(__iter)
    }
}

impl uninitialized_move_MachineType_ptr_MachineType_ptr_Lambda {
    #[inline]
    pub unsafe fn call_MachineType_ptr_ref(this: *const Self, __iter: *mut MachineType) -> *mut MachineType {
        __deref_move_MachineType_ptr(__iter)
    }
}

impl uninitialized_move_2b53_Lambda {
    #[inline]
    pub unsafe fn call_ExportClauseData_ptr_ref(
        this: *const Self,
        __iter: *mut Parser_ExportClauseData,
    ) -> *mut Parser_ExportClauseData {
        __deref_move_ExportClauseData_ptr(__iter)
    }
}

impl uninitialized_move_3638_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ptr_ref(
        this: *const Self,
        __iter: *mut Tagged_HeapObject,
    ) -> *mut Tagged_HeapObject {
        __deref_move_Tagged_HeapObject_ptr(__iter)
    }
}

impl uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Map_ptr_ref(this: *const Self, __iter: *mut Tagged_Map) -> *mut Tagged_Map {
        __deref_move_Tagged_Map_ptr(__iter)
    }
}

impl uninitialized_move_266f_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_String__ptr_ref(this: *const Self, __iter: *mut Tagged_String_) -> *mut Tagged_String_ {
        __deref_move_Tagged_String__ptr(__iter)
    }
}

impl uninitialized_move_0aff_Lambda {
    #[inline]
    pub unsafe fn call_TranslatedFrame_ptr_ref(
        this: *const Self,
        __iter: *mut TranslatedFrame,
    ) -> *mut TranslatedFrame {
        __deref_move_TranslatedFrame_ptr(__iter)
    }
}

impl uninitialized_move_8d75_Lambda {
    #[inline]
    pub unsafe fn call_TranslatedValue_ptr_ref(
        this: *const Self,
        __iter: *mut TranslatedValue,
    ) -> *mut TranslatedValue {
        __deref_move_TranslatedValue_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_c44f6 {
    #[inline]
    pub unsafe fn call_Value_ptr_ref(
        this: *const Self,
        __iter: *mut WasmIntoJSInlinerImpl_Value,
    ) -> *mut WasmIntoJSInlinerImpl_Value {
        __Cr___deref_move_Value_ptr_Value_ptr_ref_146_b8d79(__iter)
    }
}

impl uninitialized_move_Edge_ptr_Edge_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Edge_ptr_ref(this: *const Self, __iter: *mut Edge) -> *mut Edge { __deref_move_Edge_ptr(__iter) }
}

impl uninitialized_move_ac0c_Lambda {
    #[inline]
    pub unsafe fn call_Instruction_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut Instruction,
    ) -> *mut *mut Instruction {
        __deref_move_Instruction_ptr_ptr(__iter)
    }
}

impl uninitialized_move_5b6e_Lambda {
    #[inline]
    pub unsafe fn call_InstructionOperand_ptr_ref(
        this: *const Self,
        __iter: *mut InstructionOperand,
    ) -> *mut InstructionOperand {
        __deref_move_InstructionOperand_ptr(__iter)
    }
}

impl uninitialized_move_b8a7_Lambda {
    #[inline]
    pub unsafe fn call_ScheduleGraphNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        __deref_move_ScheduleGraphNode_ptr_ptr(__iter)
    }
}

impl uninitialized_move_MapRef_ptr_MapRef_ptr_Lambda {
    #[inline]
    pub unsafe fn call_MapRef_ptr_ref(this: *const Self, __iter: *mut MapRef) -> *mut MapRef {
        __deref_move_MapRef_ptr(__iter)
    }
}

impl uninitialized_move_Node_ptr_ptr_Node_ptr_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Node_ptr_ptr_ref(this: *const Self, __iter: *mut *mut Node) -> *mut *mut Node {
        __deref_move_Node_ptr_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Lambda_265_67f2a {
    #[inline]
    pub unsafe fn call_Block_ptr_ptr_ref(this: *const Self, __iter: *mut *mut Block) -> *mut *mut Block {
        __Cr___deref_move_Block_ptr_ptr_Block_ptr_ptr_ref_146_6c26a(__iter)
    }
}

impl uninitialized_move_cb8f_Lambda {
    #[inline]
    pub unsafe fn call_Block_ptr_ptr_ref(this: *const Self, __iter: *const *mut Block) -> *const *mut Block {
        __deref_move_const_Block_ptr_ptr(__iter)
    }
}

impl uninitialized_move_Instr_ptr_Instr_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Instr_ptr_ref(
        this: *const Self,
        __iter: *mut FrameStateData_Instr,
    ) -> *mut FrameStateData_Instr {
        __deref_move_Instr_ptr(__iter)
    }
}

impl uninitialized_move_3947_Lambda {
    #[inline]
    pub unsafe fn call_MemoryRepresentation_ptr_ref(
        this: *const Self,
        __iter: *mut MemoryRepresentation,
    ) -> *mut MemoryRepresentation {
        __deref_move_MemoryRepresentation_ptr(__iter)
    }
}

impl uninitialized_move_OpIndex_ptr_OpIndex_ptr_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ptr_ref(this: *const Self, __iter: *mut OpIndex) -> *mut OpIndex {
        __deref_move_OpIndex_ptr(__iter)
    }
}

impl uninitialized_move_1cfd_Lambda {
    #[inline]
    pub unsafe fn call_RegisterRepresentation_ptr_ref(
        this: *const Self,
        __iter: *mut RegisterRepresentation,
    ) -> *mut RegisterRepresentation {
        __deref_move_RegisterRepresentation_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa {
    #[inline]
    pub unsafe fn call_Snapshot_ptr_ref(
        this: *const Self,
        __iter: *mut FieldValuesTable_Snapshot,
    ) -> *mut FieldValuesTable_Snapshot {
        __Cr___deref_move_Snapshot_ptr_Snapshot_ptr_ref_146_b4460(__iter)
    }
}

impl __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614 {
    #[inline]
    pub unsafe fn call_Snapshot_ptr_ref(
        this: *const Self,
        __iter: *mut SnapshotTable_ValueType_Snapshot,
    ) -> *mut SnapshotTable_ValueType_Snapshot {
        __Cr___deref_move_Snapshot_ptr_Snapshot_ptr_ref_146_fc3dd(__iter)
    }
}

impl uninitialized_move_Case_ptr_Case_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Case_ptr_ref(this: *const Self, __iter: *mut SwitchOp_Case) -> *mut SwitchOp_Case {
        __deref_move_Case_ptr(__iter)
    }
}

impl uninitialized_move_Type_ptr_Type_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Type_ptr_ref(this: *const Self, __iter: *mut Type) -> *mut Type { __deref_move_Type_ptr(__iter) }
}

impl uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_BigInt_ptr_ref(this: *const Self, __iter: *mut V_BigInt) -> *mut V_BigInt {
        __deref_move_V_BigInt_ptr(__iter)
    }
}

impl uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Boolean_ptr_ref(this: *const Self, __iter: *mut V_Boolean) -> *mut V_Boolean {
        __deref_move_V_Boolean_ptr(__iter)
    }
}

impl uninitialized_move_V_HeapObject_ptr_72ee_Lambda {
    #[inline]
    pub unsafe fn call_V_HeapObject_ptr_ref(this: *const Self, __iter: *mut V_HeapObject) -> *mut V_HeapObject {
        __deref_move_V_HeapObject_ptr(__iter)
    }
}

impl uninitialized_move_1bd9_Lambda {
    #[inline]
    pub unsafe fn call_V_InternalizedString_ptr_ref(
        this: *const Self,
        __iter: *mut V_InternalizedString,
    ) -> *mut V_InternalizedString {
        __deref_move_V_InternalizedString_ptr(__iter)
    }
}

impl uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Map_ptr_ref(this: *const Self, __iter: *mut V_Map) -> *mut V_Map {
        __deref_move_V_Map_ptr(__iter)
    }
}

impl uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Object_ptr_ref(this: *const Self, __iter: *mut V_Object) -> *mut V_Object {
        __deref_move_V_Object_ptr(__iter)
    }
}

impl uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Smi_ptr_ref(this: *const Self, __iter: *mut V_Smi) -> *mut V_Smi {
        __deref_move_V_Smi_ptr(__iter)
    }
}

impl uninitialized_move_V_String__ptr_V_String__ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_String__ptr_ref(this: *const Self, __iter: *mut V_String_) -> *mut V_String_ {
        __deref_move_V_String__ptr(__iter)
    }
}

impl uninitialized_move_3d3f_Lambda {
    #[inline]
    pub unsafe fn call_2aa6(this: *const Self, __iter: *mut V_4d42) -> *mut V_4d42 { __deref_move_4166(__iter) }
}

impl uninitialized_move_5dfd_Lambda {
    #[inline]
    pub unsafe fn call_c0de(
        this: *const Self,
        __iter: *mut V_Union_HeapNumber_Undefined,
    ) -> *mut V_Union_HeapNumber_Undefined {
        __deref_move_V_Union_HeapNumber_Undefined_ptr(__iter)
    }
}

impl uninitialized_move_8713_Lambda {
    #[inline]
    pub unsafe fn call_75cf(
        this: *const Self,
        __iter: *mut V_Union_Smi_HeapNumber_Undefined,
    ) -> *mut V_Union_Smi_HeapNumber_Undefined {
        __deref_move_2f81(__iter)
    }
}

impl uninitialized_move_V_Number_ptr_V_Number_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Number_ptr_ref(this: *const Self, __iter: *mut V_Number) -> *mut V_Number {
        __deref_move_V_Number_ptr(__iter)
    }
}

impl uninitialized_move_add5_Lambda {
    #[inline]
    pub unsafe fn call_V_WasmFuncRef_ptr_ref(this: *const Self, __iter: *mut V_WasmFuncRef) -> *mut V_WasmFuncRef {
        __deref_move_V_WasmFuncRef_ptr(__iter)
    }
}

impl uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Any_ptr_ref(this: *const Self, __iter: *mut V_Any) -> *mut V_Any {
        __deref_move_V_Any_ptr(__iter)
    }
}

impl uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Float64_ptr_ref(this: *const Self, __iter: *mut V_Float64) -> *mut V_Float64 {
        __deref_move_V_Float64_ptr(__iter)
    }
}

impl uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Word32_ptr_ref(this: *const Self, __iter: *mut V_Word32) -> *mut V_Word32 {
        __deref_move_V_Word32_ptr(__iter)
    }
}

impl uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda {
    #[inline]
    pub unsafe fn call_V_Word64_ptr_ref(this: *const Self, __iter: *mut V_Word64) -> *mut V_Word64 {
        __deref_move_V_Word64_ptr(__iter)
    }
}

impl uninitialized_move_d392_Lambda {
    #[inline]
    pub unsafe fn call_2077(
        this: *const Self,
        __iter: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    ) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
        __deref_move_DeinterleaveLoadCandidate_ptr(__iter)
    }
}

impl uninitialized_move_DotCandidate_ptr_b792_Lambda {
    #[inline]
    pub unsafe fn call_DotCandidate_ptr_ref(
        this: *const Self,
        __iter: *mut WasmShuffleAnalyzer_DotCandidate,
    ) -> *mut WasmShuffleAnalyzer_DotCandidate {
        __deref_move_DotCandidate_ptr(__iter)
    }
}

impl uninitialized_move_fbcc_Lambda {
    #[inline]
    pub unsafe fn call_NarrowShuffleCandidate_ptr_ref(
        this: *const Self,
        __iter: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    ) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
        __deref_move_NarrowShuffleCandidate_ptr(__iter)
    }
}

impl uninitialized_move_1c34_Lambda {
    #[inline]
    pub unsafe fn call_ShuffleWindow_ptr_ref(
        this: *const Self,
        __iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
    ) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        __deref_move_ShuffleWindow_ptr(__iter)
    }
}

impl uninitialized_move_Move_ptr_Move_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Move_ptr_ref(
        this: *const Self,
        __iter: *mut ExceptionHandlerTrampolineBuilder_Move,
    ) -> *mut ExceptionHandlerTrampolineBuilder_Move {
        __deref_move_Move_ptr(__iter)
    }
}

impl uninitialized_move_130a_Lambda {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ptr_ref(this: *const Self, __iter: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
        __Cr___deref_move_BasicBlock_ptr_ptr_BasicBlock_ptr_ptr_ref_146_e3122(__iter)
    }
}

impl uninitialized_move_c66b_Lambda {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ptr_ref(
        this: *const Self,
        __iter: *const *mut BasicBlock,
    ) -> *const *mut BasicBlock {
        __deref_move_const_BasicBlock_ptr_ptr(__iter)
    }
}

impl uninitialized_move_8803_Lambda {
    #[inline]
    pub unsafe fn call_ControlNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut ControlNode,
    ) -> *mut *mut ControlNode {
        __deref_move_ControlNode_ptr_ptr(__iter)
    }
}

impl uninitialized_move_c022_Lambda {
    #[inline]
    pub unsafe fn call_InlinedAllocation_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut InlinedAllocation,
    ) -> *mut *mut InlinedAllocation {
        __deref_move_InlinedAllocation_ptr_ptr(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_155c_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_58f6_LeafNode,
    ) -> *mut *mut KnaMap_58f6_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_482f8(__iter)
    }
}

impl uninitialized_move_547e_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_58f6_TreeNodeBase,
    ) -> *mut *mut KnaMap_58f6_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_5d956(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_0f6e_LeafNode,
    ) -> *mut *mut KnaMap_0f6e_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_c6c4b(__iter)
    }
}

impl uninitialized_move_b912_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_0f6e_TreeNodeBase,
    ) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_89920(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_811d_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_b95f5(__iter)
    }
}

impl uninitialized_move_d44d_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    ) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_648bf(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_3a7cd(__iter)
    }
}

impl uninitialized_move_9c27_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    ) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_bee28(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_2651_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_36ac8(__iter)
    }
}

impl uninitialized_move_2999_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    ) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_455c6(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_222ae(__iter)
    }
}

impl uninitialized_move_eefd_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    ) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_afb0b(__iter)
    }
}

impl uninitialized_move_f62b_Lambda {
    #[inline]
    pub unsafe fn call_UntaggingKind_ptr_ref(
        this: *const Self,
        __iter: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    ) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
        __deref_move_UntaggingKind_ptr(__iter)
    }
}

impl uninitialized_move_20f7_Lambda {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ptr_ref(this: *const Self, __iter: *mut *mut ValueNode) -> *mut *mut ValueNode {
        __deref_move_ValueNode_ptr_ptr(__iter)
    }
}

impl uninitialized_move_12f2_Lambda {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *const *mut ValueNode,
    ) -> *const *mut ValueNode {
        __deref_move_const_ValueNode_ptr_ptr(__iter)
    }
}

impl uninitialized_move_9307_Lambda {
    #[inline]
    pub unsafe fn call_CharacterRange_ptr_ref(this: *const Self, __iter: *mut CharacterRange) -> *mut CharacterRange {
        __deref_move_CharacterRange_ptr(__iter)
    }
}

impl uninitialized_move_Interval_ptr_Interval_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Interval_ptr_ref(this: *const Self, __iter: *mut Interval) -> *mut Interval {
        __deref_move_Interval_ptr(__iter)
    }
}

impl uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Tree_ptr_ptr_ref(this: *const Self, __iter: *mut *mut Tree) -> *mut *mut Tree {
        __deref_move_Tree_ptr_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_29f09 {
    #[inline]
    pub unsafe fn call_Value_ptr_ref(this: *const Self, __iter: *mut Value) -> *mut Value {
        __Cr___deref_move_Value_ptr_Value_ptr_ref_146_b3772(__iter)
    }
}

impl uninitialized_move_CallTarget_ptr_CallTarget_ptr_Lambda {
    #[inline]
    pub unsafe fn call_CallTarget_ptr_ref(this: *const Self, __iter: *mut CallTarget) -> *mut CallTarget {
        __deref_move_CallTarget_ptr(__iter)
    }
}

impl __Cr_uninitialized_move_Value_ptr_Value_ptr_Lambda_265_18dd5 {
    #[inline]
    pub unsafe fn call_Value_ptr_ref(
        this: *const Self,
        __iter: *mut ConstantExpressionInterface_Value,
    ) -> *mut ConstantExpressionInterface_Value {
        __Cr___deref_move_Value_ptr_Value_ptr_ref_146_d4f1f(__iter)
    }
}

impl uninitialized_move_6e55_Lambda {
    #[inline]
    pub unsafe fn call_LiftoffRegister_ptr_ref(
        this: *const Self,
        __iter: *mut LiftoffRegister,
    ) -> *mut LiftoffRegister {
        __deref_move_LiftoffRegister_ptr(__iter)
    }
}

impl uninitialized_move_Slot_ptr_Slot_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Slot_ptr_ref(
        this: *const Self,
        __iter: *mut LiftoffStackSlots_Slot,
    ) -> *mut LiftoffStackSlots_Slot {
        __deref_move_Slot_ptr(__iter)
    }
}

impl uninitialized_move_ac8b_Lambda {
    #[inline]
    pub unsafe fn call_LiftoffVarState_ptr_ref(
        this: *const Self,
        __iter: *mut LiftoffVarState,
    ) -> *mut LiftoffVarState {
        __deref_move_LiftoffVarState_ptr(__iter)
    }
}

impl uninitialized_move_ValueType_ptr_ValueType_ptr_Lambda {
    #[inline]
    pub unsafe fn call_ValueType_ptr_ref(this: *const Self, __iter: *mut ValueType) -> *mut ValueType {
        __deref_move_ValueType_ptr(__iter)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d407 {
    pub __alloc_: *mut allocator_StackTraceDebugDetails,
    pub __first_: *mut *mut StackTraceDebugDetails,
    pub __last_: *mut *mut StackTraceDebugDetails,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr {
    pub __alloc_: *mut __Cr_allocator_u16_bd7c8,
    pub __first_: *mut *mut u16,
    pub __last_: *mut *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3f28 {
    pub __alloc_: *mut allocator_const_CompilationDependency_ptr,
    pub __first_: *mut *mut *const CompilationDependency,
    pub __last_: *mut *mut *const CompilationDependency,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_906b {
    pub __alloc_: *mut allocator_PageStatistics,
    pub __first_: *mut *mut HeapStatistics_PageStatistics,
    pub __last_: *mut *mut HeapStatistics_PageStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5547 {
    pub __alloc_: *mut allocator_SpaceStatistics,
    pub __first_: *mut *mut HeapStatistics_SpaceStatistics,
    pub __last_: *mut *mut HeapStatistics_SpaceStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1254 {
    pub __alloc_: *mut allocator_SweptPageState,
    pub __first_: *mut *mut SweepingState_SweptPageState,
    pub __last_: *mut *mut SweepingState_SweptPageState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_62fe {
    pub __alloc_: *mut allocator_1ee2,
    pub __first_: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
    pub __last_: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr {
    pub __alloc_: *mut allocator_Local,
    pub __first_: *mut *mut Worklist_Tagged_HeapObject_64_Local,
    pub __last_: *mut *mut Worklist_Tagged_HeapObject_64_Local,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr {
    pub __alloc_: *mut allocator_Locale,
    pub __first_: *mut *mut Locale,
    pub __last_: *mut *mut Locale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e735 {
    pub __alloc_: *mut allocator_UnicodeString,
    pub __first_: *mut *mut UnicodeString,
    pub __last_: *mut *mut UnicodeString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr {
    pub __alloc_: *mut allocator_i32,
    pub __first_: *mut *mut i32,
    pub __last_: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3032 {
    pub __alloc_: *mut allocator___state_i8,
    pub __first_: *mut *mut __state_i8,
    pub __last_: *mut *mut __state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9ea0 {
    pub __alloc_: *mut allocator_csub_match,
    pub __first_: *mut *mut csub_match,
    pub __last_: *mut *mut csub_match,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d94d {
    pub __alloc_: *mut allocator_pair_i32_i32,
    pub __first_: *mut *mut pair_i32_i32,
    pub __last_: *mut *mut pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d753 {
    pub __alloc_: *mut allocator_pair_i32_String16,
    pub __first_: *mut *mut pair_i32_String16,
    pub __last_: *mut *mut pair_i32_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6399 {
    pub __alloc_: *mut allocator_pair_span_const_u8_span_const_u8,
    pub __first_: *mut *mut pair_span_const_u8_span_const_u8,
    pub __last_: *mut *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_96f7 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_c6b1d,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_5423f,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_5423f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7c97 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_d22bc,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_1a949,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_1a949,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f189 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_5e32e,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_f376f,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_f376f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8871 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_652cf,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_220ec,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_220ec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_be29 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_342fa,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_1bc98,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_1bc98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3b88 {
    pub __alloc_: *mut __Cr_allocator_pair_span_const_u8_member_e9219,
    pub __first_: *mut *mut __Cr_pair_span_const_u8_member_022b3,
    pub __last_: *mut *mut __Cr_pair_span_const_u8_member_022b3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_fd7b {
    pub __alloc_: *mut allocator_pair_u32_u32,
    pub __first_: *mut *mut pair_u32_u32,
    pub __last_: *mut *mut pair_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_fb8e {
    pub __alloc_: *mut allocator_pair_u32_CallTargetVector,
    pub __first_: *mut *mut pair_u32_CallTargetVector,
    pub __last_: *mut *mut pair_u32_CallTargetVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_734f {
    pub __alloc_: *mut allocator_pair_usize_const_i8_ptr,
    pub __first_: *mut *mut pair_usize_const_i8_ptr,
    pub __last_: *mut *mut pair_usize_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0d1d {
    pub __alloc_: *mut allocator_pair_Global_Context_const_i8_ptr,
    pub __first_: *mut *mut pair_Global_Context_const_i8_ptr,
    pub __last_: *mut *mut pair_Global_Context_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3108 {
    pub __alloc_: *mut allocator_49d4,
    pub __first_: *mut *mut pair_Handle_String__Handle_Object,
    pub __last_: *mut *mut pair_Handle_String__Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_70a9 {
    pub __alloc_: *mut allocator_772a,
    pub __first_: *mut *mut pair_String16_5977,
    pub __last_: *mut *mut pair_String16_5977,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_aee9 {
    pub __alloc_: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    pub __first_: *mut *mut __Cr_pair_fn_void_ptr_77475,
    pub __last_: *mut *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_767f {
    pub __alloc_: *mut allocator_shared_ptr_Global_Value,
    pub __first_: *mut *mut shared_ptr_Global_Value,
    pub __last_: *mut *mut shared_ptr_Global_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_dd73 {
    pub __alloc_: *mut allocator_shared_ptr_StackFrame,
    pub __first_: *mut *mut shared_ptr_StackFrame,
    pub __last_: *mut *mut shared_ptr_StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2fbb {
    pub __alloc_: *mut allocator_ssub_match,
    pub __first_: *mut *mut ssub_match,
    pub __last_: *mut *mut ssub_match,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c8b2 {
    pub __alloc_: *mut allocator_9b49,
    pub __first_: *mut *mut tuple_const_i8_ptr_601b,
    pub __last_: *mut *mut tuple_const_i8_ptr_601b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_bf10 {
    pub __alloc_: *mut allocator_47f1,
    pub __first_: *mut *mut tuple_const_i8_ptr_0dbc,
    pub __last_: *mut *mut tuple_const_i8_ptr_0dbc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_54c5 {
    pub __alloc_: *mut allocator_unique_ptr_Task,
    pub __first_: *mut *mut __Cr_unique_ptr_Task_abff1,
    pub __last_: *mut *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7606 {
    pub __alloc_: *mut allocator_5d48,
    pub __first_: *mut *mut unordered_map_9342,
    pub __last_: *mut *mut unordered_map_9342,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d4e8 {
    pub __alloc_: *mut allocator_vector_u8,
    pub __first_: *mut *mut vector_u8,
    pub __last_: *mut *mut vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8336 {
    pub __alloc_: *mut allocator_vector_ValueType,
    pub __first_: *mut *mut vector_ValueType,
    pub __last_: *mut *mut vector_ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr {
    pub __alloc_: *mut allocator_u8,
    pub __first_: *mut *mut u8,
    pub __last_: *mut *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_fb76 {
    pub __alloc_: *mut allocator_CompiledWasmModule,
    pub __first_: *mut *mut CompiledWasmModule,
    pub __last_: *mut *mut CompiledWasmModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f658 {
    pub __alloc_: *mut allocator_CpuProfileDeoptInfo,
    pub __first_: *mut *mut CpuProfileDeoptInfo,
    pub __last_: *mut *mut CpuProfileDeoptInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_13b5 {
    pub __alloc_: *mut allocator_Global_ArrayBuffer,
    pub __first_: *mut *mut Global_ArrayBuffer,
    pub __last_: *mut *mut Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2a0f {
    pub __alloc_: *mut allocator_Global_Object,
    pub __first_: *mut *mut Global_Object,
    pub __last_: *mut *mut Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6a84 {
    pub __alloc_: *mut allocator_Global_String_,
    pub __first_: *mut *mut Global_String_,
    pub __last_: *mut *mut Global_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f7b5 {
    pub __alloc_: *mut allocator_Global_Script,
    pub __first_: *mut *mut v8_Global_Script_12db9,
    pub __last_: *mut *mut v8_Global_Script_12db9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_41dc {
    pub __alloc_: *mut allocator_UniqueArray_i8,
    pub __first_: *mut *mut UniqueArray_i8,
    pub __last_: *mut *mut UniqueArray_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr {
    pub __alloc_: *mut allocator_Part,
    pub __first_: *mut *mut Part,
    pub __last_: *mut *mut Part,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2c07 {
    pub __alloc_: *mut allocator_PatternData,
    pub __first_: *mut *mut PatternData,
    pub __last_: *mut *mut PatternData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3624 {
    pub __alloc_: *mut allocator_PatternItem,
    pub __first_: *mut *mut PatternItem,
    pub __last_: *mut *mut PatternItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a5f8 {
    pub __alloc_: *mut allocator_PatternMap,
    pub __first_: *mut *mut PatternMap,
    pub __last_: *mut *mut PatternMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074 {
    pub __alloc_: *mut __Cr_allocator_Chunk_8f89b,
    pub __first_: *mut *mut ChunkedStream_u8_Chunk,
    pub __last_: *mut *mut ChunkedStream_u8_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3 {
    pub __alloc_: *mut __Cr_allocator_Chunk_35e99,
    pub __first_: *mut *mut ChunkedStream_u16_Chunk,
    pub __last_: *mut *mut ChunkedStream_u16_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b4e1 {
    pub __alloc_: *mut allocator_CodeCommentEntry,
    pub __first_: *mut *mut CodeCommentEntry,
    pub __last_: *mut *mut CodeCommentEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_44dd {
    pub __alloc_: *mut allocator_ContextWorklistPair,
    pub __first_: *mut *mut ContextWorklistPair,
    pub __last_: *mut *mut ContextWorklistPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1f3a {
    pub __alloc_: *mut allocator_CoverageFunction,
    pub __first_: *mut *mut CoverageFunction,
    pub __last_: *mut *mut CoverageFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0e3e {
    pub __alloc_: *mut allocator_CoverageScript,
    pub __first_: *mut *mut CoverageScript,
    pub __last_: *mut *mut CoverageScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8016 {
    pub __alloc_: *mut allocator_ContextChainElement,
    pub __first_: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    pub __last_: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ed30 {
    pub __alloc_: *mut allocator_DeferredFinalizationJobData,
    pub __first_: *mut *mut DeferredFinalizationJobData,
    pub __last_: *mut *mut DeferredFinalizationJobData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_939f {
    pub __alloc_: *mut __Cr_allocator_JsonContinuation_113fc,
    pub __first_: *mut *mut JsonParser_u8_JsonContinuation,
    pub __last_: *mut *mut JsonParser_u8_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b2be {
    pub __alloc_: *mut __Cr_allocator_JsonContinuation_82d90,
    pub __first_: *mut *mut JsonParser_u16_JsonContinuation,
    pub __last_: *mut *mut JsonParser_u16_JsonContinuation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_98d5 {
    pub __alloc_: *mut allocator_PooledVirtualMemory,
    pub __first_: *mut *mut MemoryPool_PooledVirtualMemory,
    pub __last_: *mut *mut MemoryPool_PooledVirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a3b7 {
    pub __alloc_: *mut allocator_PerClientSafepointData,
    pub __first_: *mut *mut PerClientSafepointData,
    pub __last_: *mut *mut PerClientSafepointData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_bb55 {
    pub __alloc_: *mut allocator_PooledPage,
    pub __first_: *mut *mut PooledPage,
    pub __last_: *mut *mut PooledPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9 {
    pub __alloc_: *mut __Cr_allocator_Chunk_1ecb3,
    pub __first_: *mut *mut Utf8ExternalStreamingStream_Chunk,
    pub __last_: *mut *mut Utf8ExternalStreamingStream_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e20c {
    pub __alloc_: *mut allocator_VirtualMemory,
    pub __first_: *mut *mut VirtualMemory,
    pub __last_: *mut *mut VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_362c {
    pub __alloc_: *mut allocator_LoopUsedNodes,
    pub __first_: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    pub __last_: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_dd4f {
    pub __alloc_: *mut allocator_EntryBuilder,
    pub __first_: *mut *mut DebugSideTableBuilder_EntryBuilder,
    pub __last_: *mut *mut DebugSideTableBuilder_EntryBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9405 {
    pub __alloc_: *mut allocator_WeakScriptHandle,
    pub __first_: *mut *mut WeakScriptHandle,
    pub __last_: *mut *mut WeakScriptHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr {
    pub __alloc_: *mut allocator_NameMap,
    pub __first_: *mut *mut NameMap,
    pub __last_: *mut *mut NameMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e708 {
    pub __alloc_: *mut allocator_CachedDebuggingCode,
    pub __first_: *mut *mut DebugInfoImpl_CachedDebuggingCode,
    pub __last_: *mut *mut DebugInfoImpl_CachedDebuggingCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    pub __alloc_: *mut __Cr_allocator_Entry_6c963,
    pub __first_: *mut *mut DebugSideTable_Entry,
    pub __last_: *mut *mut DebugSideTable_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_25e3 {
    pub __alloc_: *mut allocator_DeserializationUnit,
    pub __first_: *mut *mut DeserializationUnit,
    pub __last_: *mut *mut DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e867 {
    pub __alloc_: *mut allocator_UnpublishedWasmCode,
    pub __first_: *mut *mut UnpublishedWasmCode,
    pub __last_: *mut *mut UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b8e0 {
    pub __alloc_: *mut allocator_WasmCompilationResult,
    pub __first_: *mut *mut WasmCompilationResult,
    pub __last_: *mut *mut WasmCompilationResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5dbb {
    pub __alloc_: *mut allocator_ExportData,
    pub __first_: *mut *mut ExportData,
    pub __last_: *mut *mut ExportData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ae76 {
    pub __alloc_: *mut allocator_DelayedEntry,
    pub __first_: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
    pub __last_: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_42b3 {
    pub __alloc_: *mut allocator_EntryMirror,
    pub __first_: *mut *mut EntryMirror,
    pub __last_: *mut *mut EntryMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a9c7 {
    pub __alloc_: *mut allocator_DisassemblyChunk,
    pub __first_: *mut *mut DisassemblyChunk,
    pub __last_: *mut *mut DisassemblyChunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b52f {
    pub __alloc_: *mut allocator_InternalPropertyMirror,
    pub __first_: *mut *mut InternalPropertyMirror,
    pub __last_: *mut *mut InternalPropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_84db {
    pub __alloc_: *mut allocator_PrivatePropertyMirror,
    pub __first_: *mut *mut PrivatePropertyMirror,
    pub __last_: *mut *mut PrivatePropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f265 {
    pub __alloc_: *mut allocator_PropertyMirror,
    pub __first_: *mut *mut PropertyMirror,
    pub __last_: *mut *mut PropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr {
    pub __alloc_: *mut allocator_String16,
    pub __first_: *mut *mut String16,
    pub __last_: *mut *mut String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_28cc {
    pub __alloc_: *mut allocator_ProfileDescriptor,
    pub __first_: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
    pub __last_: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e4d4 {
    pub __alloc_: *mut allocator_V8StackTraceId,
    pub __first_: *mut *mut V8StackTraceId,
    pub __last_: *mut *mut V8StackTraceId,
}

impl _AllocatorDestroyRangeReverse_d407 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_StackTraceDebugDetails,
        __first: *mut *mut StackTraceDebugDetails,
        __last: *mut *mut StackTraceDebugDetails,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut __Cr_allocator_u16_bd7c8, __first: *mut *mut u16, __last: *mut *mut u16) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3f28 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_const_CompilationDependency_ptr,
        __first: *mut *mut *const CompilationDependency,
        __last: *mut *mut *const CompilationDependency,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_906b {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PageStatistics,
        __first: *mut *mut HeapStatistics_PageStatistics,
        __last: *mut *mut HeapStatistics_PageStatistics,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5547 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SpaceStatistics,
        __first: *mut *mut HeapStatistics_SpaceStatistics,
        __last: *mut *mut HeapStatistics_SpaceStatistics,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1254 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SweptPageState,
        __first: *mut *mut SweepingState_SweptPageState,
        __last: *mut *mut SweepingState_SweptPageState,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_62fe {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_1ee2,
        __first: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
        __last: *mut *mut BasicPersistent_MicrotaskQueue_1c92,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Local,
        __first: *mut *mut Worklist_Tagged_HeapObject_64_Local,
        __last: *mut *mut Worklist_Tagged_HeapObject_64_Local,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Locale, __first: *mut *mut Locale, __last: *mut *mut Locale) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e735 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_UnicodeString,
        __first: *mut *mut UnicodeString,
        __last: *mut *mut UnicodeString,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_i32, __first: *mut *mut i32, __last: *mut *mut i32) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3032 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator___state_i8,
        __first: *mut *mut __state_i8,
        __last: *mut *mut __state_i8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9ea0 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_csub_match,
        __first: *mut *mut csub_match,
        __last: *mut *mut csub_match,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d94d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_i32_i32,
        __first: *mut *mut pair_i32_i32,
        __last: *mut *mut pair_i32_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d753 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_i32_String16,
        __first: *mut *mut pair_i32_String16,
        __last: *mut *mut pair_i32_String16,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6399 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
        __first: *mut *mut pair_span_const_u8_span_const_u8,
        __last: *mut *mut pair_span_const_u8_span_const_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_96f7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_c6b1d,
        __first: *mut *mut __Cr_pair_span_const_u8_member_5423f,
        __last: *mut *mut __Cr_pair_span_const_u8_member_5423f,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7c97 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_d22bc,
        __first: *mut *mut __Cr_pair_span_const_u8_member_1a949,
        __last: *mut *mut __Cr_pair_span_const_u8_member_1a949,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f189 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_5e32e,
        __first: *mut *mut __Cr_pair_span_const_u8_member_f376f,
        __last: *mut *mut __Cr_pair_span_const_u8_member_f376f,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8871 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_652cf,
        __first: *mut *mut __Cr_pair_span_const_u8_member_220ec,
        __last: *mut *mut __Cr_pair_span_const_u8_member_220ec,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_be29 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_342fa,
        __first: *mut *mut __Cr_pair_span_const_u8_member_1bc98,
        __last: *mut *mut __Cr_pair_span_const_u8_member_1bc98,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3b88 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_span_const_u8_member_e9219,
        __first: *mut *mut __Cr_pair_span_const_u8_member_022b3,
        __last: *mut *mut __Cr_pair_span_const_u8_member_022b3,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_17d7 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_pair_string_string_ref_pair_string_st_7ebea(
        __alloc: *mut allocator_pair_string_string,
        __first: *mut *mut pair_string_string,
        __last: *mut *mut pair_string_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_fd7b {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_u32_u32,
        __first: *mut *mut pair_u32_u32,
        __last: *mut *mut pair_u32_u32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_fb8e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_u32_CallTargetVector,
        __first: *mut *mut pair_u32_CallTargetVector,
        __last: *mut *mut pair_u32_CallTargetVector,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_734f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_usize_const_i8_ptr,
        __first: *mut *mut pair_usize_const_i8_ptr,
        __last: *mut *mut pair_usize_const_i8_ptr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0d1d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_Global_Context_const_i8_ptr,
        __first: *mut *mut pair_Global_Context_const_i8_ptr,
        __last: *mut *mut pair_Global_Context_const_i8_ptr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3108 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_49d4,
        __first: *mut *mut pair_Handle_String__Handle_Object,
        __last: *mut *mut pair_Handle_String__Handle_Object,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_70a9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_772a,
        __first: *mut *mut pair_String16_5977,
        __last: *mut *mut pair_String16_5977,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_aee9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_pair_fn_void_ptr_54781,
        __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_767f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_shared_ptr_Global_Value,
        __first: *mut *mut shared_ptr_Global_Value,
        __last: *mut *mut shared_ptr_Global_Value,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_dd73 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_shared_ptr_StackFrame,
        __first: *mut *mut shared_ptr_StackFrame,
        __last: *mut *mut shared_ptr_StackFrame,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2fbb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ssub_match,
        __first: *mut *mut ssub_match,
        __last: *mut *mut ssub_match,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(
        __alloc: *mut allocator_string,
        __first: *mut *mut string,
        __last: *mut *mut string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c8b2 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_9b49,
        __first: *mut *mut tuple_const_i8_ptr_601b,
        __last: *mut *mut tuple_const_i8_ptr_601b,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_bf10 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_47f1,
        __first: *mut *mut tuple_const_i8_ptr_0dbc,
        __last: *mut *mut tuple_const_i8_ptr_0dbc,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_54c5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_unique_ptr_Task,
        __first: *mut *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7606 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_5d48,
        __first: *mut *mut unordered_map_9342,
        __last: *mut *mut unordered_map_9342,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d4e8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_u8,
        __first: *mut *mut vector_u8,
        __last: *mut *mut vector_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8336 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_ValueType,
        __first: *mut *mut vector_ValueType,
        __last: *mut *mut vector_ValueType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_u8, __first: *mut *mut u8, __last: *mut *mut u8) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_fb76 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CompiledWasmModule,
        __first: *mut *mut CompiledWasmModule,
        __last: *mut *mut CompiledWasmModule,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f658 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CpuProfileDeoptInfo,
        __first: *mut *mut CpuProfileDeoptInfo,
        __last: *mut *mut CpuProfileDeoptInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_13b5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_ArrayBuffer,
        __first: *mut *mut Global_ArrayBuffer,
        __last: *mut *mut Global_ArrayBuffer,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2a0f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_Object,
        __first: *mut *mut Global_Object,
        __last: *mut *mut Global_Object,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6a84 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_String_,
        __first: *mut *mut Global_String_,
        __last: *mut *mut Global_String_,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f7b5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_Script,
        __first: *mut *mut v8_Global_Script_12db9,
        __last: *mut *mut v8_Global_Script_12db9,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_41dc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_UniqueArray_i8,
        __first: *mut *mut UniqueArray_i8,
        __last: *mut *mut UniqueArray_i8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Part, __first: *mut *mut Part, __last: *mut *mut Part) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2c07 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PatternData,
        __first: *mut *mut PatternData,
        __last: *mut *mut PatternData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3624 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PatternItem,
        __first: *mut *mut PatternItem,
        __last: *mut *mut PatternItem,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a5f8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PatternMap,
        __first: *mut *mut PatternMap,
        __last: *mut *mut PatternMap,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Chunk_8f89b,
        __first: *mut *mut ChunkedStream_u8_Chunk,
        __last: *mut *mut ChunkedStream_u8_Chunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Chunk_35e99,
        __first: *mut *mut ChunkedStream_u16_Chunk,
        __last: *mut *mut ChunkedStream_u16_Chunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b4e1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CodeCommentEntry,
        __first: *mut *mut CodeCommentEntry,
        __last: *mut *mut CodeCommentEntry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_44dd {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ContextWorklistPair,
        __first: *mut *mut ContextWorklistPair,
        __last: *mut *mut ContextWorklistPair,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1f3a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CoverageFunction,
        __first: *mut *mut CoverageFunction,
        __last: *mut *mut CoverageFunction,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0e3e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CoverageScript,
        __first: *mut *mut CoverageScript,
        __last: *mut *mut CoverageScript,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8016 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ContextChainElement,
        __first: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
        __last: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ed30 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DeferredFinalizationJobData,
        __first: *mut *mut DeferredFinalizationJobData,
        __last: *mut *mut DeferredFinalizationJobData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_939f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_JsonContinuation_113fc,
        __first: *mut *mut JsonParser_u8_JsonContinuation,
        __last: *mut *mut JsonParser_u8_JsonContinuation,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b2be {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_JsonContinuation_82d90,
        __first: *mut *mut JsonParser_u16_JsonContinuation,
        __last: *mut *mut JsonParser_u16_JsonContinuation,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_98d5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PooledVirtualMemory,
        __first: *mut *mut MemoryPool_PooledVirtualMemory,
        __last: *mut *mut MemoryPool_PooledVirtualMemory,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a3b7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PerClientSafepointData,
        __first: *mut *mut PerClientSafepointData,
        __last: *mut *mut PerClientSafepointData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_bb55 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PooledPage,
        __first: *mut *mut PooledPage,
        __last: *mut *mut PooledPage,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Chunk_1ecb3,
        __first: *mut *mut Utf8ExternalStreamingStream_Chunk,
        __last: *mut *mut Utf8ExternalStreamingStream_Chunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e20c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_VirtualMemory,
        __first: *mut *mut VirtualMemory,
        __last: *mut *mut VirtualMemory,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_362c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_LoopUsedNodes,
        __first: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        __last: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_dd4f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_EntryBuilder,
        __first: *mut *mut DebugSideTableBuilder_EntryBuilder,
        __last: *mut *mut DebugSideTableBuilder_EntryBuilder,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9405 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_WeakScriptHandle,
        __first: *mut *mut WeakScriptHandle,
        __last: *mut *mut WeakScriptHandle,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_NameMap, __first: *mut *mut NameMap, __last: *mut *mut NameMap) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e708 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CachedDebuggingCode,
        __first: *mut *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Entry_6c963,
        __first: *mut *mut DebugSideTable_Entry,
        __last: *mut *mut DebugSideTable_Entry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_25e3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DeserializationUnit,
        __first: *mut *mut DeserializationUnit,
        __last: *mut *mut DeserializationUnit,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e867 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_UnpublishedWasmCode,
        __first: *mut *mut UnpublishedWasmCode,
        __last: *mut *mut UnpublishedWasmCode,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b8e0 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_WasmCompilationResult,
        __first: *mut *mut WasmCompilationResult,
        __last: *mut *mut WasmCompilationResult,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5dbb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ExportData,
        __first: *mut *mut ExportData,
        __last: *mut *mut ExportData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ae76 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DelayedEntry,
        __first: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
        __last: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_42b3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_EntryMirror,
        __first: *mut *mut EntryMirror,
        __last: *mut *mut EntryMirror,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a9c7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DisassemblyChunk,
        __first: *mut *mut DisassemblyChunk,
        __last: *mut *mut DisassemblyChunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b52f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_InternalPropertyMirror,
        __first: *mut *mut InternalPropertyMirror,
        __last: *mut *mut InternalPropertyMirror,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_84db {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PrivatePropertyMirror,
        __first: *mut *mut PrivatePropertyMirror,
        __last: *mut *mut PrivatePropertyMirror,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f265 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PropertyMirror,
        __first: *mut *mut PropertyMirror,
        __last: *mut *mut PropertyMirror,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_String16,
        __first: *mut *mut String16,
        __last: *mut *mut String16,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_28cc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ProfileDescriptor,
        __first: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __last: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e4d4 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_V8StackTraceId,
        __first: *mut *mut V8StackTraceId,
        __last: *mut *mut V8StackTraceId,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_f1f6(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b160);
    __make_exception_guard_dba3(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_i8_ref_0_allocator_u16_ref_u16_ptr_i8_ref_361_105e1(*__alloc, __Cr___to_address_u16_u16_ptr_141_9f086(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b160::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_d38a(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b160);
    __make_exception_guard_dba3(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_i8_ref_0_allocator_u16_ref_u16_ptr_i8_ref_361_092c4(*__alloc, __Cr___to_address_u16_u16_ptr_141_9f086(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b160::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_3617(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b160);
    __make_exception_guard_dba3(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_u16_ref_0_allocator_u16_ref_u16_ptr_u16_ref_361_14f4b(*__alloc, __Cr___to_address_u16_u16_ptr_141_9f086(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b160::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ee27(
    __alloc: *mut allocator_const_CompilationDependency_ptr,
    mut __first1: __hash_const_iterator_fc21,
    __last1: __hash_const_iterator_fc21,
    mut __first2: *mut *const CompilationDependency,
) -> *mut *const CompilationDependency {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3d20);
    __make_exception_guard_bdf3(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3f28::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while op_ne___hash_const_iterator_fc21_ref(__first1, __last1) {
        allocator_traits_ee6d::construct_680d(
            *__alloc,
            __to_address_const_CompilationDependency_ptr(__first2),
            *__first1.op_deref(),
        );
        __hash_const_iterator_fc21::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3d20::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6337(
    __alloc: *mut allocator_UnicodeString,
    mut __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    mut __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_c95c);
    __make_exception_guard_8e83(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e735::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_UnicodeString::construct_UnicodeString_ac07(
            *__alloc,
            __to_address_UnicodeString(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_c95c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_a6e3(
    __alloc: *mut allocator_i32,
    mut __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_19c7);
    __make_exception_guard_70df(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while op_ne___tree_const_iterator_i32_50d3_ref(__first1, __last1) {
        allocator_traits_allocator_i32::__Cr_construct_i32_i32_ref_0_allocator_i32_ref_i32_ptr_i32_ref_361_8e4a2(
            *__alloc,
            __to_address_i32(__first2),
            *__tree_const_iterator_i32_50d3::op_deref(&raw const __first1),
        );
        __tree_const_iterator_i32_50d3::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_19c7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_88a6(
    __alloc: *mut allocator_csub_match,
    mut __first1: *const csub_match,
    __last1: *const csub_match,
    mut __first2: *mut csub_match,
) -> *mut csub_match {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_35df);
    __make_exception_guard_9994(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9ea0::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_csub_match::construct_csub_match_csub_match_ref_0(
            *__alloc,
            __to_address_csub_match(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_35df::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a3f3(
    __alloc: *mut allocator_pair_i32_i32,
    mut __first1: *const pair_i32_i32,
    __last1: *const pair_i32_i32,
    mut __first2: *mut pair_i32_i32,
) -> *mut pair_i32_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1ca3);
    __make_exception_guard_5ae9(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d94d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_i32_i32::construct_pair_i32_i32_pair_i32_i32_ref_0(
            *__alloc,
            __to_address_pair_i32_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1ca3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8180(
    __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
    mut __first1: *const pair_span_const_u8_span_const_u8,
    __last1: *const pair_span_const_u8_span_const_u8,
    mut __first2: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3aaf);
    __make_exception_guard_416e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6399::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_2b02::construct_addb(
            *__alloc,
            __to_address_pair_span_const_u8_span_const_u8(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3aaf::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bdae(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_c6b1d,
    mut __first1: *const __Cr_pair_span_const_u8_member_5423f,
    __last1: *const __Cr_pair_span_const_u8_member_5423f,
    mut __first2: *mut __Cr_pair_span_const_u8_member_5423f,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_81a8);
    __make_exception_guard_e30a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_96f7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_d554::construct_73db(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_81a8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f98b(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_d22bc,
    mut __first1: *const __Cr_pair_span_const_u8_member_1a949,
    __last1: *const __Cr_pair_span_const_u8_member_1a949,
    mut __first2: *mut __Cr_pair_span_const_u8_member_1a949,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_d2d9);
    __make_exception_guard_6294(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7c97::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_6658::construct_0f5f(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_d2d9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3035(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_5e32e,
    mut __first1: *const __Cr_pair_span_const_u8_member_f376f,
    __last1: *const __Cr_pair_span_const_u8_member_f376f,
    mut __first2: *mut __Cr_pair_span_const_u8_member_f376f,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a2db);
    __make_exception_guard_ee80(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_f189::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_dddd::construct_13b3(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a2db::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ed67(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_652cf,
    mut __first1: *const __Cr_pair_span_const_u8_member_220ec,
    __last1: *const __Cr_pair_span_const_u8_member_220ec,
    mut __first2: *mut __Cr_pair_span_const_u8_member_220ec,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_58a7);
    __make_exception_guard_9012(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8871::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_e89c::construct_a1e4(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_58a7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cf9b(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_342fa,
    mut __first1: *const __Cr_pair_span_const_u8_member_1bc98,
    __last1: *const __Cr_pair_span_const_u8_member_1bc98,
    mut __first2: *mut __Cr_pair_span_const_u8_member_1bc98,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_018f);
    __make_exception_guard_3966(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_be29::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_d8cd::construct_69c0(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_018f::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_84b6(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_e9219,
    mut __first1: *const __Cr_pair_span_const_u8_member_022b3,
    __last1: *const __Cr_pair_span_const_u8_member_022b3,
    mut __first2: *mut __Cr_pair_span_const_u8_member_022b3,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6604);
    __make_exception_guard_a368(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3b88::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_2752::construct_6c18(
            *__alloc,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6604::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_044a(
    __alloc: *mut allocator_pair_string_string,
    mut __first1: *const pair_string_string,
    __last1: *const pair_string_string,
    mut __first2: *mut pair_string_string,
) -> *mut pair_string_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ab8e);
    __make_exception_guard_4698(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_17d7::__Cr_new_allocator_pair_string_string_ref_pair_string_st_7ebea(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_string::construct_e09c(
            *__alloc,
            __to_address_pair_string_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ab8e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d148(
    __alloc: *mut allocator_pair_usize_const_i8_ptr,
    mut __first1: *const pair_usize_const_i8_ptr,
    __last1: *const pair_usize_const_i8_ptr,
    mut __first2: *mut pair_usize_const_i8_ptr,
) -> *mut pair_usize_const_i8_ptr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4cea);
    __make_exception_guard_4e66(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_734f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f46d::construct_cef3(*__alloc, __to_address_pair_usize_const_i8_ptr(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4cea::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_69ff(
    __alloc: *mut allocator_49d4,
    mut __first1: *const pair_Handle_String__Handle_Object,
    __last1: *const pair_Handle_String__Handle_Object,
    mut __first2: *mut pair_Handle_String__Handle_Object,
) -> *mut pair_Handle_String__Handle_Object {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_dd38);
    __make_exception_guard_cb12(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3108::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ece8::construct_57ba(*__alloc, __to_address_03e4(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_dd38::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c4f(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    mut __first1: *const __Cr_pair_fn_void_ptr_77475,
    __last1: *const __Cr_pair_fn_void_ptr_77475,
    mut __first2: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f0af);
    __make_exception_guard_338d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_aee9::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::construct_pair_fn_void_ptr_bc06(
            *__alloc,
            __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f0af::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_70cf(
    __alloc: *mut allocator_shared_ptr_Global_Value,
    mut __first1: *const shared_ptr_Global_Value,
    __last1: *const shared_ptr_Global_Value,
    mut __first2: *mut shared_ptr_Global_Value,
) -> *mut shared_ptr_Global_Value {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_cc1c);
    __make_exception_guard_10c3(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_767f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_dc40::construct_8c19(*__alloc, __to_address_shared_ptr_Global_Value(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_cc1c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_af27(
    __alloc: *mut allocator_shared_ptr_StackFrame,
    mut __first1: *const shared_ptr_StackFrame,
    __last1: *const shared_ptr_StackFrame,
    mut __first2: *mut shared_ptr_StackFrame,
) -> *mut shared_ptr_StackFrame {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a555);
    __make_exception_guard_528a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_dd73::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_shared_ptr_StackFrame::construct_3b05(
            *__alloc,
            __to_address_shared_ptr_StackFrame(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a555::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_3b68(
    __alloc: *mut allocator_string,
    mut __first1: *const string,
    __last1: *const string,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1131);
    __make_exception_guard_c713(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_14228(*__alloc, __to_address_string(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1131::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_74e9(
    __alloc: *mut allocator_string,
    mut __first1: *const string_view,
    __last1: *const string_view,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1131);
    __make_exception_guard_c713(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_string_string_view_ref_0_allocator_string_ref_string_ptr_string_view_ref_017de(*__alloc, __to_address_string(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1131::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9d92(
    __alloc: *mut allocator_9b49,
    mut __first1: *const tuple_const_i8_ptr_601b,
    __last1: *const tuple_const_i8_ptr_601b,
    mut __first2: *mut tuple_const_i8_ptr_601b,
) -> *mut tuple_const_i8_ptr_601b {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_64f1);
    __make_exception_guard_e8dd(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c8b2::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_e46d::construct_3548(*__alloc, __to_address_b60b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_64f1::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_63fc(
    __alloc: *mut allocator_47f1,
    mut __first1: *const tuple_const_i8_ptr_0dbc,
    __last1: *const tuple_const_i8_ptr_0dbc,
    mut __first2: *mut tuple_const_i8_ptr_0dbc,
) -> *mut tuple_const_i8_ptr_0dbc {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_d46c);
    __make_exception_guard_46f1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_bf10::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_2ca2::construct_b5ca(*__alloc, __to_address_c41a(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_d46c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f557(
    __alloc: *mut allocator_unique_ptr_Task,
    mut __first1: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last1: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    mut __first2: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4ad5);
    __make_exception_guard_8a39(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_54c5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq_8d87(&raw const __first1, &raw const __last1) {
        allocator_traits_allocator_unique_ptr_Task::construct_unique_ptr_Task_5c9e(
            *__alloc,
            __to_address_unique_ptr_Task(__first2),
            move_iterator___wrap_iter_unique_ptr_Task_ptr::op_deref(&raw const __first1),
        );
        move_iterator___wrap_iter_unique_ptr_Task_ptr::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4ad5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_44d6(
    __alloc: *mut allocator_vector_u8,
    mut __first1: *const vector_u8,
    __last1: *const vector_u8,
    mut __first2: *mut vector_u8,
) -> *mut vector_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a4f5);
    __make_exception_guard_e696(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d4e8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_u8::construct_vector_u8_vector_u8_ref_0(
            *__alloc,
            __to_address_vector_u8(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a4f5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e4c5(
    __alloc: *mut allocator_vector_ValueType,
    mut __first1: *const vector_ValueType,
    __last1: *const vector_ValueType,
    mut __first2: *mut vector_ValueType,
) -> *mut vector_ValueType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a84c);
    __make_exception_guard_a361(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8336::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_ValueType::construct_vector_ValueType_06f7(
            *__alloc,
            __to_address_vector_ValueType(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a84c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_8d93(
    __alloc: *mut allocator_u8,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_df64);
    __make_exception_guard_6ef1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_u8::__Cr_construct_u8_i8_ref_0_allocator_u8_ref_u8_ptr_i8_ref_361_171df(
            *__alloc,
            __to_address_u8(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_df64::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_349b(
    __alloc: *mut allocator_u8,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_df64);
    __make_exception_guard_6ef1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_u8::__Cr_construct_u8_i8_ref_0_allocator_u8_ref_u8_ptr_i8_ref_361_d7af2(
            *__alloc,
            __to_address_u8(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_df64::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_c7e2(
    __alloc: *mut allocator_u8,
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_df64);
    __make_exception_guard_6ef1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_u8::construct_u8_u16_ref_0(*__alloc, __to_address_u8(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_df64::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e954(
    __alloc: *mut allocator_PatternItem,
    mut __first1: *const PatternItem,
    __last1: *const PatternItem,
    mut __first2: *mut PatternItem,
) -> *mut PatternItem {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_22ad);
    __make_exception_guard_fa60(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3624::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_PatternItem::construct_PatternItem_PatternItem_ref_0(
            *__alloc,
            __to_address_PatternItem(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_22ad::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_aa01(
    __alloc: *mut allocator_PatternMap,
    mut __first1: *const PatternMap,
    __last1: *const PatternMap,
    mut __first2: *mut PatternMap,
) -> *mut PatternMap {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a05c);
    __make_exception_guard_b68f(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a5f8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_PatternMap::construct_PatternMap_PatternMap_ref_0(
            *__alloc,
            __to_address_PatternMap(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a05c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_decf(
    __alloc: *mut allocator_PooledVirtualMemory,
    mut __first1: move_iterator_1808,
    __last1: move_iterator_1808,
    mut __first2: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_88ac);
    __make_exception_guard_139c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_98d5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq_4abf(&raw const __first1, &raw const __last1) {
        allocator_traits_allocator_PooledVirtualMemory::construct_e7a9(
            *__alloc,
            __to_address_PooledVirtualMemory(__first2),
            move_iterator_1808::op_deref(&raw const __first1),
        );
        move_iterator_1808::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_88ac::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f3bb(
    __alloc: *mut allocator_PooledPage,
    mut __first1: move_iterator___wrap_iter_PooledPage_ptr,
    __last1: move_iterator___wrap_iter_PooledPage_ptr,
    mut __first2: *mut PooledPage,
) -> *mut PooledPage {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ade1);
    __make_exception_guard_cb9f(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_bb55::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq_6d72(&raw const __first1, &raw const __last1) {
        allocator_traits_allocator_PooledPage::construct_PooledPage_PooledPage_0(
            *__alloc,
            __to_address_PooledPage(__first2),
            move_iterator___wrap_iter_PooledPage_ptr::op_deref(&raw const __first1),
        );
        move_iterator___wrap_iter_PooledPage_ptr::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ade1::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4007(
    __alloc: *mut allocator_DeserializationUnit,
    mut __first1: move_iterator_9eee,
    __last1: move_iterator_9eee,
    mut __first2: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_47ca);
    __make_exception_guard_c69d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_25e3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq_076d(&raw const __first1, &raw const __last1) {
        allocator_traits_allocator_DeserializationUnit::construct_4ce1(
            *__alloc,
            __to_address_DeserializationUnit(__first2),
            move_iterator_9eee::op_deref(&raw const __first1),
        );
        move_iterator_9eee::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_47ca::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_13c4(
    __alloc: *mut allocator_UnpublishedWasmCode,
    mut __first1: move_iterator_02cd,
    __last1: move_iterator_02cd,
    mut __first2: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6a3e);
    __make_exception_guard_f2dd(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e867::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq_79b8(&raw const __first1, &raw const __last1) {
        allocator_traits_allocator_UnpublishedWasmCode::construct_a0cd(
            *__alloc,
            __to_address_UnpublishedWasmCode(__first2),
            move_iterator_02cd::op_deref(&raw const __first1),
        );
        move_iterator_02cd::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6a3e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_aac4(
    __alloc: *mut allocator_String16,
    mut __first1: *const String16,
    __last1: *const String16,
    mut __first2: *mut String16,
) -> *mut String16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a98e);
    __make_exception_guard_b168(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_String16::construct_String16_String16_ref_0(
            *__alloc,
            __to_address_String16(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a98e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_61b46(
    p1: __Cr_allocator_u16_bd7c8,
    __first1: *const u16,
    __last1: *const u16,
    __first2: *mut u16,
) -> *mut u16 {
    __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_fb422(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0e8e(
    p1: allocator_const_i8_ptr,
    __first1: *const *const i8,
    __last1: *const *const i8,
    __first2: *mut *const i8,
) -> *mut *const i8 {
    copy_const_i8_ptr_ptr_i8_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_49c2(
    p1: allocator_BasePage_ptr,
    __first1: *mut *mut BasePage,
    __last1: *mut *mut BasePage,
    __first2: *mut *mut BasePage,
) -> *mut *mut BasePage {
    copy_BasePage_ptr_ptr_cfca(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_f64_const_f64_f64_0(
    p1: allocator_f64,
    __first1: *const f64,
    __last1: *const f64,
    __first2: *mut f64,
) -> *mut f64 {
    copy_const_f64_ptr_f64_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_f32_const_f32_f32_0(
    p1: allocator_f32,
    __first1: *const f32,
    __last1: *const f32,
    __first2: *mut f32,
) -> *mut f32 {
    copy_const_f32_ptr_f32_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_const_i32_i32_0(
    p1: allocator_i32,
    __first1: *const i32,
    __last1: *const i32,
    __first2: *mut i32,
) -> *mut i32 {
    copy_const_i32_ptr_i32_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ead3(
    p1: allocator_d52f,
    __first1: *mut variant_HistogramUpdate_4b84,
    __last1: *mut variant_HistogramUpdate_4b84,
    __first2: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    copy_a5da(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_const_u8_u8_0(
    p1: allocator_u8,
    __first1: *const u8,
    __last1: *const u8,
    __first2: *mut u8,
) -> *mut u8 {
    copy_const_u8_ptr_u8_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_u8_u8_0(
    p1: allocator_u8,
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
) -> *mut u8 {
    copy_u8_ptr_u8_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u32_const_u32_u32_0(
    p1: allocator_u32,
    __first1: *const u32,
    __last1: *const u32,
    __first2: *mut u32,
) -> *mut u32 {
    copy_const_u32_ptr_u32_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_usize_d21d(
    p1: allocator_usize,
    __first1: *const usize,
    __last1: *const usize,
    __first2: *mut usize,
) -> *mut usize {
    copy_const_usize_ptr_usize_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_a72e2(
    p1: __Cr_allocator_u16_52d2b,
    __first1: *const u16,
    __last1: *const u16,
    __first2: *mut u16,
) -> *mut u16 {
    __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_f0ef3(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2a31(
    p1: allocator_Allocation,
    __first1: *const AllocationProfile_Allocation,
    __last1: *const AllocationProfile_Allocation,
    __first2: *mut AllocationProfile_Allocation,
) -> *mut AllocationProfile_Allocation {
    copy_5f9e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Sample_2834(
    p1: allocator_Sample,
    __first1: *const AllocationProfile_Sample,
    __last1: *const AllocationProfile_Sample,
    __first2: *mut AllocationProfile_Sample,
) -> *mut AllocationProfile_Sample {
    copy_const_Sample_ptr_Sample_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6eea(
    p1: allocator_CpuProfileDeoptFrame,
    __first1: *const CpuProfileDeoptFrame,
    __last1: *const CpuProfileDeoptFrame,
    __first2: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    copy_4f9f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f7a6(
    p1: allocator_CpuProfileDeoptFrame,
    __first1: *mut CpuProfileDeoptFrame,
    __last1: *mut CpuProfileDeoptFrame,
    __first2: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    copy_aa7b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3987(
    p1: allocator_AddressRegion,
    __first1: *mut AddressRegion,
    __last1: *mut AddressRegion,
    __first2: *mut AddressRegion,
) -> *mut AddressRegion {
    copy_5dd7(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d4e5(
    p1: allocator_f53f,
    __first1: *const DiscriminatedUnion_f0d8,
    __last1: *const DiscriminatedUnion_f0d8,
    __first2: *mut DiscriminatedUnion_f0d8,
) -> *mut DiscriminatedUnion_f0d8 {
    copy_70de(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_01f6(
    p1: allocator_CodeEntryAndPosition,
    __first1: *const CodeEntryAndPosition,
    __last1: *const CodeEntryAndPosition,
    __first2: *mut CodeEntryAndPosition,
) -> *mut CodeEntryAndPosition {
    copy_73fa(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e71e(
    p1: allocator_CoverageBlock,
    __first1: *const CoverageBlock,
    __last1: *const CoverageBlock,
    __first2: *mut CoverageBlock,
) -> *mut CoverageBlock {
    copy_15f6(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e26e(
    p1: allocator_69af,
    __first1: *const DirectHandleUnchecked_JSMessageObject,
    __last1: *const DirectHandleUnchecked_JSMessageObject,
    __first2: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    copy_424c(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_08fe(
    p1: allocator_146d,
    __first1: *const DirectHandleUnchecked_SourceTextModule,
    __last1: *const DirectHandleUnchecked_SourceTextModule,
    __first2: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    copy_d227(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Flag_Flag_Flag_0(
    p1: allocator_Flag,
    __first1: *mut Flag,
    __last1: *mut Flag,
    __first2: *mut Flag,
) -> *mut Flag {
    copy_Flag_ptr_Flag_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cd7a(
    p1: allocator_LocalUnchecked_Message,
    __first1: *const LocalUnchecked_Message,
    __last1: *const LocalUnchecked_Message,
    __first2: *mut LocalUnchecked_Message,
) -> *mut LocalUnchecked_Message {
    copy_a332(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8bdc(
    p1: allocator_LocalUnchecked_Module,
    __first1: *const LocalUnchecked_Module,
    __last1: *const LocalUnchecked_Module,
    __first2: *mut LocalUnchecked_Module,
) -> *mut LocalUnchecked_Module {
    copy_8829(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_018c(
    p1: allocator_MachineRepresentation,
    __first1: *const MachineRepresentation,
    __last1: *const MachineRepresentation,
    __first2: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    copy_dfdc(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c750(
    p1: allocator_MutablePage_ptr,
    __first1: *const *mut MutablePage,
    __last1: *const *mut MutablePage,
    __first2: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    copy_634e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_46dd(
    p1: allocator_PinnedObjectEntry,
    __first1: *const PinnedObjectEntry,
    __last1: *const PinnedObjectEntry,
    __first2: *mut PinnedObjectEntry,
) -> *mut PinnedObjectEntry {
    copy_6b8a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_50d9(
    p1: allocator_ReadOnlyPage_ptr,
    __first1: *const *mut ReadOnlyPage,
    __last1: *const *mut ReadOnlyPage,
    __first2: *mut *mut ReadOnlyPage,
) -> *mut *mut ReadOnlyPage {
    copy_2585(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_792a(
    p1: allocator_SerializeEmbedderFieldsCallback,
    __first1: *const SerializeEmbedderFieldsCallback,
    __last1: *const SerializeEmbedderFieldsCallback,
    __first2: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializeEmbedderFieldsCallback {
    copy_c77b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c6d3(
    p1: allocator_Tagged_Context,
    __first1: *const Tagged_Context,
    __last1: *const Tagged_Context,
    __first2: *mut Tagged_Context,
) -> *mut Tagged_Context {
    copy_5e0c(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2822(
    p1: allocator_Tagged_HeapObject,
    __first1: *mut Tagged_HeapObject,
    __last1: *mut Tagged_HeapObject,
    __first2: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    copy_31bd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_55e1(
    p1: allocator_CaseInfo,
    __first1: *const CaseInfo,
    __last1: *const CaseInfo,
    __first2: *mut CaseInfo,
) -> *mut CaseInfo {
    copy_const_CaseInfo_ptr_CaseInfo_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5e34(
    p1: __Cr_allocator_Node_ptr_7b282,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    copy_const_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Type_const_Type_Type_0(
    p1: __Cr_allocator_Type_a33b9,
    __first1: *const crate::src::compiler::turbofan_types::Type,
    __last1: *const crate::src::compiler::turbofan_types::Type,
    __first2: *mut crate::src::compiler::turbofan_types::Type,
) -> *mut crate::src::compiler::turbofan_types::Type {
    copy_const_Type_ptr_Type_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7460(
    p1: __Cr_allocator_BasicBlock_ptr_c2c1c,
    __first1: *mut *mut BasicBlock,
    __last1: *mut *mut BasicBlock,
    __first2: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    copy_7dd0(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4295(
    p1: __Cr_allocator_BasicBlock_ptr_c2c1c,
    __first1: *const *mut BasicBlock,
    __last1: *const *mut BasicBlock,
    __first2: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    copy_0bd4(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1885(
    p1: __Cr_allocator_Variable_ptr_247c4,
    __first1: *const *mut SubgraphBase_3fd1_Variable,
    __last1: *const *mut SubgraphBase_3fd1_Variable,
    __first2: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    copy_f38a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2fd0(
    p1: allocator_LiftoffVarState,
    __first1: *mut LiftoffVarState,
    __last1: *mut LiftoffVarState,
    __first2: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    copy_48cd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bda2(
    p1: allocator_ModuleTypeIndex,
    __first1: *const ModuleTypeIndex,
    __last1: *const ModuleTypeIndex,
    __first2: *mut ModuleTypeIndex,
) -> *mut ModuleTypeIndex {
    copy_18bd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a7a0(
    p1: allocator_ValueType,
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *mut ValueType,
) -> *mut ValueType {
    copy_66c2(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e8e5(
    p1: allocator_WasmCode_ptr,
    __first1: *mut *mut WasmCode,
    __last1: *mut *mut WasmCode,
    __first2: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    copy_WasmCode_ptr_ptr_b674(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_445f(
    p1: allocator_WasmCompilationUnit,
    __first1: *mut WasmCompilationUnit,
    __last1: *mut WasmCompilationUnit,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    copy_098b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7999(
    p1: allocator_WasmExport,
    __first1: *const WasmExport,
    __last1: *const WasmExport,
    __first2: *mut WasmExport,
) -> *mut WasmExport {
    copy_597b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_fn_const_fn_fn_0(
    p1: allocator_fn,
    __first1: *const Option<unsafe fn(*mut Isolate)>,
    __last1: *const Option<unsafe fn(*mut Isolate)>,
    __first2: *mut Option<unsafe fn(*mut Isolate)>,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    copy_const_fn_ptr_fn_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_baf2(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __unwrap_range_i8_ptr_i8_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_f1f6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u16_ptr_cd74(__first2),
    );
    __rewrap_iter_u16_ptr_u16_ptr_6fdb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_0f4a(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_d38a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u16_ptr_cd74(__first2),
    );
    __rewrap_iter_u16_ptr_u16_ptr_6fdb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_f4ef(
    __alloc: __Cr_allocator_u16_bd7c8,
    __first1: *const u16,
    __last1: *const u16,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_1d9da(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_61b46(__alloc, unwrapped_range.first, unwrapped_range.second, __unwrap_iter_u16_ptr_cd74(__first2));
    __rewrap_iter_u16_ptr_u16_ptr_6fdb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_daaf(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    __first1: *const u16,
    __last1: *const u16,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_3617(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u16_ptr_cd74(__first2),
    );
    __rewrap_iter_u16_ptr_u16_ptr_6fdb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0030(
    __alloc: allocator_const_i8_ptr,
    __first1: *const *const i8,
    __last1: *const *const i8,
    __first2: *mut *const i8,
) -> *mut *const i8 {
    let unwrapped_range = __unwrap_range_const_i8_ptr_ptr_6af6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0e8e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i8_ptr_ptr_6b33(__first2),
    );
    __rewrap_iter_i8_ptr_ptr_c78d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_27d1(
    __alloc: *mut allocator_const_CompilationDependency_ptr,
    __first1: __hash_const_iterator_fc21,
    __last1: __hash_const_iterator_fc21,
    __first2: *mut *const CompilationDependency,
) -> *mut *const CompilationDependency {
    let unwrapped_range = __unwrap_range_9e2c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ee27(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3079(__first2),
    );
    __rewrap_iter_4d1f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3ef0(
    __alloc: allocator_BasePage_ptr,
    __first1: __wrap_iter_BasePage_ptr_ptr,
    __last1: __wrap_iter_BasePage_ptr_ptr,
    __first2: *mut *mut BasePage,
) -> *mut *mut BasePage {
    let unwrapped_range = __unwrap_range_2d6f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_49c2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_BasePage_ptr_ptr_bf0f(__first2),
    );
    __rewrap_iter_BasePage_ptr_ptr_ff60(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_f64_412d(
    __alloc: allocator_f64,
    __first1: *const f64,
    __last1: *const f64,
    __first2: *mut f64,
) -> *mut f64 {
    let unwrapped_range = __unwrap_range_const_f64_ptr_const_f64_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_f64_const_f64_f64_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f64_ptr_78d3(__first2),
    );
    __rewrap_iter_f64_ptr_f64_ptr_3aa2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_f32_deb1(
    __alloc: allocator_f32,
    __first1: *const f32,
    __last1: *const f32,
    __first2: *mut f32,
) -> *mut f32 {
    let unwrapped_range = __unwrap_range_const_f32_ptr_const_f32_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_f32_const_f32_f32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f32_ptr_c86e(__first2),
    );
    __rewrap_iter_f32_ptr_f32_ptr_a995(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ab65(
    __alloc: *mut allocator_UnicodeString,
    __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let unwrapped_range = __unwrap_range_cbfd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6337(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fa3b(__first2),
    );
    __rewrap_iter_c51d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_62ba(
    __alloc: allocator_i32,
    __first1: *const i32,
    __last1: *const i32,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __unwrap_range_const_i32_ptr_const_i32_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_const_i32_i32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_8e95(
    __alloc: *mut allocator_i32,
    __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __unwrap_range_a07e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_a6e3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8393(
    __alloc: *mut allocator_csub_match,
    __first1: *const csub_match,
    __last1: *const csub_match,
    __first2: *mut csub_match,
) -> *mut csub_match {
    let unwrapped_range = __unwrap_range_f98d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_88a6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_csub_match_ptr_d205(__first2),
    );
    __rewrap_iter_csub_match_ptr_395d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0159(
    __alloc: *mut allocator_pair_i32_i32,
    __first1: *const pair_i32_i32,
    __last1: *const pair_i32_i32,
    __first2: *mut pair_i32_i32,
) -> *mut pair_i32_i32 {
    let unwrapped_range = __unwrap_range_4532(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a3f3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_pair_i32_i32_ptr_af68(__first2),
    );
    __rewrap_iter_pair_i32_i32_ptr_41ac(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5911(
    __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
    __first1: *const pair_span_const_u8_span_const_u8,
    __last1: *const pair_span_const_u8_span_const_u8,
    __first2: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    let unwrapped_range = __unwrap_range_70da(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8180(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_41dc(__first2),
    );
    __rewrap_iter_7cb4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_694b(
    __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
    __first1: __wrap_iter_6549,
    __last1: __wrap_iter_6549,
    __first2: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    let unwrapped_range = __unwrap_range_47ff(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8180(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_41dc(__first2),
    );
    __rewrap_iter_7cb4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_98c7(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_c6b1d,
    __first1: *const __Cr_pair_span_const_u8_member_5423f,
    __last1: *const __Cr_pair_span_const_u8_member_5423f,
    __first2: *mut __Cr_pair_span_const_u8_member_5423f,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    let unwrapped_range = __unwrap_range_28dd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bdae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_b44a(__first2),
    );
    __rewrap_iter_c20a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8886(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_d22bc,
    __first1: *const __Cr_pair_span_const_u8_member_1a949,
    __last1: *const __Cr_pair_span_const_u8_member_1a949,
    __first2: *mut __Cr_pair_span_const_u8_member_1a949,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    let unwrapped_range = __unwrap_range_afcf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f98b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9c9f(__first2),
    );
    __rewrap_iter_597c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3cec(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_5e32e,
    __first1: *const __Cr_pair_span_const_u8_member_f376f,
    __last1: *const __Cr_pair_span_const_u8_member_f376f,
    __first2: *mut __Cr_pair_span_const_u8_member_f376f,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    let unwrapped_range = __unwrap_range_3cc8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3035(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3eaf(__first2),
    );
    __rewrap_iter_ee44(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f3f3(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_652cf,
    __first1: *const __Cr_pair_span_const_u8_member_220ec,
    __last1: *const __Cr_pair_span_const_u8_member_220ec,
    __first2: *mut __Cr_pair_span_const_u8_member_220ec,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    let unwrapped_range = __unwrap_range_e122(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ed67(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fc11(__first2),
    );
    __rewrap_iter_9811(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1484(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_342fa,
    __first1: *const __Cr_pair_span_const_u8_member_1bc98,
    __last1: *const __Cr_pair_span_const_u8_member_1bc98,
    __first2: *mut __Cr_pair_span_const_u8_member_1bc98,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    let unwrapped_range = __unwrap_range_96f8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cf9b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_35a2(__first2),
    );
    __rewrap_iter_a6dc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d515(
    __alloc: *mut __Cr_allocator_pair_span_const_u8_member_e9219,
    __first1: *const __Cr_pair_span_const_u8_member_022b3,
    __last1: *const __Cr_pair_span_const_u8_member_022b3,
    __first2: *mut __Cr_pair_span_const_u8_member_022b3,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    let unwrapped_range = __unwrap_range_0951(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_84b6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_91af(__first2),
    );
    __rewrap_iter_36e6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0028(
    __alloc: *mut allocator_pair_string_string,
    __first1: *const pair_string_string,
    __last1: *const pair_string_string,
    __first2: *mut pair_string_string,
) -> *mut pair_string_string {
    let unwrapped_range = __unwrap_range_af7c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_044a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_bf74(__first2),
    );
    __rewrap_iter_00cf(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c07f(
    __alloc: *mut allocator_pair_usize_const_i8_ptr,
    __first1: *const pair_usize_const_i8_ptr,
    __last1: *const pair_usize_const_i8_ptr,
    __first2: *mut pair_usize_const_i8_ptr,
) -> *mut pair_usize_const_i8_ptr {
    let unwrapped_range = __unwrap_range_58b3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d148(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ecb8(__first2),
    );
    __rewrap_iter_82e1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3577(
    __alloc: *mut allocator_49d4,
    __first1: *const pair_Handle_String__Handle_Object,
    __last1: *const pair_Handle_String__Handle_Object,
    __first2: *mut pair_Handle_String__Handle_Object,
) -> *mut pair_Handle_String__Handle_Object {
    let unwrapped_range = __unwrap_range_30de(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_69ff(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4cc4(__first2),
    );
    __rewrap_iter_fea0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_66cb(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    __first1: *const __Cr_pair_fn_void_ptr_77475,
    __last1: *const __Cr_pair_fn_void_ptr_77475,
    __first2: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    let unwrapped_range = __unwrap_range_d6cc(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c4f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4bb7(__first2),
    );
    __rewrap_iter_2f0e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a6dc(
    __alloc: *mut allocator_shared_ptr_Global_Value,
    __first1: *const shared_ptr_Global_Value,
    __last1: *const shared_ptr_Global_Value,
    __first2: *mut shared_ptr_Global_Value,
) -> *mut shared_ptr_Global_Value {
    let unwrapped_range = __unwrap_range_56d9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_70cf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_65f1(__first2),
    );
    __rewrap_iter_9ee9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_126a(
    __alloc: *mut allocator_shared_ptr_StackFrame,
    __first1: *const shared_ptr_StackFrame,
    __last1: *const shared_ptr_StackFrame,
    __first2: *mut shared_ptr_StackFrame,
) -> *mut shared_ptr_StackFrame {
    let unwrapped_range = __unwrap_range_dbfa(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_af27(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_75ac(__first2),
    );
    __rewrap_iter_357a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_8b3b(
    __alloc: *mut allocator_string,
    __first1: *const string,
    __last1: *const string,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_const_string_ptr_d7c9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_3b68(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_5bc5(
    __alloc: *mut allocator_string,
    __first1: __wrap_iter_const_string_ptr,
    __last1: __wrap_iter_const_string_ptr,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_7f66(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_3b68(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_fb62(
    __alloc: *mut allocator_string,
    __first1: __wrap_iter_const_string_view_ptr,
    __last1: __wrap_iter_const_string_view_ptr,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_5e81(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1235(
    __alloc: *mut allocator_9b49,
    __first1: *const tuple_const_i8_ptr_601b,
    __last1: *const tuple_const_i8_ptr_601b,
    __first2: *mut tuple_const_i8_ptr_601b,
) -> *mut tuple_const_i8_ptr_601b {
    let unwrapped_range = __unwrap_range_4d35(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9d92(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_c9f4(__first2),
    );
    __rewrap_iter_3f2a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bd33(
    __alloc: *mut allocator_47f1,
    __first1: *const tuple_const_i8_ptr_0dbc,
    __last1: *const tuple_const_i8_ptr_0dbc,
    __first2: *mut tuple_const_i8_ptr_0dbc,
) -> *mut tuple_const_i8_ptr_0dbc {
    let unwrapped_range = __unwrap_range_ffc9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_63fc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6876(__first2),
    );
    __rewrap_iter_3815(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f3e6(
    __alloc: *mut allocator_unique_ptr_Task,
    __first1: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last1: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __first2: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    let unwrapped_range = __unwrap_range_fdb6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f557(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9796(__first2),
    );
    __rewrap_iter_d11b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d1c1(
    __alloc: allocator_d52f,
    __first1: __wrap_iter_545b,
    __last1: __wrap_iter_545b,
    __first2: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    let unwrapped_range = __unwrap_range_1276(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ead3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d4d9(__first2),
    );
    __rewrap_iter_31ce(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_11a0(
    __alloc: *mut allocator_vector_u8,
    __first1: *const vector_u8,
    __last1: *const vector_u8,
    __first2: *mut vector_u8,
) -> *mut vector_u8 {
    let unwrapped_range = __unwrap_range_066b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_44d6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_vector_u8_ptr_be19(__first2),
    );
    __rewrap_iter_vector_u8_ptr_7515(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ab5e(
    __alloc: *mut allocator_vector_ValueType,
    __first1: *const vector_ValueType,
    __last1: *const vector_ValueType,
    __first2: *mut vector_ValueType,
) -> *mut vector_ValueType {
    let unwrapped_range = __unwrap_range_a12b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e4c5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2e9d(__first2),
    );
    __rewrap_iter_7088(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_a712(
    __alloc: *mut allocator_u8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_349b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_c7e7(
    __alloc: allocator_u8,
    __first1: *const u8,
    __last1: *const u8,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_const_u8_ptr_const_u8_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_const_u8_u8_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_be6a(
    __alloc: *mut allocator_u8,
    __first1: __wrap_iter_i8_ptr,
    __last1: __wrap_iter_i8_ptr,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_b324(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_8d93(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_e5a3(
    __alloc: *mut allocator_u8,
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_93a3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_349b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_26d3(
    __alloc: allocator_u8,
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_98eb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_const_u8_u8_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_d3ba(
    __alloc: *mut allocator_u8,
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_f78f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_c7e2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_3a35(
    __alloc: allocator_u8,
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_e309(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_u8_u8_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_9747(
    __alloc: allocator_u8,
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __unwrap_range_u8_ptr_u8_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_u8_u8_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u32_f127(
    __alloc: allocator_u32,
    __first1: *const u32,
    __last1: *const u32,
    __first2: *mut u32,
) -> *mut u32 {
    let unwrapped_range = __unwrap_range_const_u32_ptr_const_u32_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u32_const_u32_u32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u32_ptr_9efb(__first2),
    );
    __rewrap_iter_u32_ptr_u32_ptr_7e41(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_usize_1efd(
    __alloc: allocator_usize,
    __first1: *const usize,
    __last1: *const usize,
    __first2: *mut usize,
) -> *mut usize {
    let unwrapped_range = __unwrap_range_const_usize_ptr_const_usize_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_usize_d21d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_usize_ptr_4586(__first2),
    );
    __rewrap_iter_usize_ptr_52c7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_a36a(
    __alloc: __Cr_allocator_u16_52d2b,
    __first1: *const u16,
    __last1: *const u16,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_a72e2(__alloc, unwrapped_range.first, unwrapped_range.second, __unwrap_iter_u16_ptr_e878(__first2));
    __rewrap_iter_u16_ptr_u16_ptr_246f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_564c(
    __alloc: allocator_Allocation,
    __first1: *const AllocationProfile_Allocation,
    __last1: *const AllocationProfile_Allocation,
    __first2: *mut AllocationProfile_Allocation,
) -> *mut AllocationProfile_Allocation {
    let unwrapped_range = __unwrap_range_2c1e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2a31(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Allocation_ptr_ffc3(__first2),
    );
    __rewrap_iter_Allocation_ptr_f656(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Sample_fa34(
    __alloc: allocator_Sample,
    __first1: *const AllocationProfile_Sample,
    __last1: *const AllocationProfile_Sample,
    __first2: *mut AllocationProfile_Sample,
) -> *mut AllocationProfile_Sample {
    let unwrapped_range = __unwrap_range_const_Sample_ptr_fb76(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Sample_2834(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Sample_ptr_ab8e(__first2),
    );
    __rewrap_iter_Sample_ptr_450b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_124d(
    __alloc: allocator_CpuProfileDeoptFrame,
    __first1: *const CpuProfileDeoptFrame,
    __last1: *const CpuProfileDeoptFrame,
    __first2: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    let unwrapped_range = __unwrap_range_a5d4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6eea(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0376(__first2),
    );
    __rewrap_iter_6f99(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1b27(
    __alloc: allocator_CpuProfileDeoptFrame,
    __first1: *mut CpuProfileDeoptFrame,
    __last1: *mut CpuProfileDeoptFrame,
    __first2: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    let unwrapped_range = __unwrap_range_e1c0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f7a6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0376(__first2),
    );
    __rewrap_iter_6f99(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0ef8(
    __alloc: allocator_AddressRegion,
    __first1: __wrap_iter_AddressRegion_ptr,
    __last1: __wrap_iter_AddressRegion_ptr,
    __first2: *mut AddressRegion,
) -> *mut AddressRegion {
    let unwrapped_range = __unwrap_range_deaf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3987(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_eeaa(__first2),
    );
    __rewrap_iter_e2ae(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1ed6(
    __alloc: allocator_f53f,
    __first1: __wrap_iter_769d,
    __last1: __wrap_iter_769d,
    __first2: *mut DiscriminatedUnion_f0d8,
) -> *mut DiscriminatedUnion_f0d8 {
    let unwrapped_range = __unwrap_range_2e1b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d4e5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_c1c3(__first2),
    );
    __rewrap_iter_8baa(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_55f9(
    __alloc: *mut allocator_PatternItem,
    __first1: *const PatternItem,
    __last1: *const PatternItem,
    __first2: *mut PatternItem,
) -> *mut PatternItem {
    let unwrapped_range = __unwrap_range_d8bc(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e954(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_PatternItem_ptr_f20f(__first2),
    );
    __rewrap_iter_PatternItem_ptr_0582(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b896(
    __alloc: *mut allocator_PatternMap,
    __first1: *const PatternMap,
    __last1: *const PatternMap,
    __first2: *mut PatternMap,
) -> *mut PatternMap {
    let unwrapped_range = __unwrap_range_cf40(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_aa01(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_PatternMap_ptr_6959(__first2),
    );
    __rewrap_iter_PatternMap_ptr_57e7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c9d9(
    __alloc: allocator_CodeEntryAndPosition,
    __first1: *const CodeEntryAndPosition,
    __last1: *const CodeEntryAndPosition,
    __first2: *mut CodeEntryAndPosition,
) -> *mut CodeEntryAndPosition {
    let unwrapped_range = __unwrap_range_b16a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_01f6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_06b2(__first2),
    );
    __rewrap_iter_15bf(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8f87(
    __alloc: allocator_CoverageBlock,
    __first1: *const CoverageBlock,
    __last1: *const CoverageBlock,
    __first2: *mut CoverageBlock,
) -> *mut CoverageBlock {
    let unwrapped_range = __unwrap_range_0acb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e71e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0f5d(__first2),
    );
    __rewrap_iter_9ede(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4600(
    __alloc: allocator_69af,
    __first1: *const DirectHandleUnchecked_JSMessageObject,
    __last1: *const DirectHandleUnchecked_JSMessageObject,
    __first2: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    let unwrapped_range = __unwrap_range_8da9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e26e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_68b3(__first2),
    );
    __rewrap_iter_94b7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0114(
    __alloc: allocator_146d,
    __first1: *const DirectHandleUnchecked_SourceTextModule,
    __last1: *const DirectHandleUnchecked_SourceTextModule,
    __first2: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    let unwrapped_range = __unwrap_range_6c2d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_08fe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_b7e1(__first2),
    );
    __rewrap_iter_ff96(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Flag_1930(
    __alloc: allocator_Flag,
    __first1: *mut Flag,
    __last1: *mut Flag,
    __first2: *mut Flag,
) -> *mut Flag {
    let unwrapped_range = __unwrap_range_Flag_ptr_Flag_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Flag_Flag_Flag_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Flag_ptr_a122(__first2),
    );
    __rewrap_iter_Flag_ptr_dea8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3c91(
    __alloc: allocator_LocalUnchecked_Message,
    __first1: *const LocalUnchecked_Message,
    __last1: *const LocalUnchecked_Message,
    __first2: *mut LocalUnchecked_Message,
) -> *mut LocalUnchecked_Message {
    let unwrapped_range = __unwrap_range_9b1f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cd7a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e98a(__first2),
    );
    __rewrap_iter_9d3a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ea9f(
    __alloc: allocator_LocalUnchecked_Module,
    __first1: *const LocalUnchecked_Module,
    __last1: *const LocalUnchecked_Module,
    __first2: *mut LocalUnchecked_Module,
) -> *mut LocalUnchecked_Module {
    let unwrapped_range = __unwrap_range_ada3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8bdc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_90d9(__first2),
    );
    __rewrap_iter_f5a9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_214c(
    __alloc: allocator_MachineRepresentation,
    __first1: *const MachineRepresentation,
    __last1: *const MachineRepresentation,
    __first2: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    let unwrapped_range = __unwrap_range_8d03(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_018c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6166(__first2),
    );
    __rewrap_iter_5a8f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_17f8(
    __alloc: *mut allocator_PooledVirtualMemory,
    __first1: move_iterator_1808,
    __last1: move_iterator_1808,
    __first2: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    let unwrapped_range = __unwrap_range_ce35(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_decf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_457d(__first2),
    );
    __rewrap_iter_2632(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f11b(
    __alloc: allocator_MutablePage_ptr,
    __first1: *const *mut MutablePage,
    __last1: *const *mut MutablePage,
    __first2: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    let unwrapped_range = __unwrap_range_4241(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c750(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_39e3(__first2),
    );
    __rewrap_iter_3e35(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5e0f(
    __alloc: allocator_PinnedObjectEntry,
    __first1: *const PinnedObjectEntry,
    __last1: *const PinnedObjectEntry,
    __first2: *mut PinnedObjectEntry,
) -> *mut PinnedObjectEntry {
    let unwrapped_range = __unwrap_range_4374(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_46dd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9eed(__first2),
    );
    __rewrap_iter_062a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b6cf(
    __alloc: *mut allocator_PooledPage,
    __first1: move_iterator___wrap_iter_PooledPage_ptr,
    __last1: move_iterator___wrap_iter_PooledPage_ptr,
    __first2: *mut PooledPage,
) -> *mut PooledPage {
    let unwrapped_range = __unwrap_range_7f26(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f3bb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_PooledPage_ptr_956f(__first2),
    );
    __rewrap_iter_PooledPage_ptr_348b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_08c6(
    __alloc: allocator_ReadOnlyPage_ptr,
    __first1: *const *mut ReadOnlyPage,
    __last1: *const *mut ReadOnlyPage,
    __first2: *mut *mut ReadOnlyPage,
) -> *mut *mut ReadOnlyPage {
    let unwrapped_range = __unwrap_range_21a8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_50d9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d5ab(__first2),
    );
    __rewrap_iter_2ce4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bb46(
    __alloc: allocator_SerializeEmbedderFieldsCallback,
    __first1: *const SerializeEmbedderFieldsCallback,
    __last1: *const SerializeEmbedderFieldsCallback,
    __first2: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializeEmbedderFieldsCallback {
    let unwrapped_range = __unwrap_range_0b4f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_792a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6e8f(__first2),
    );
    __rewrap_iter_623d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a7d6(
    __alloc: allocator_Tagged_Context,
    __first1: *const Tagged_Context,
    __last1: *const Tagged_Context,
    __first2: *mut Tagged_Context,
) -> *mut Tagged_Context {
    let unwrapped_range = __unwrap_range_fa2d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c6d3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_b65f(__first2),
    );
    __rewrap_iter_bd01(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1e8a(
    __alloc: allocator_Tagged_HeapObject,
    __first1: __wrap_iter_Tagged_HeapObject_ptr,
    __last1: __wrap_iter_Tagged_HeapObject_ptr,
    __first2: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    let unwrapped_range = __unwrap_range_2da3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2822(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7141(__first2),
    );
    __rewrap_iter_9337(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d634(
    __alloc: allocator_CaseInfo,
    __first1: *const CaseInfo,
    __last1: *const CaseInfo,
    __first2: *mut CaseInfo,
) -> *mut CaseInfo {
    let unwrapped_range = __unwrap_range_2450(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_55e1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_CaseInfo_ptr_b7ad(__first2),
    );
    __rewrap_iter_CaseInfo_ptr_dc80(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8459(
    __alloc: __Cr_allocator_Node_ptr_7b282,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __unwrap_range_9129(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5e34(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_d11b(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_c16f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Type_976d(
    __alloc: __Cr_allocator_Type_a33b9,
    __first1: *const crate::src::compiler::turbofan_types::Type,
    __last1: *const crate::src::compiler::turbofan_types::Type,
    __first2: *mut crate::src::compiler::turbofan_types::Type,
) -> *mut crate::src::compiler::turbofan_types::Type {
    let unwrapped_range = __unwrap_range_const_Type_ptr_const_Type_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Type_const_Type_Type_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Type_ptr_739d(__first2),
    );
    __rewrap_iter_Type_ptr_3316(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ff75(
    __alloc: __Cr_allocator_BasicBlock_ptr_c2c1c,
    __first1: *mut *mut BasicBlock,
    __last1: *mut *mut BasicBlock,
    __first2: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    let unwrapped_range = __unwrap_range_65f5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7460(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4acb(__first2),
    );
    __rewrap_iter_db7b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5725(
    __alloc: __Cr_allocator_BasicBlock_ptr_c2c1c,
    __first1: *const *mut BasicBlock,
    __last1: *const *mut BasicBlock,
    __first2: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    let unwrapped_range = __unwrap_range_cd51(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4295(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4acb(__first2),
    );
    __rewrap_iter_db7b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cccf(
    __alloc: __Cr_allocator_Variable_ptr_247c4,
    __first1: *const *mut SubgraphBase_3fd1_Variable,
    __last1: *const *mut SubgraphBase_3fd1_Variable,
    __first2: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    let unwrapped_range = __unwrap_range_99de(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1885(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Variable_ptr_ptr_10aa(__first2),
    );
    __rewrap_iter_Variable_ptr_ptr_8bc4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0752(
    __alloc: *mut allocator_DeserializationUnit,
    __first1: move_iterator_9eee,
    __last1: move_iterator_9eee,
    __first2: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    let unwrapped_range = __unwrap_range_dd83(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4007(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_385b(__first2),
    );
    __rewrap_iter_31b1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e6d4(
    __alloc: allocator_LiftoffVarState,
    __first1: *mut LiftoffVarState,
    __last1: *mut LiftoffVarState,
    __first2: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    let unwrapped_range = __unwrap_range_6f35(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2fd0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0fde(__first2),
    );
    __rewrap_iter_3a27(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1de0(
    __alloc: allocator_ModuleTypeIndex,
    __first1: *const ModuleTypeIndex,
    __last1: *const ModuleTypeIndex,
    __first2: *mut ModuleTypeIndex,
) -> *mut ModuleTypeIndex {
    let unwrapped_range = __unwrap_range_20fd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bda2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_712e(__first2),
    );
    __rewrap_iter_d376(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_934d(
    __alloc: *mut allocator_UnpublishedWasmCode,
    __first1: move_iterator_02cd,
    __last1: move_iterator_02cd,
    __first2: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    let unwrapped_range = __unwrap_range_2ae5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_13c4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_947a(__first2),
    );
    __rewrap_iter_d445(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b9da(
    __alloc: allocator_ValueType,
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *mut ValueType,
) -> *mut ValueType {
    let unwrapped_range = __unwrap_range_6bf8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a7a0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ValueType_ptr_e31a(__first2),
    );
    __rewrap_iter_ValueType_ptr_fa87(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a8d4(
    __alloc: allocator_WasmCode_ptr,
    __first1: *mut *mut WasmCode,
    __last1: *mut *mut WasmCode,
    __first2: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    let unwrapped_range = __unwrap_range_WasmCode_ptr_ptr_11f0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e8e5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmCode_ptr_ptr_5870(__first2),
    );
    __rewrap_iter_WasmCode_ptr_ptr_4c24(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6ad0(
    __alloc: allocator_WasmCompilationUnit,
    __first1: __wrap_iter_WasmCompilationUnit_ptr,
    __last1: __wrap_iter_WasmCompilationUnit_ptr,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    let unwrapped_range = __unwrap_range_cf50(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_445f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_8bec(__first2),
    );
    __rewrap_iter_53ee(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2099(
    __alloc: allocator_WasmExport,
    __first1: *const WasmExport,
    __last1: *const WasmExport,
    __first2: *mut WasmExport,
) -> *mut WasmExport {
    let unwrapped_range = __unwrap_range_db21(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7999(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmExport_ptr_a633(__first2),
    );
    __rewrap_iter_WasmExport_ptr_fc23(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_80b4(
    __alloc: *mut allocator_String16,
    __first1: *const String16,
    __last1: *const String16,
    __first2: *mut String16,
) -> *mut String16 {
    let unwrapped_range = __unwrap_range_4ac5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_aac4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_String16_ptr_dce5(__first2),
    );
    __rewrap_iter_String16_ptr_9081(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_fn_29fd(
    __alloc: allocator_fn,
    __first1: *const Option<unsafe fn(*mut Isolate)>,
    __last1: *const Option<unsafe fn(*mut Isolate)>,
    __first2: *mut Option<unsafe fn(*mut Isolate)>,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    let unwrapped_range = __unwrap_range_const_fn_ptr_const_fn_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_fn_const_fn_fn_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fn_ptr_7af0(__first2),
    );
    __rewrap_iter_fn_ptr_fn_ptr_252e(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Entry_Entry_ptr_allocator_Entry_ref_Entry_ptr_Entry_ptr_Entry_p_fcf2a(
    __alloc: *mut __Cr_allocator_Entry_f5b9f,
    __first: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __result: *mut FastIterateArray_Entry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Entry_Entry_ptr_141_3e5c4(__result) as *mut rt::c_void,
        __Cr___to_address_Entry_Entry_ptr_141_3e5c4(__first) as *const rt::c_void,
        size_of::<FastIterateArray_Entry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d13f(
    __alloc: *mut allocator_LoopHeader,
    __first: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
    __last: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
    __result: *mut RawMachineAssembler_MakeReschedulable_LoopHeader,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LoopHeader(__result) as *mut rt::c_void,
        __to_address_LoopHeader(__first) as *const rt::c_void,
        size_of::<RawMachineAssembler_MakeReschedulable_LoopHeader>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0414(
    __alloc: *mut allocator_StackTraceDebugDetails,
    __first: *mut StackTraceDebugDetails,
    __last: *mut StackTraceDebugDetails,
    mut __result: *mut StackTraceDebugDetails,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_8cbd);
        __make_exception_guard_e656(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d407::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_StackTraceDebugDetails::construct_56ce(
                *__alloc,
                __to_address_StackTraceDebugDetails(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_8cbd::__complete(&raw mut guard);
        __allocator_destroy_c097(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_i8_ptr_i8_ptr_ptr(
    __alloc: *mut allocator_i8_ptr,
    __first: *mut *mut i8,
    __last: *mut *mut i8,
    __result: *mut *mut i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_i8_ptr(__result) as *mut rt::c_void,
        __to_address_i8_ptr(__first) as *const rt::c_void,
        size_of::<*mut i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_u16_u16_ptr_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_402_7e277(
    __alloc: *mut __Cr_allocator_u16_bd7c8,
    __first: *mut u16,
    __last: *mut u16,
    __result: *mut u16,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_u16_u16_ptr_141_9f086(__result) as *mut rt::c_void,
        __Cr___to_address_u16_u16_ptr_141_9f086(__first) as *const rt::c_void,
        size_of::<u16>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_i8_i8_ptr(
    __alloc: *mut allocator_i8,
    __first: *mut i8,
    __last: *mut i8,
    __result: *mut i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_i8_i8_ptr_141_45058(__result) as *mut rt::c_void,
        __Cr___to_address_i8_i8_ptr_141_45058(__first) as *const rt::c_void,
        size_of::<i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fe8e(
    __alloc: *mut allocator_const_i8_ptr,
    __first: *mut *const i8,
    __last: *mut *const i8,
    __result: *mut *const i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c(__result) as *mut rt::c_void,
        __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c(__first) as *const rt::c_void,
        size_of::<*const i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5e3d(
    __alloc: *mut allocator_const_HeapObjectHeader_ptr,
    __first: *mut *const HeapObjectHeader,
    __last: *mut *const HeapObjectHeader,
    __result: *mut *const HeapObjectHeader,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_fe9fd(__result) as *mut rt::c_void,
        __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_fe9fd(__first) as *const rt::c_void,
        size_of::<*const HeapObjectHeader>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_612c(
    __alloc: *mut allocator_const_CpuProfileNode_ptr,
    __first: *mut *const CpuProfileNode,
    __last: *mut *const CpuProfileNode,
    __result: *mut *const CpuProfileNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_CpuProfileNode_ptr(__result) as *mut rt::c_void,
        __to_address_const_CpuProfileNode_ptr(__first) as *const rt::c_void,
        size_of::<*const CpuProfileNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9ab3(
    __alloc: *mut allocator_5010,
    __first: *mut *const TemplateHashMapEntry_d008,
    __last: *mut *const TemplateHashMapEntry_d008,
    __result: *mut *const TemplateHashMapEntry_d008,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_58d2(__result) as *mut rt::c_void,
        __to_address_58d2(__first) as *const rt::c_void,
        size_of::<*const TemplateHashMapEntry_d008>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e9b4(
    __alloc: *mut allocator_const_ProfileNode_ptr,
    __first: *mut *const ProfileNode,
    __last: *mut *const ProfileNode,
    __result: *mut *const ProfileNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_ProfileNode_ptr(__result) as *mut rt::c_void,
        __to_address_const_ProfileNode_ptr(__first) as *const rt::c_void,
        size_of::<*const ProfileNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6471(
    __alloc: *mut allocator_const_NodeBase_ptr,
    __first: *mut *const NodeBase,
    __last: *mut *const NodeBase,
    __result: *mut *const NodeBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_NodeBase_ptr(__result) as *mut rt::c_void,
        __to_address_const_NodeBase_ptr(__first) as *const rt::c_void,
        size_of::<*const NodeBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_31a0(
    __alloc: *mut allocator_const_VirtualObject_ptr,
    __first: *mut *const VirtualObject,
    __last: *mut *const VirtualObject,
    __result: *mut *const VirtualObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_VirtualObject_ptr(__result) as *mut rt::c_void,
        __to_address_const_VirtualObject_ptr(__first) as *const rt::c_void,
        size_of::<*const VirtualObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a005(
    __alloc: *mut allocator_ObjectStatsEntry,
    __first: *mut HeapStatistics_ObjectStatsEntry,
    __last: *mut HeapStatistics_ObjectStatsEntry,
    __result: *mut HeapStatistics_ObjectStatsEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectStatsEntry(__result) as *mut rt::c_void,
        __to_address_ObjectStatsEntry(__first) as *const rt::c_void,
        size_of::<HeapStatistics_ObjectStatsEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7627(
    __alloc: *mut allocator_PageStatistics,
    __first: *mut HeapStatistics_PageStatistics,
    __last: *mut HeapStatistics_PageStatistics,
    mut __result: *mut HeapStatistics_PageStatistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4f79);
        __make_exception_guard_5781(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_906b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PageStatistics::construct_PageStatistics_PageStatistics_0(
                *__alloc,
                __to_address_PageStatistics(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4f79::__complete(&raw mut guard);
        __allocator_destroy_2346(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d750(
    __alloc: *mut allocator_SpaceStatistics,
    __first: *mut HeapStatistics_SpaceStatistics,
    __last: *mut HeapStatistics_SpaceStatistics,
    mut __result: *mut HeapStatistics_SpaceStatistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_cafe);
        __make_exception_guard_9040(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5547::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SpaceStatistics::construct_SpaceStatistics_2216(
                *__alloc,
                __to_address_SpaceStatistics(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_cafe::__complete(&raw mut guard);
        __allocator_destroy_8e49(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_15cb(
    __alloc: *mut allocator_SweptPageState,
    __first: *mut SweepingState_SweptPageState,
    __last: *mut SweepingState_SweptPageState,
    mut __result: *mut SweepingState_SweptPageState,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e8ac);
        __make_exception_guard_d0b1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1254::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SweptPageState::construct_SweptPageState_SweptPageState_0(
                *__alloc,
                __to_address_SweptPageState(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e8ac::__complete(&raw mut guard);
        __allocator_destroy_5752(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5771(
    __alloc: *mut allocator_BasePage_ptr,
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BasePage_ptr(__result) as *mut rt::c_void,
        __to_address_BasePage_ptr(__first) as *const rt::c_void,
        size_of::<*mut BasePage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_55a6(
    __alloc: *mut allocator_1ee2,
    __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
    mut __result: *mut BasicPersistent_MicrotaskQueue_1c92,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fe4a);
        __make_exception_guard_917f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_62fe::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_b8eb::construct_15fd(*__alloc, __to_address_9a5c(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fe4a::__complete(&raw mut guard);
        __allocator_destroy_4a14(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Block_Block_ptr(
    __alloc: *mut allocator_Block,
    __first: *mut FreeList_Block,
    __last: *mut FreeList_Block,
    __result: *mut FreeList_Block,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Block_Block_ptr_141_69692(__result) as *mut rt::c_void,
        __Cr___to_address_Block_Block_ptr_141_69692(__first) as *const rt::c_void,
        size_of::<FreeList_Block>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e8d6(
    __alloc: *mut allocator_HeapBase_ptr,
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __result: *mut *mut HeapBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapBase_ptr(__result) as *mut rt::c_void,
        __to_address_HeapBase_ptr(__first) as *const rt::c_void,
        size_of::<*mut HeapBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a37e(
    __alloc: *mut allocator_MoveListener_ptr,
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __result: *mut *mut MoveListener,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MoveListener_ptr(__result) as *mut rt::c_void,
        __to_address_MoveListener_ptr(__first) as *const rt::c_void,
        size_of::<*mut MoveListener>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6ddd(
    __alloc: *mut __Cr_allocator_NormalPage_ptr_d561b,
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __result: *mut *mut NormalPage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_896d2(__result) as *mut rt::c_void,
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_896d2(__first) as *const rt::c_void,
        size_of::<*mut NormalPage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8ad3(
    __alloc: *mut allocator_NormalPageSpace_ptr,
    __first: *mut *mut NormalPageSpace,
    __last: *mut *mut NormalPageSpace,
    __result: *mut *mut NormalPageSpace,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NormalPageSpace_ptr(__result) as *mut rt::c_void,
        __to_address_NormalPageSpace_ptr(__first) as *const rt::c_void,
        size_of::<*mut NormalPageSpace>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8447(
    __alloc: *mut allocator_PageMemoryRegion_ptr,
    __first: *mut *mut PageMemoryRegion,
    __last: *mut *mut PageMemoryRegion,
    __result: *mut *mut PageMemoryRegion,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PageMemoryRegion_ptr(__result) as *mut rt::c_void,
        __to_address_PageMemoryRegion_ptr(__first) as *const rt::c_void,
        size_of::<*mut PageMemoryRegion>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5f8f(
    __alloc: *mut allocator_PreFinalizer,
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
    __result: *mut PreFinalizer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PreFinalizer(__result) as *mut rt::c_void,
        __to_address_PreFinalizer(__first) as *const rt::c_void,
        size_of::<PreFinalizer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_47d1(
    __alloc: *mut allocator_AllocationObserver_ptr,
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __result: *mut *mut StatsCollector_AllocationObserver,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AllocationObserver_ptr(__result) as *mut rt::c_void,
        __to_address_AllocationObserver_ptr(__first) as *const rt::c_void,
        size_of::<*mut StatsCollector_AllocationObserver>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6af2(
    __alloc: *mut allocator_ab11,
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __result: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_0892(__result) as *mut rt::c_void,
        __to_address_0892(__first) as *const rt::c_void,
        size_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_f64_f64_ptr(
    __alloc: *mut allocator_f64,
    __first: *mut f64,
    __last: *mut f64,
    __result: *mut f64,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f64(__result) as *mut rt::c_void,
        __to_address_f64(__first) as *const rt::c_void,
        size_of::<f64>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_f32_f32_ptr(
    __alloc: *mut allocator_f32,
    __first: *mut f32,
    __last: *mut f32,
    __result: *mut f32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f32(__result) as *mut rt::c_void,
        __to_address_f32(__first) as *const rt::c_void,
        size_of::<f32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Local_Local_ptr(
    __alloc: *mut allocator_Local,
    __first: *mut Worklist_Tagged_HeapObject_64_Local,
    __last: *mut Worklist_Tagged_HeapObject_64_Local,
    mut __result: *mut Worklist_Tagged_HeapObject_64_Local,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c7ba);
        __make_exception_guard_6ff0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Local::construct_Local_Local_0(*__alloc, __to_address_Local(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c7ba::__complete(&raw mut guard);
        __allocator_destroy_allocator_Local_137a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Locale_Locale_ptr(
    __alloc: *mut allocator_Locale,
    __first: *mut Locale,
    __last: *mut Locale,
    mut __result: *mut Locale,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9e1a);
        __make_exception_guard_77a0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Locale::construct_Locale_Locale_0(*__alloc, __to_address_Locale(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9e1a::__complete(&raw mut guard);
        __allocator_destroy_allocator_Locale_2c25(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8e02(
    __alloc: *mut allocator_UnicodeString,
    __first: *mut UnicodeString,
    __last: *mut UnicodeString,
    mut __result: *mut UnicodeString,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c95c);
        __make_exception_guard_8e83(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e735::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_UnicodeString::construct_UnicodeString_UnicodeString_0(
                *__alloc,
                __to_address_UnicodeString(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c95c::__complete(&raw mut guard);
        __allocator_destroy_eb28(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_i32_i32_ptr(
    __alloc: *mut allocator_i32,
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_i32(__result) as *mut rt::c_void,
        __to_address_i32(__first) as *const rt::c_void,
        size_of::<i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_isize_isize_ptr(
    __alloc: *mut allocator_isize,
    __first: *mut isize,
    __last: *mut isize,
    __result: *mut isize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_isize(__result) as *mut rt::c_void,
        __to_address_isize(__first) as *const rt::c_void,
        size_of::<isize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_87f4(
    __alloc: *mut allocator___state_i8,
    __first: *mut __state_i8,
    __last: *mut __state_i8,
    mut __result: *mut __state_i8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fdfd);
        __make_exception_guard_4112(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_3032::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator___state_i8::construct___state_i8___state_i8_0(
                *__alloc,
                __to_address___state_i8(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fdfd::__complete(&raw mut guard);
        __allocator_destroy_b9b0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_473a(
    __alloc: *mut allocator_csub_match,
    __first: *mut csub_match,
    __last: *mut csub_match,
    mut __result: *mut csub_match,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_35df);
        __make_exception_guard_9994(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9ea0::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_csub_match::construct_csub_match_csub_match_0(
                *__alloc,
                __to_address_csub_match(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_35df::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_465d(
    __alloc: *mut allocator_pair_i8_i8,
    __first: *mut pair_i8_i8,
    __last: *mut pair_i8_i8,
    __result: *mut pair_i8_i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_i8_i8(__result) as *mut rt::c_void,
        __to_address_pair_i8_i8(__first) as *const rt::c_void,
        size_of::<pair_i8_i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c17(
    __alloc: *mut allocator_pair_const_i8_ptr_i32,
    __first: *mut pair_const_i8_ptr_i32,
    __last: *mut pair_const_i8_ptr_i32,
    __result: *mut pair_const_i8_ptr_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_const_i8_ptr_i32(__result) as *mut rt::c_void,
        __to_address_pair_const_i8_ptr_i32(__first) as *const rt::c_void,
        size_of::<pair_const_i8_ptr_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1142(
    __alloc: *mut allocator_1e21,
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __last: *mut pair_const_void_ptr_const_void_ptr,
    __result: *mut pair_const_void_ptr_const_void_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f35d(__result) as *mut rt::c_void,
        __to_address_f35d(__first) as *const rt::c_void,
        size_of::<pair_const_void_ptr_const_void_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7a33(
    __alloc: *mut allocator_pair_i32_i32,
    __first: *mut pair_i32_i32,
    __last: *mut pair_i32_i32,
    __result: *mut pair_i32_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_i32_i32(__result) as *mut rt::c_void,
        __to_address_pair_i32_i32(__first) as *const rt::c_void,
        size_of::<pair_i32_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_36ef(
    __alloc: *mut allocator_pair_i32_usize,
    __first: *mut pair_i32_usize,
    __last: *mut pair_i32_usize,
    __result: *mut pair_i32_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_i32_usize(__result) as *mut rt::c_void,
        __to_address_pair_i32_usize(__first) as *const rt::c_void,
        size_of::<pair_i32_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_92ae(
    __alloc: *mut allocator_pair_i32_Label_ptr,
    __first: *mut pair_i32_Label_ptr,
    __last: *mut pair_i32_Label_ptr,
    __result: *mut pair_i32_Label_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_i32_Label_ptr(__result) as *mut rt::c_void,
        __to_address_pair_i32_Label_ptr(__first) as *const rt::c_void,
        size_of::<pair_i32_Label_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5ba0(
    __alloc: *mut allocator_pair_i32_ValueNode_ptr,
    __first: *mut pair_i32_ValueNode_ptr,
    __last: *mut pair_i32_ValueNode_ptr,
    __result: *mut pair_i32_ValueNode_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_i32_ValueNode_ptr(__result) as *mut rt::c_void,
        __to_address_pair_i32_ValueNode_ptr(__first) as *const rt::c_void,
        size_of::<pair_i32_ValueNode_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_df02(
    __alloc: *mut allocator_pair_i32_String16,
    __first: *mut pair_i32_String16,
    __last: *mut pair_i32_String16,
    mut __result: *mut pair_i32_String16,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c162);
        __make_exception_guard_307d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d753::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_pair_i32_String16::construct_c538(
                *__alloc,
                __to_address_pair_i32_String16(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c162::__complete(&raw mut guard);
        __allocator_destroy_6a66(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b0c2(
    __alloc: *mut allocator_c62f,
    __first: *mut pair_9527,
    __last: *mut pair_9527,
    __result: *mut pair_9527,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_226a(__result) as *mut rt::c_void,
        __to_address_226a(__first) as *const rt::c_void,
        size_of::<pair_9527>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3446(
    __alloc: *mut allocator_f648,
    __first: *mut pair_shared_ptr_NativeModule_bool,
    __last: *mut pair_shared_ptr_NativeModule_bool,
    __result: *mut pair_shared_ptr_NativeModule_bool,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_5240(__result) as *mut rt::c_void,
        __to_address_5240(__first) as *const rt::c_void,
        size_of::<pair_shared_ptr_NativeModule_bool>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8121(
    __alloc: *mut allocator_pair_span_const_u8_span_const_u8,
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: *mut pair_span_const_u8_span_const_u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_span_const_u8_span_const_u8(__result) as *mut rt::c_void,
        __to_address_pair_span_const_u8_span_const_u8(__first) as *const rt::c_void,
        size_of::<pair_span_const_u8_span_const_u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7625(
    __alloc: *mut allocator_93ac,
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7d77(__result) as *mut rt::c_void,
        __to_address_7d77(__first) as *const rt::c_void,
        size_of::<pair_span_const_u8_f2cd>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_56c9(
    __alloc: *mut allocator_pair_string_f64,
    __first: *mut pair_string_f64,
    __last: *mut pair_string_f64,
    __result: *mut pair_string_f64,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_f64(__result) as *mut rt::c_void,
        __to_address_pair_string_f64(__first) as *const rt::c_void,
        size_of::<pair_string_f64>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ba79(
    __alloc: *mut allocator_pair_string_string,
    __first: *mut pair_string_string,
    __last: *mut pair_string_string,
    __result: *mut pair_string_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_string(__result) as *mut rt::c_void,
        __to_address_pair_string_string(__first) as *const rt::c_void,
        size_of::<pair_string_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f155(
    __alloc: *mut allocator_pair_u32_u8,
    __first: *mut pair_u32_u8,
    __last: *mut pair_u32_u8,
    __result: *mut pair_u32_u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_u32_u8(__result) as *mut rt::c_void,
        __to_address_pair_u32_u8(__first) as *const rt::c_void,
        size_of::<pair_u32_u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e8a4(
    __alloc: *mut allocator_pair_u32_u32,
    __first: *mut pair_u32_u32,
    __last: *mut pair_u32_u32,
    __result: *mut pair_u32_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_u32_u32(__result) as *mut rt::c_void,
        __to_address_pair_u32_u32(__first) as *const rt::c_void,
        size_of::<pair_u32_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc64(
    __alloc: *mut allocator_pair_u32_CallTargetVector,
    __first: *mut pair_u32_CallTargetVector,
    __last: *mut pair_u32_CallTargetVector,
    mut __result: *mut pair_u32_CallTargetVector,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_55dc);
        __make_exception_guard_da63(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fb8e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_df62::construct_0a38(*__alloc, __to_address_pair_u32_CallTargetVector(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_55dc::__complete(&raw mut guard);
        __allocator_destroy_ae90(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7101(
    __alloc: *mut __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90,
    __first: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __last: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __result: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_7672b(__result)
            as *mut rt::c_void,
        __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_7672b(__first)
            as *const rt::c_void,
        size_of::<__Cr_pair_u32_UnresolvedForwardRef_55b09>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_babf(
    __alloc: *mut __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6,
    __first: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
    __last: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
    __result: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_e6d65(__result)
            as *mut rt::c_void,
        __Cr___to_address_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr_141_e6d65(__first)
            as *const rt::c_void,
        size_of::<__Cr_pair_u32_UnresolvedForwardRef_a616e>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a8c1(
    __alloc: *mut allocator_pair_u32_WellKnownImport,
    __first: *mut pair_u32_WellKnownImport,
    __last: *mut pair_u32_WellKnownImport,
    __result: *mut pair_u32_WellKnownImport,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_u32_WellKnownImport(__result) as *mut rt::c_void,
        __to_address_pair_u32_WellKnownImport(__first) as *const rt::c_void,
        size_of::<pair_u32_WellKnownImport>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fa2a(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_ae888,
    __first: *mut __Cr_pair_fn_void_ptr_0232b,
    __last: *mut __Cr_pair_fn_void_ptr_0232b,
    __result: *mut __Cr_pair_fn_void_ptr_0232b,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd(__result) as *mut rt::c_void,
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd(__first) as *const rt::c_void,
        size_of::<__Cr_pair_fn_void_ptr_0232b>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_87aa(
    __alloc: *mut allocator_pair_usize_const_i8_ptr,
    __first: *mut pair_usize_const_i8_ptr,
    __last: *mut pair_usize_const_i8_ptr,
    __result: *mut pair_usize_const_i8_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_usize_const_i8_ptr(__result) as *mut rt::c_void,
        __to_address_pair_usize_const_i8_ptr(__first) as *const rt::c_void,
        size_of::<pair_usize_const_i8_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f3f3(
    __alloc: *mut allocator_pair_usize_u32,
    __first: *mut pair_usize_u32,
    __last: *mut pair_usize_u32,
    __result: *mut pair_usize_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_usize_u32(__result) as *mut rt::c_void,
        __to_address_pair_usize_u32(__first) as *const rt::c_void,
        size_of::<pair_usize_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_684d(
    __alloc: *mut allocator_pair_usize_usize,
    __first: *mut pair_usize_usize,
    __last: *mut pair_usize_usize,
    __result: *mut pair_usize_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_usize_usize(__result) as *mut rt::c_void,
        __to_address_pair_usize_usize(__first) as *const rt::c_void,
        size_of::<pair_usize_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_61b3(
    __alloc: *mut allocator_pair_usize_NormalPage_ptr,
    __first: *mut pair_usize_NormalPage_ptr,
    __last: *mut pair_usize_NormalPage_ptr,
    __result: *mut pair_usize_NormalPage_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_usize_NormalPage_ptr(__result) as *mut rt::c_void,
        __to_address_pair_usize_NormalPage_ptr(__first) as *const rt::c_void,
        size_of::<pair_usize_NormalPage_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d770(
    __alloc: *mut allocator_pair_Global_Context_const_i8_ptr,
    __first: *mut pair_Global_Context_const_i8_ptr,
    __last: *mut pair_Global_Context_const_i8_ptr,
    mut __result: *mut pair_Global_Context_const_i8_ptr,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f608);
        __make_exception_guard_de8a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0d1d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_19f4::construct_d72a(
                *__alloc,
                __to_address_pair_Global_Context_const_i8_ptr(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f608::__complete(&raw mut guard);
        __allocator_destroy_1c11(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_aa0f(
    __alloc: *mut allocator_pair_JSDispatchHandle_u16,
    __first: *mut pair_JSDispatchHandle_u16,
    __last: *mut pair_JSDispatchHandle_u16,
    __result: *mut pair_JSDispatchHandle_u16,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_JSDispatchHandle_u16(__result) as *mut rt::c_void,
        __to_address_pair_JSDispatchHandle_u16(__first) as *const rt::c_void,
        size_of::<pair_JSDispatchHandle_u16>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_75c9(
    __alloc: *mut allocator_a281,
    __first: *mut pair_Node_ptr_PendingPhantomCallback,
    __last: *mut pair_Node_ptr_PendingPhantomCallback,
    __result: *mut pair_Node_ptr_PendingPhantomCallback,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_eb68(__result) as *mut rt::c_void,
        __to_address_eb68(__first) as *const rt::c_void,
        size_of::<pair_Node_ptr_PendingPhantomCallback>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8bc3(
    __alloc: *mut allocator_3b7b,
    __first: *mut pair_41d9,
    __last: *mut pair_41d9,
    __result: *mut pair_41d9,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_2b23(__result) as *mut rt::c_void,
        __to_address_2b23(__first) as *const rt::c_void,
        size_of::<pair_41d9>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2976(
    __alloc: *mut allocator_pair_Handle_Object_Handle_Object,
    __first: *mut pair_Handle_Object_Handle_Object,
    __last: *mut pair_Handle_Object_Handle_Object,
    __result: *mut pair_Handle_Object_Handle_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_Handle_Object_Handle_Object(__result) as *mut rt::c_void,
        __to_address_pair_Handle_Object_Handle_Object(__first) as *const rt::c_void,
        size_of::<pair_Handle_Object_Handle_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_53b1(
    __alloc: *mut allocator_70da,
    __first: *mut pair_a11d,
    __last: *mut pair_a11d,
    __result: *mut pair_a11d,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_5a2a(__result) as *mut rt::c_void,
        __to_address_5a2a(__first) as *const rt::c_void,
        size_of::<pair_a11d>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_54af(
    __alloc: *mut allocator_49d4,
    __first: *mut pair_Handle_String__Handle_Object,
    __last: *mut pair_Handle_String__Handle_Object,
    __result: *mut pair_Handle_String__Handle_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_03e4(__result) as *mut rt::c_void,
        __to_address_03e4(__first) as *const rt::c_void,
        size_of::<pair_Handle_String__Handle_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b0fa(
    __alloc: *mut allocator_e81d,
    __first: *mut pair_Literal_ptr_f5fa,
    __last: *mut pair_Literal_ptr_f5fa,
    __result: *mut pair_Literal_ptr_f5fa,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_bb9e(__result) as *mut rt::c_void,
        __to_address_bb9e(__first) as *const rt::c_void,
        size_of::<pair_Literal_ptr_f5fa>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1695_allocator_fdf7_ref(
    __alloc: *mut allocator_fdf7,
    __first: *mut pair_Literal_ptr_7e99,
    __last: *mut pair_Literal_ptr_7e99,
    __result: *mut pair_Literal_ptr_7e99,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_dca7(__result) as *mut rt::c_void,
        __to_address_dca7(__first) as *const rt::c_void,
        size_of::<pair_Literal_ptr_7e99>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_903e(
    __alloc: *mut allocator_9892,
    __first: *mut pair_ParallelWorkItem_MutablePage_ptr,
    __last: *mut pair_ParallelWorkItem_MutablePage_ptr,
    __result: *mut pair_ParallelWorkItem_MutablePage_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_5f7c(__result) as *mut rt::c_void,
        __to_address_5f7c(__first) as *const rt::c_void,
        size_of::<pair_ParallelWorkItem_MutablePage_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0ca3(
    __alloc: *mut allocator_pair_Variable_ptr_Variable_ptr,
    __first: *mut pair_Variable_ptr_Variable_ptr,
    __last: *mut pair_Variable_ptr_Variable_ptr,
    __result: *mut pair_Variable_ptr_Variable_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_Variable_ptr_Variable_ptr(__result) as *mut rt::c_void,
        __to_address_pair_Variable_ptr_Variable_ptr(__first) as *const rt::c_void,
        size_of::<pair_Variable_ptr_Variable_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2467(
    __alloc: *mut allocator_pair_VariableProxy_ptr_i32,
    __first: *mut pair_VariableProxy_ptr_i32,
    __last: *mut pair_VariableProxy_ptr_i32,
    __result: *mut pair_VariableProxy_ptr_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_VariableProxy_ptr_i32(__result) as *mut rt::c_void,
        __to_address_pair_VariableProxy_ptr_i32(__first) as *const rt::c_void,
        size_of::<pair_VariableProxy_ptr_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ad76(
    __alloc: *mut allocator_772a,
    __first: *mut pair_String16_5977,
    __last: *mut pair_String16_5977,
    mut __result: *mut pair_String16_5977,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1b82);
        __make_exception_guard_ce49(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_70a9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_1d0a::construct_8bf6(*__alloc, __to_address_3615(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1b82::__complete(&raw mut guard);
        __allocator_destroy_35bf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_348d(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_c5b6e,
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __result: *mut __Cr_pair_fn_void_ptr_b2c61,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(__result) as *mut rt::c_void,
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(__first) as *const rt::c_void,
        size_of::<__Cr_pair_fn_void_ptr_b2c61>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_00de(
    __alloc: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut __Cr_pair_fn_void_ptr_77475,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__result) as *mut rt::c_void,
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__first) as *const rt::c_void,
        size_of::<__Cr_pair_fn_void_ptr_77475>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5984(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
    __first: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __last: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __result: *mut __Cr_shared_ptr_BackingStore_e6e27,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_BackingStore_e6e27>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef22(
    __alloc: *mut allocator_shared_ptr_Global_Value,
    __first: *mut shared_ptr_Global_Value,
    __last: *mut shared_ptr_Global_Value,
    __result: *mut shared_ptr_Global_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_Global_Value(__result) as *mut rt::c_void,
        __to_address_shared_ptr_Global_Value(__first) as *const rt::c_void,
        size_of::<shared_ptr_Global_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c0c(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_47487,
    __first: *mut __Cr_shared_ptr_BackingStore_908c5,
    __last: *mut __Cr_shared_ptr_BackingStore_908c5,
    __result: *mut __Cr_shared_ptr_BackingStore_908c5,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_BackingStore_908c5>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ba53(
    __alloc: *mut allocator_shared_ptr_NativeModule,
    __first: *mut shared_ptr_NativeModule,
    __last: *mut shared_ptr_NativeModule,
    __result: *mut shared_ptr_NativeModule,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_NativeModule(__result) as *mut rt::c_void,
        __to_address_shared_ptr_NativeModule(__first) as *const rt::c_void,
        size_of::<shared_ptr_NativeModule>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b292(
    __alloc: *mut allocator_shared_ptr_SectionBuffer,
    __first: *mut shared_ptr_SectionBuffer,
    __last: *mut shared_ptr_SectionBuffer,
    __result: *mut shared_ptr_SectionBuffer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_SectionBuffer(__result) as *mut rt::c_void,
        __to_address_shared_ptr_SectionBuffer(__first) as *const rt::c_void,
        size_of::<shared_ptr_SectionBuffer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2b6a(
    __alloc: *mut allocator_shared_ptr_AsyncStackTrace,
    __first: *mut shared_ptr_AsyncStackTrace,
    __last: *mut shared_ptr_AsyncStackTrace,
    __result: *mut shared_ptr_AsyncStackTrace,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_AsyncStackTrace(__result) as *mut rt::c_void,
        __to_address_shared_ptr_AsyncStackTrace(__first) as *const rt::c_void,
        size_of::<shared_ptr_AsyncStackTrace>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9e9e(
    __alloc: *mut allocator_shared_ptr_V8DebuggerScript,
    __first: *mut shared_ptr_V8DebuggerScript,
    __last: *mut shared_ptr_V8DebuggerScript,
    __result: *mut shared_ptr_V8DebuggerScript,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_V8DebuggerScript(__result) as *mut rt::c_void,
        __to_address_shared_ptr_V8DebuggerScript(__first) as *const rt::c_void,
        size_of::<shared_ptr_V8DebuggerScript>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_700f(
    __alloc: *mut allocator_span_const_i8,
    __first: *mut span_const_i8,
    __last: *mut span_const_i8,
    __result: *mut span_const_i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_span_const_i8(__result) as *mut rt::c_void,
        __to_address_span_const_i8(__first) as *const rt::c_void,
        size_of::<span_const_i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1883(
    __alloc: *mut allocator_ssub_match,
    __first: *mut ssub_match,
    __last: *mut ssub_match,
    mut __result: *mut ssub_match,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_59f0);
        __make_exception_guard_e9ca(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2fbb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ssub_match::construct_ssub_match_ssub_match_0(
                *__alloc,
                __to_address_ssub_match(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_59f0::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_string_string_ptr(
    __alloc: *mut allocator_string,
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_string(__result) as *mut rt::c_void,
        __to_address_string(__first) as *const rt::c_void,
        size_of::<string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_603c(
    __alloc: *mut allocator_string_view,
    __first: *mut string_view,
    __last: *mut string_view,
    __result: *mut string_view,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_string_view(__result) as *mut rt::c_void,
        __to_address_string_view(__first) as *const rt::c_void,
        size_of::<string_view>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_320a(
    __alloc: *mut allocator_tuple_u32_u32_u32,
    __first: *mut tuple_u32_u32_u32,
    __last: *mut tuple_u32_u32_u32,
    __result: *mut tuple_u32_u32_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_u32_u32_u32(__result) as *mut rt::c_void,
        __to_address_tuple_u32_u32_u32(__first) as *const rt::c_void,
        size_of::<tuple_u32_u32_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c6dd(
    __alloc: *mut allocator_tuple_Flag_ptr_Flag_ptr,
    __first: *mut tuple_Flag_ptr_Flag_ptr,
    __last: *mut tuple_Flag_ptr_Flag_ptr,
    __result: *mut tuple_Flag_ptr_Flag_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_Flag_ptr_Flag_ptr(__result) as *mut rt::c_void,
        __to_address_tuple_Flag_ptr_Flag_ptr(__first) as *const rt::c_void,
        size_of::<tuple_Flag_ptr_Flag_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e2ff(
    __alloc: *mut allocator_7958,
    __first: *mut tuple_Tagged_HeapObject_SlotType_usize,
    __last: *mut tuple_Tagged_HeapObject_SlotType_usize,
    __result: *mut tuple_Tagged_HeapObject_SlotType_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_d19d(__result) as *mut rt::c_void,
        __to_address_d19d(__first) as *const rt::c_void,
        size_of::<tuple_Tagged_HeapObject_SlotType_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_34b4(
    __alloc: *mut allocator_unique_ptr_i8_array,
    __first: *mut unique_ptr_i8_array,
    __last: *mut unique_ptr_i8_array,
    __result: *mut unique_ptr_i8_array,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_i8_array(__result) as *mut rt::c_void,
        __to_address_unique_ptr_i8_array(__first) as *const rt::c_void,
        size_of::<unique_ptr_i8_array>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b8c1(
    __alloc: *mut allocator_unique_ptr_BaseSpace,
    __first: *mut unique_ptr_BaseSpace,
    __last: *mut unique_ptr_BaseSpace,
    __result: *mut unique_ptr_BaseSpace,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_BaseSpace(__result) as *mut rt::c_void,
        __to_address_unique_ptr_BaseSpace(__first) as *const rt::c_void,
        size_of::<unique_ptr_BaseSpace>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b07a(
    __alloc: *mut allocator_8015,
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __result: *mut unique_ptr_array_PersistentNode_256,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_0238(__result) as *mut rt::c_void,
        __to_address_0238(__first) as *const rt::c_void,
        size_of::<unique_ptr_array_PersistentNode_256>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_44e8(
    __alloc: *mut allocator_unique_ptr_Node,
    __first: *mut unique_ptr_Node,
    __last: *mut unique_ptr_Node,
    __result: *mut unique_ptr_Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Node(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Node(__first) as *const rt::c_void,
        size_of::<unique_ptr_Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_11a1(
    __alloc: *mut allocator_unique_ptr_Task,
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Task(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Task(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_Task_abff1>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0938(
    __alloc: *mut allocator_unique_ptr_ParallelItem,
    __first: *mut unique_ptr_ParallelItem,
    __last: *mut unique_ptr_ParallelItem,
    __result: *mut unique_ptr_ParallelItem,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ParallelItem(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ParallelItem(__first) as *const rt::c_void,
        size_of::<unique_ptr_ParallelItem>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_46bc(
    __alloc: *mut allocator_unique_ptr_TaskState,
    __first: *mut unique_ptr_TaskState,
    __last: *mut unique_ptr_TaskState,
    __result: *mut unique_ptr_TaskState,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_TaskState(__result) as *mut rt::c_void,
        __to_address_unique_ptr_TaskState(__first) as *const rt::c_void,
        size_of::<unique_ptr_TaskState>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dfa1(
    __alloc: *mut allocator_unique_ptr_CpuProfile,
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __result: *mut unique_ptr_CpuProfile,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CpuProfile(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CpuProfile(__first) as *const rt::c_void,
        size_of::<unique_ptr_CpuProfile>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7413(
    __alloc: *mut allocator_unique_ptr_Evacuator,
    __first: *mut unique_ptr_Evacuator,
    __last: *mut unique_ptr_Evacuator,
    __result: *mut unique_ptr_Evacuator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Evacuator(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Evacuator(__first) as *const rt::c_void,
        size_of::<unique_ptr_Evacuator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3f6e(
    __alloc: *mut allocator_unique_ptr_HeapSnapshot,
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __result: *mut unique_ptr_HeapSnapshot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_HeapSnapshot(__result) as *mut rt::c_void,
        __to_address_unique_ptr_HeapSnapshot(__first) as *const rt::c_void,
        size_of::<unique_ptr_HeapSnapshot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2f58(
    __alloc: *mut allocator_unique_ptr_Scavenger,
    __first: *mut unique_ptr_Scavenger,
    __last: *mut unique_ptr_Scavenger,
    __result: *mut unique_ptr_Scavenger,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Scavenger(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Scavenger(__first) as *const rt::c_void,
        size_of::<unique_ptr_Scavenger>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c8c1(
    __alloc: *mut allocator_unique_ptr_BlockVector,
    __first: *mut unique_ptr_BlockVector,
    __last: *mut unique_ptr_BlockVector,
    __result: *mut unique_ptr_BlockVector,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_BlockVector(__result) as *mut rt::c_void,
        __to_address_unique_ptr_BlockVector(__first) as *const rt::c_void,
        size_of::<unique_ptr_BlockVector>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_01b3(
    __alloc: *mut allocator_8103,
    __first: *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut unique_ptr_TurbofanCompilationJob,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_5c79(__result) as *mut rt::c_void,
        __to_address_5c79(__first) as *const rt::c_void,
        size_of::<unique_ptr_TurbofanCompilationJob>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e2c6(
    __alloc: *mut allocator_unique_ptr_UpdatingItem,
    __first: *mut unique_ptr_UpdatingItem,
    __last: *mut unique_ptr_UpdatingItem,
    __result: *mut unique_ptr_UpdatingItem,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_UpdatingItem(__result) as *mut rt::c_void,
        __to_address_unique_ptr_UpdatingItem(__first) as *const rt::c_void,
        size_of::<unique_ptr_UpdatingItem>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1ef5(
    __alloc: *mut allocator_unique_ptr_QueueImpl,
    __first: *mut unique_ptr_QueueImpl,
    __last: *mut unique_ptr_QueueImpl,
    __result: *mut unique_ptr_QueueImpl,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_QueueImpl(__result) as *mut rt::c_void,
        __to_address_unique_ptr_QueueImpl(__first) as *const rt::c_void,
        size_of::<unique_ptr_QueueImpl>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1b91(
    __alloc: *mut allocator_unique_ptr_AsyncCompileJob,
    __first: *mut unique_ptr_AsyncCompileJob,
    __last: *mut unique_ptr_AsyncCompileJob,
    __result: *mut unique_ptr_AsyncCompileJob,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_AsyncCompileJob(__result) as *mut rt::c_void,
        __to_address_unique_ptr_AsyncCompileJob(__first) as *const rt::c_void,
        size_of::<unique_ptr_AsyncCompileJob>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6708(
    __alloc: *mut allocator_2dfd,
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __result: *mut unique_ptr_CompilationEventCallback,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_276a(__result) as *mut rt::c_void,
        __to_address_276a(__first) as *const rt::c_void,
        size_of::<unique_ptr_CompilationEventCallback>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_42d8(
    __alloc: *mut allocator_unique_ptr_StackMemory,
    __first: *mut unique_ptr_StackMemory,
    __last: *mut unique_ptr_StackMemory,
    __result: *mut unique_ptr_StackMemory,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_StackMemory(__result) as *mut rt::c_void,
        __to_address_unique_ptr_StackMemory(__first) as *const rt::c_void,
        size_of::<unique_ptr_StackMemory>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0251(
    __alloc: *mut allocator_unique_ptr_WasmCode,
    __first: *mut unique_ptr_WasmCode,
    __last: *mut unique_ptr_WasmCode,
    __result: *mut unique_ptr_WasmCode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_WasmCode(__result) as *mut rt::c_void,
        __to_address_unique_ptr_WasmCode(__first) as *const rt::c_void,
        size_of::<unique_ptr_WasmCode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c051(
    __alloc: *mut allocator_unique_ptr_WorkerThread,
    __first: *mut unique_ptr_WorkerThread,
    __last: *mut unique_ptr_WorkerThread,
    __result: *mut unique_ptr_WorkerThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_WorkerThread(__result) as *mut rt::c_void,
        __to_address_unique_ptr_WorkerThread(__first) as *const rt::c_void,
        size_of::<unique_ptr_WorkerThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_54b5(
    __alloc: *mut allocator_unique_ptr_TraceBufferChunk,
    __first: *mut unique_ptr_TraceBufferChunk,
    __last: *mut unique_ptr_TraceBufferChunk,
    __result: *mut unique_ptr_TraceBufferChunk,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_TraceBufferChunk(__result) as *mut rt::c_void,
        __to_address_unique_ptr_TraceBufferChunk(__first) as *const rt::c_void,
        size_of::<unique_ptr_TraceBufferChunk>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_08e7(
    __alloc: *mut allocator_unique_ptr_V8DebuggerScript,
    __first: *mut unique_ptr_V8DebuggerScript,
    __last: *mut unique_ptr_V8DebuggerScript,
    __result: *mut unique_ptr_V8DebuggerScript,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_V8DebuggerScript(__result) as *mut rt::c_void,
        __to_address_unique_ptr_V8DebuggerScript(__first) as *const rt::c_void,
        size_of::<unique_ptr_V8DebuggerScript>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0360(
    __alloc: *mut allocator_unique_ptr_Inspectable,
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __result: *mut unique_ptr_Inspectable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Inspectable(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Inspectable(__first) as *const rt::c_void,
        size_of::<unique_ptr_Inspectable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_74c8(
    __alloc: *mut __Cr_allocator_unique_ptr_SearchMatch_33610,
    __first: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    __last: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    __result: *mut __Cr_unique_ptr_SearchMatch_25ae3,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_e40bf(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_e40bf(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_SearchMatch_25ae3>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3915(
    __alloc: *mut allocator_unique_ptr_BreakLocation,
    __first: *mut unique_ptr_BreakLocation,
    __last: *mut unique_ptr_BreakLocation,
    __result: *mut unique_ptr_BreakLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_BreakLocation(__result) as *mut rt::c_void,
        __to_address_unique_ptr_BreakLocation(__first) as *const rt::c_void,
        size_of::<unique_ptr_BreakLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0081(
    __alloc: *mut __Cr_allocator_unique_ptr_CallFrame_5d0d1,
    __first: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    __last: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    __result: *mut __Cr_unique_ptr_CallFrame_bd9ae,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_b84ee(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_b84ee(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_CallFrame_bd9ae>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f12b(
    __alloc: *mut allocator_unique_ptr_DebugSymbols,
    __first: *mut unique_ptr_DebugSymbols,
    __last: *mut unique_ptr_DebugSymbols,
    __result: *mut unique_ptr_DebugSymbols,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_DebugSymbols(__result) as *mut rt::c_void,
        __to_address_unique_ptr_DebugSymbols(__first) as *const rt::c_void,
        size_of::<unique_ptr_DebugSymbols>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e828(
    __alloc: *mut allocator_unique_ptr_Location,
    __first: *mut unique_ptr_Location,
    __last: *mut unique_ptr_Location,
    __result: *mut unique_ptr_Location,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Location(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Location(__first) as *const rt::c_void,
        size_of::<unique_ptr_Location>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c7ec(
    __alloc: *mut allocator_unique_ptr_LocationRange,
    __first: *mut unique_ptr_LocationRange,
    __last: *mut unique_ptr_LocationRange,
    __result: *mut unique_ptr_LocationRange,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_LocationRange(__result) as *mut rt::c_void,
        __to_address_unique_ptr_LocationRange(__first) as *const rt::c_void,
        size_of::<unique_ptr_LocationRange>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_67e7_allocator_unique_ptr_ResolvedBreakpoint_ref(
    __alloc: *mut allocator_unique_ptr_ResolvedBreakpoint,
    __first: *mut unique_ptr_ResolvedBreakpoint,
    __last: *mut unique_ptr_ResolvedBreakpoint,
    __result: *mut unique_ptr_ResolvedBreakpoint,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ResolvedBreakpoint(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ResolvedBreakpoint(__first) as *const rt::c_void,
        size_of::<unique_ptr_ResolvedBreakpoint>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0bdd(
    __alloc: *mut allocator_unique_ptr_Scope,
    __first: *mut unique_ptr_Scope,
    __last: *mut unique_ptr_Scope,
    __result: *mut unique_ptr_Scope,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Scope(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Scope(__first) as *const rt::c_void,
        size_of::<unique_ptr_Scope>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5588(
    __alloc: *mut allocator_unique_ptr_ScriptPosition,
    __first: *mut unique_ptr_ScriptPosition,
    __last: *mut unique_ptr_ScriptPosition,
    __result: *mut unique_ptr_ScriptPosition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ScriptPosition(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ScriptPosition(__first) as *const rt::c_void,
        size_of::<unique_ptr_ScriptPosition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_067e(
    __alloc: *mut __Cr_allocator_unique_ptr_SearchMatch_4d78a,
    __first: *mut __Cr_unique_ptr_SearchMatch_f5056,
    __last: *mut __Cr_unique_ptr_SearchMatch_f5056,
    __result: *mut __Cr_unique_ptr_SearchMatch_f5056,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_c0f43(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr_141_c0f43(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_SearchMatch_f5056>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_59aa(
    __alloc: *mut allocator_3177,
    __first: *mut unique_ptr_CollectGarbageCallback,
    __last: *mut unique_ptr_CollectGarbageCallback,
    __result: *mut unique_ptr_CollectGarbageCallback,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f6ae(__result) as *mut rt::c_void,
        __to_address_f6ae(__first) as *const rt::c_void,
        size_of::<unique_ptr_CollectGarbageCallback>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_82fa(
    __alloc: *mut allocator_1e5e,
    __first: *mut unique_ptr_SamplingHeapProfileNode,
    __last: *mut unique_ptr_SamplingHeapProfileNode,
    __result: *mut unique_ptr_SamplingHeapProfileNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_fa90(__result) as *mut rt::c_void,
        __to_address_fa90(__first) as *const rt::c_void,
        size_of::<unique_ptr_SamplingHeapProfileNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d90c(
    __alloc: *mut allocator_9153,
    __first: *mut unique_ptr_SamplingHeapProfileSample,
    __last: *mut unique_ptr_SamplingHeapProfileSample,
    __result: *mut unique_ptr_SamplingHeapProfileSample,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7a56(__result) as *mut rt::c_void,
        __to_address_7a56(__first) as *const rt::c_void,
        size_of::<unique_ptr_SamplingHeapProfileSample>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4591(
    __alloc: *mut allocator_unique_ptr_CoverageRange,
    __first: *mut unique_ptr_CoverageRange,
    __last: *mut unique_ptr_CoverageRange,
    __result: *mut unique_ptr_CoverageRange,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CoverageRange(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CoverageRange(__first) as *const rt::c_void,
        size_of::<unique_ptr_CoverageRange>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9862(
    __alloc: *mut allocator_unique_ptr_FunctionCoverage,
    __first: *mut unique_ptr_FunctionCoverage,
    __last: *mut unique_ptr_FunctionCoverage,
    __result: *mut unique_ptr_FunctionCoverage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_FunctionCoverage(__result) as *mut rt::c_void,
        __to_address_unique_ptr_FunctionCoverage(__first) as *const rt::c_void,
        size_of::<unique_ptr_FunctionCoverage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a1cc(
    __alloc: *mut allocator_unique_ptr_PositionTickInfo,
    __first: *mut unique_ptr_PositionTickInfo,
    __last: *mut unique_ptr_PositionTickInfo,
    __result: *mut unique_ptr_PositionTickInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_PositionTickInfo(__result) as *mut rt::c_void,
        __to_address_unique_ptr_PositionTickInfo(__first) as *const rt::c_void,
        size_of::<unique_ptr_PositionTickInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_79eb(
    __alloc: *mut allocator_unique_ptr_ProfileNode,
    __first: *mut unique_ptr_ProfileNode,
    __last: *mut unique_ptr_ProfileNode,
    __result: *mut unique_ptr_ProfileNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ProfileNode(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ProfileNode(__first) as *const rt::c_void,
        size_of::<unique_ptr_ProfileNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1f17(
    __alloc: *mut allocator_unique_ptr_ScriptCoverage,
    __first: *mut unique_ptr_ScriptCoverage,
    __last: *mut unique_ptr_ScriptCoverage,
    __result: *mut unique_ptr_ScriptCoverage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ScriptCoverage(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ScriptCoverage(__first) as *const rt::c_void,
        size_of::<unique_ptr_ScriptCoverage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_87c0(
    __alloc: *mut allocator_unique_ptr_CallArgument,
    __first: *mut unique_ptr_CallArgument,
    __last: *mut unique_ptr_CallArgument,
    __result: *mut unique_ptr_CallArgument,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CallArgument(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CallArgument(__first) as *const rt::c_void,
        size_of::<unique_ptr_CallArgument>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_701f(
    __alloc: *mut __Cr_allocator_unique_ptr_CallFrame_f9716,
    __first: *mut __Cr_unique_ptr_CallFrame_2b440,
    __last: *mut __Cr_unique_ptr_CallFrame_2b440,
    __result: *mut __Cr_unique_ptr_CallFrame_2b440,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_960ad(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr_141_960ad(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_CallFrame_2b440>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_57a7(
    __alloc: *mut allocator_unique_ptr_EntryPreview,
    __first: *mut unique_ptr_EntryPreview,
    __last: *mut unique_ptr_EntryPreview,
    __result: *mut unique_ptr_EntryPreview,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_EntryPreview(__result) as *mut rt::c_void,
        __to_address_unique_ptr_EntryPreview(__first) as *const rt::c_void,
        size_of::<unique_ptr_EntryPreview>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7678(
    __alloc: *mut allocator_c117,
    __first: *mut unique_ptr_InternalPropertyDescriptor,
    __last: *mut unique_ptr_InternalPropertyDescriptor,
    __result: *mut unique_ptr_InternalPropertyDescriptor,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_fb25(__result) as *mut rt::c_void,
        __to_address_fb25(__first) as *const rt::c_void,
        size_of::<unique_ptr_InternalPropertyDescriptor>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fccd(
    __alloc: *mut allocator_f636,
    __first: *mut unique_ptr_PrivatePropertyDescriptor,
    __last: *mut unique_ptr_PrivatePropertyDescriptor,
    __result: *mut unique_ptr_PrivatePropertyDescriptor,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_9e61(__result) as *mut rt::c_void,
        __to_address_9e61(__first) as *const rt::c_void,
        size_of::<unique_ptr_PrivatePropertyDescriptor>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e306(
    __alloc: *mut allocator_unique_ptr_PropertyDescriptor,
    __first: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __last: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __result: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_PropertyDescriptor(__result) as *mut rt::c_void,
        __to_address_unique_ptr_PropertyDescriptor(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_PropertyDescriptor_dfb65>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d3c8(
    __alloc: *mut allocator_unique_ptr_PropertyPreview,
    __first: *mut unique_ptr_PropertyPreview,
    __last: *mut unique_ptr_PropertyPreview,
    __result: *mut unique_ptr_PropertyPreview,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_PropertyPreview(__result) as *mut rt::c_void,
        __to_address_unique_ptr_PropertyPreview(__first) as *const rt::c_void,
        size_of::<unique_ptr_PropertyPreview>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4ef4(
    __alloc: *mut allocator_unique_ptr_RemoteObject,
    __first: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    __last: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    __result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_RemoteObject(__result) as *mut rt::c_void,
        __to_address_unique_ptr_RemoteObject(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_RemoteObject_46b3c>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef9b(
    __alloc: *mut __Cr_allocator_unique_ptr_Domain_955a0,
    __first: *mut __Cr_unique_ptr_Domain_c2cac,
    __last: *mut __Cr_unique_ptr_Domain_c2cac,
    __result: *mut __Cr_unique_ptr_Domain_c2cac,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_c6f73(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_c6f73(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_Domain_c2cac>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1295(
    __alloc: *mut __Cr_allocator_unique_ptr_Domain_d0fea,
    __first: *mut __Cr_unique_ptr_Domain_886c1,
    __last: *mut __Cr_unique_ptr_Domain_886c1,
    __result: *mut __Cr_unique_ptr_Domain_886c1,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_a599b(__result) as *mut rt::c_void,
        __Cr___to_address_unique_ptr_Domain_unique_ptr_Domain_ptr_141_a599b(__first) as *const rt::c_void,
        size_of::<__Cr_unique_ptr_Domain_886c1>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c7c2(
    __alloc: *mut allocator_unique_ptr_Value,
    __first: *mut unique_ptr_Value,
    __last: *mut unique_ptr_Value,
    __result: *mut unique_ptr_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Value(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Value(__first) as *const rt::c_void,
        size_of::<unique_ptr_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3c3(
    __alloc: *mut allocator_5d48,
    __first: *mut unordered_map_9342,
    __last: *mut unordered_map_9342,
    mut __result: *mut unordered_map_9342,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7b08);
        __make_exception_guard_b29c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7606::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_07ac::construct_3a20(*__alloc, __to_address_33dd(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7b08::__complete(&raw mut guard);
        __allocator_destroy_c086(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9c12(
    __alloc: *mut allocator_d52f,
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f272(__result) as *mut rt::c_void,
        __to_address_f272(__first) as *const rt::c_void,
        size_of::<variant_HistogramUpdate_4b84>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_11d4(
    __alloc: *mut allocator_vector_u8,
    __first: *mut vector_u8,
    __last: *mut vector_u8,
    __result: *mut vector_u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_u8(__result) as *mut rt::c_void,
        __to_address_vector_u8(__first) as *const rt::c_void,
        size_of::<vector_u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1e92(
    __alloc: *mut allocator_vector_Part,
    __first: *mut vector_Part,
    __last: *mut vector_Part,
    __result: *mut vector_Part,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Part(__result) as *mut rt::c_void,
        __to_address_vector_Part(__first) as *const rt::c_void,
        size_of::<vector_Part>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0f81(
    __alloc: *mut allocator_vector_ValueType,
    __first: *mut vector_ValueType,
    __last: *mut vector_ValueType,
    __result: *mut vector_ValueType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_ValueType(__result) as *mut rt::c_void,
        __to_address_vector_ValueType(__first) as *const rt::c_void,
        size_of::<vector_ValueType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c66f(
    __alloc: *mut allocator_weak_ptr_NativeModule,
    __first: *mut weak_ptr_NativeModule,
    __last: *mut weak_ptr_NativeModule,
    __result: *mut weak_ptr_NativeModule,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_weak_ptr_NativeModule(__result) as *mut rt::c_void,
        __to_address_weak_ptr_NativeModule(__first) as *const rt::c_void,
        size_of::<weak_ptr_NativeModule>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_u8_u8_ptr(
    __alloc: *mut allocator_u8,
    __first: *mut u8,
    __last: *mut u8,
    __result: *mut u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_u8(__result) as *mut rt::c_void,
        __to_address_u8(__first) as *const rt::c_void,
        size_of::<u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_u32_u32_ptr(
    __alloc: *mut allocator_u32,
    __first: *mut u32,
    __last: *mut u32,
    __result: *mut u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_u32(__result) as *mut rt::c_void,
        __to_address_u32(__first) as *const rt::c_void,
        size_of::<u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ca12(
    __alloc: *mut allocator_usize_ptr,
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_usize_ptr(__result) as *mut rt::c_void,
        __to_address_usize_ptr(__first) as *const rt::c_void,
        size_of::<*mut usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_u16_u16_ptr_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_402_f0dc6(
    __alloc: *mut __Cr_allocator_u16_52d2b,
    __first: *mut u16,
    __last: *mut u16,
    __result: *mut u16,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_u16_u16_ptr_141_82f08(__result) as *mut rt::c_void,
        __Cr___to_address_u16_u16_ptr_141_82f08(__first) as *const rt::c_void,
        size_of::<u16>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c3ab(
    __alloc: *mut allocator_Allocation,
    __first: *mut AllocationProfile_Allocation,
    __last: *mut AllocationProfile_Allocation,
    __result: *mut AllocationProfile_Allocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Allocation(__result) as *mut rt::c_void,
        __to_address_Allocation(__first) as *const rt::c_void,
        size_of::<AllocationProfile_Allocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_ab5ea(
    __alloc: *mut __Cr_allocator_Node_ptr_1afdd,
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__result) as *mut rt::c_void,
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__first) as *const rt::c_void,
        size_of::<*mut AllocationProfile_Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Sample_Sample_ptr(
    __alloc: *mut allocator_Sample,
    __first: *mut AllocationProfile_Sample,
    __last: *mut AllocationProfile_Sample,
    __result: *mut AllocationProfile_Sample,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Sample(__result) as *mut rt::c_void,
        __to_address_Sample(__first) as *const rt::c_void,
        size_of::<AllocationProfile_Sample>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5173(
    __alloc: *mut allocator_CompiledWasmModule,
    __first: *mut CompiledWasmModule,
    __last: *mut CompiledWasmModule,
    mut __result: *mut CompiledWasmModule,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_eff9);
        __make_exception_guard_fe22(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fb76::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CompiledWasmModule::construct_d91e(
                *__alloc,
                __to_address_CompiledWasmModule(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_eff9::__complete(&raw mut guard);
        __allocator_destroy_0e04(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8563(
    __alloc: *mut allocator_CpuProfileDeoptFrame,
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CpuProfileDeoptFrame(__result) as *mut rt::c_void,
        __to_address_CpuProfileDeoptFrame(__first) as *const rt::c_void,
        size_of::<CpuProfileDeoptFrame>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dbfa(
    __alloc: *mut allocator_CpuProfileDeoptInfo,
    __first: *mut CpuProfileDeoptInfo,
    __last: *mut CpuProfileDeoptInfo,
    mut __result: *mut CpuProfileDeoptInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4a0b);
        __make_exception_guard_782b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f658::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CpuProfileDeoptInfo::construct_0efc(
                *__alloc,
                __to_address_CpuProfileDeoptInfo(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4a0b::__complete(&raw mut guard);
        __allocator_destroy_6c2e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_005b(
    __alloc: *mut allocator_Global_ArrayBuffer,
    __first: *mut Global_ArrayBuffer,
    __last: *mut Global_ArrayBuffer,
    mut __result: *mut Global_ArrayBuffer,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3fb7);
        __make_exception_guard_a062(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_13b5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_ArrayBuffer::construct_1bd3(
                *__alloc,
                __to_address_Global_ArrayBuffer(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3fb7::__complete(&raw mut guard);
        __allocator_destroy_efc1(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_273e(
    __alloc: *mut allocator_Global_Object,
    __first: *mut Global_Object,
    __last: *mut Global_Object,
    mut __result: *mut Global_Object,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b9a3);
        __make_exception_guard_eac1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2a0f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_Object::construct_Global_Object_Global_Object_0(
                *__alloc,
                __to_address_Global_Object(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b9a3::__complete(&raw mut guard);
        __allocator_destroy_faca(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_86df(
    __alloc: *mut allocator_Global_String_,
    __first: *mut Global_String_,
    __last: *mut Global_String_,
    mut __result: *mut Global_String_,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9356);
        __make_exception_guard_3af9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6a84::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_String_::construct_Global_String__Global_String__0(
                *__alloc,
                __to_address_Global_String_(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9356::__complete(&raw mut guard);
        __allocator_destroy_43b8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ca7b(
    __alloc: *mut allocator_Global_Script,
    __first: *mut v8_Global_Script_12db9,
    __last: *mut v8_Global_Script_12db9,
    mut __result: *mut v8_Global_Script_12db9,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1c89);
        __make_exception_guard_64a0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f7b5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_Script::construct_Global_Script_Global_Script_0(
                *__alloc,
                __to_address_Global_Script(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1c89::__complete(&raw mut guard);
        __allocator_destroy_3bba(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bbd0(
    __alloc: *mut allocator_HeapStatsUpdate,
    __first: *mut HeapStatsUpdate,
    __last: *mut HeapStatsUpdate,
    __result: *mut HeapStatsUpdate,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapStatsUpdate(__result) as *mut rt::c_void,
        __to_address_HeapStatsUpdate(__first) as *const rt::c_void,
        size_of::<HeapStatsUpdate>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_26f2(
    __alloc: *mut allocator_line_info_t,
    __first: *mut JitCodeEvent_line_info_t,
    __last: *mut JitCodeEvent_line_info_t,
    __result: *mut JitCodeEvent_line_info_t,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_line_info_t(__result) as *mut rt::c_void,
        __to_address_line_info_t(__first) as *const rt::c_void,
        size_of::<JitCodeEvent_line_info_t>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3156(
    __alloc: *mut allocator_Local_Value,
    __first: *mut Local_Value,
    __last: *mut Local_Value,
    __result: *mut Local_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Local_Value(__result) as *mut rt::c_void,
        __to_address_Local_Value(__first) as *const rt::c_void,
        size_of::<Local_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e3f7(
    __alloc: *mut allocator_MemoryRange,
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: *mut MemoryRange,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MemoryRange(__result) as *mut rt::c_void,
        __to_address_MemoryRange(__first) as *const rt::c_void,
        size_of::<MemoryRange>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_af862(
    __alloc: *mut __Cr_allocator_Chunk_3b87f,
    __first: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __result: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Chunk_Chunk_ptr_141_92ffa(__result) as *mut rt::c_void,
        __Cr___to_address_Chunk_Chunk_ptr_141_92ffa(__first) as *const rt::c_void,
        size_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3e5b(
    __alloc: *mut allocator_StartupData,
    __first: *mut StartupData,
    __last: *mut StartupData,
    __result: *mut StartupData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StartupData(__result) as *mut rt::c_void,
        __to_address_StartupData(__first) as *const rt::c_void,
        size_of::<StartupData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b7dd(
    __alloc: *mut allocator_AddressRegion,
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AddressRegion(__result) as *mut rt::c_void,
        __to_address_AddressRegion(__first) as *const rt::c_void,
        size_of::<AddressRegion>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1591(
    __alloc: *mut allocator_f53f,
    __first: *mut DiscriminatedUnion_f0d8,
    __last: *mut DiscriminatedUnion_f0d8,
    __result: *mut DiscriminatedUnion_f0d8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_4a55(__result) as *mut rt::c_void,
        __to_address_4a55(__first) as *const rt::c_void,
        size_of::<DiscriminatedUnion_f0d8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cec8(
    __alloc: *mut allocator_JSDispatchHandle,
    __first: *mut JSDispatchHandle,
    __last: *mut JSDispatchHandle,
    __result: *mut JSDispatchHandle,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_JSDispatchHandle(__result) as *mut rt::c_void,
        __to_address_JSDispatchHandle(__first) as *const rt::c_void,
        size_of::<JSDispatchHandle>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3e8(
    __alloc: *mut allocator_UniqueArray_i8,
    __first: *mut UniqueArray_i8,
    __last: *mut UniqueArray_i8,
    mut __result: *mut UniqueArray_i8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_db9f);
        __make_exception_guard_4112__AllocatorDestroyRangeReverse_41dc(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_41dc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_UniqueArray_i8::construct_UniqueArray_i8_UniqueArray_i8_0(
                *__alloc,
                __to_address_UniqueArray_i8(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_db9f::__complete(&raw mut guard);
        __allocator_destroy_8837(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8631(
    __alloc: *mut allocator_Vector_const_i8,
    __first: *mut Vector_const_i8,
    __last: *mut Vector_const_i8,
    __result: *mut Vector_const_i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Vector_const_i8(__result) as *mut rt::c_void,
        __to_address_Vector_const_i8(__first) as *const rt::c_void,
        size_of::<Vector_const_i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7dd2(
    __alloc: *mut __Cr_allocator_BreakLocation_33438,
    __first: *mut BreakLocation,
    __last: *mut BreakLocation,
    __result: *mut BreakLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_BreakLocation_BreakLocation_ptr_141_4bdaa(__result) as *mut rt::c_void,
        __Cr___to_address_BreakLocation_BreakLocation_ptr_141_4bdaa(__first) as *const rt::c_void,
        size_of::<BreakLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d5eb(
    __alloc: *mut allocator_DebugSymbols,
    __first: *mut WasmScript_DebugSymbols,
    __last: *mut WasmScript_DebugSymbols,
    __result: *mut WasmScript_DebugSymbols,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DebugSymbols(__result) as *mut rt::c_void,
        __to_address_DebugSymbols(__first) as *const rt::c_void,
        size_of::<WasmScript_DebugSymbols>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f8a6(
    __alloc: *mut allocator_ParallelItem_ptr,
    __first: *mut *mut ParallelItem,
    __last: *mut *mut ParallelItem,
    __result: *mut *mut ParallelItem,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ParallelItem_ptr(__result) as *mut rt::c_void,
        __to_address_ParallelItem_ptr(__first) as *const rt::c_void,
        size_of::<*mut ParallelItem>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Part_Part_ptr(
    __alloc: *mut allocator_Part,
    __first: *mut Part,
    __last: *mut Part,
    mut __result: *mut Part,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_d2ce);
        __make_exception_guard_17c1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Part::construct_Part_Part_0(*__alloc, __to_address_Part(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_d2ce::__complete(&raw mut guard);
        __allocator_destroy_allocator_Part_Part_ptr_Part_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef46(
    __alloc: *mut allocator_PatternData,
    __first: *mut PatternData,
    __last: *mut PatternData,
    mut __result: *mut PatternData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e55a);
        __make_exception_guard_e80d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2c07::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PatternData::construct_PatternData_PatternData_0(
                *__alloc,
                __to_address_PatternData(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e55a::__complete(&raw mut guard);
        __allocator_destroy_3528(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f69a(
    __alloc: *mut allocator_PatternItem,
    __first: *mut PatternItem,
    __last: *mut PatternItem,
    mut __result: *mut PatternItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_22ad);
        __make_exception_guard_fa60(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_3624::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PatternItem::construct_PatternItem_PatternItem_0(
                *__alloc,
                __to_address_PatternItem(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_22ad::__complete(&raw mut guard);
        __allocator_destroy_f124(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_473c(
    __alloc: *mut allocator_SharedFunctionInfoAndCount,
    __first: *mut SharedFunctionInfoAndCount,
    __last: *mut SharedFunctionInfoAndCount,
    __result: *mut SharedFunctionInfoAndCount,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SharedFunctionInfoAndCount(__result) as *mut rt::c_void,
        __to_address_SharedFunctionInfoAndCount(__first) as *const rt::c_void,
        size_of::<SharedFunctionInfoAndCount>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_41a2(
    __alloc: *mut allocator_AllocationObserverCounter,
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
    __result: *mut AllocationCounter_AllocationObserverCounter,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AllocationObserverCounter(__result) as *mut rt::c_void,
        __to_address_AllocationObserverCounter(__first) as *const rt::c_void,
        size_of::<AllocationCounter_AllocationObserverCounter>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0021(
    __alloc: *mut allocator_AllocationTraceNode_ptr,
    __first: *mut *mut AllocationTraceNode,
    __last: *mut *mut AllocationTraceNode,
    __result: *mut *mut AllocationTraceNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AllocationTraceNode_ptr(__result) as *mut rt::c_void,
        __to_address_AllocationTraceNode_ptr(__first) as *const rt::c_void,
        size_of::<*mut AllocationTraceNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_52a2(
    __alloc: *mut allocator_FunctionInfo_ptr,
    __first: *mut *mut AllocationTracker_FunctionInfo,
    __last: *mut *mut AllocationTracker_FunctionInfo,
    __result: *mut *mut AllocationTracker_FunctionInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FunctionInfo_ptr(__result) as *mut rt::c_void,
        __to_address_FunctionInfo_ptr(__first) as *const rt::c_void,
        size_of::<*mut AllocationTracker_FunctionInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f6d9(
    __alloc: *mut allocator_NewCompiledDataForCachedSfi,
    __first: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
    __last: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
    __result: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NewCompiledDataForCachedSfi(__result) as *mut rt::c_void,
        __to_address_NewCompiledDataForCachedSfi(__first) as *const rt::c_void,
        size_of::<BackgroundMergeTask_NewCompiledDataForCachedSfi>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8d5f(
    __alloc: *mut __Cr_allocator_BreakLocation_c2df6,
    __first: *mut crate::src::debug::debug::BreakLocation,
    __last: *mut crate::src::debug::debug::BreakLocation,
    __result: *mut crate::src::debug::debug::BreakLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55(__result) as *mut rt::c_void,
        __Cr___to_address_BreakLocation_BreakLocation_ptr_141_14a55(__first) as *const rt::c_void,
        size_of::<crate::src::debug::debug::BreakLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Builtin_Builtin_ptr(
    __alloc: *mut allocator_Builtin,
    __first: *mut Builtin,
    __last: *mut Builtin,
    __result: *mut Builtin,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Builtin(__result) as *mut rt::c_void,
        __to_address_Builtin(__first) as *const rt::c_void,
        size_of::<Builtin>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3d8(
    __alloc: *mut allocator_BuiltinDensitySlot,
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __result: *mut BuiltinsSorter_BuiltinDensitySlot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BuiltinDensitySlot(__result) as *mut rt::c_void,
        __to_address_BuiltinDensitySlot(__first) as *const rt::c_void,
        size_of::<BuiltinsSorter_BuiltinDensitySlot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_808eb(
    __alloc: *mut __Cr_allocator_Chunk_8f89b,
    __first: *mut ChunkedStream_u8_Chunk,
    __last: *mut ChunkedStream_u8_Chunk,
    mut __result: *mut ChunkedStream_u8_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3991);
        __make_exception_guard_5e2b(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Chunk_d3b97::construct_Chunk_Chunk_0(
                *__alloc,
                __Cr___to_address_Chunk_Chunk_ptr_141_ea4e3(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3991::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_08ee(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_6d391(
    __alloc: *mut __Cr_allocator_Chunk_35e99,
    __first: *mut ChunkedStream_u16_Chunk,
    __last: *mut ChunkedStream_u16_Chunk,
    mut __result: *mut ChunkedStream_u16_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4664);
        __make_exception_guard_bcca(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Chunk_a11ac::construct_Chunk_Chunk_0(
                *__alloc,
                __Cr___to_address_Chunk_Chunk_ptr_141_24a73(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4664::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_cfd3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_442b(
    __alloc: *mut allocator_Cluster_ptr,
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __result: *mut *mut Cluster,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Cluster_ptr(__result) as *mut rt::c_void,
        __to_address_Cluster_ptr(__first) as *const rt::c_void,
        size_of::<*mut Cluster>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_80a5(
    __alloc: *mut allocator_CodeCommentEntry,
    __first: *mut CodeCommentEntry,
    __last: *mut CodeCommentEntry,
    mut __result: *mut CodeCommentEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_28ba);
        __make_exception_guard_e6f9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b4e1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CodeCommentEntry::construct_CodeCommentEntry_42b9(
                *__alloc,
                __to_address_CodeCommentEntry(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_28ba::__complete(&raw mut guard);
        __allocator_destroy_9fd7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_eef2(
    __alloc: *mut allocator_CodeEntry_ptr,
    __first: *mut *mut CodeEntry,
    __last: *mut *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CodeEntry_ptr(__result) as *mut rt::c_void,
        __to_address_CodeEntry_ptr(__first) as *const rt::c_void,
        size_of::<*mut CodeEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f931(
    __alloc: *mut allocator_CodeEntryAndPosition,
    __first: *mut CodeEntryAndPosition,
    __last: *mut CodeEntryAndPosition,
    __result: *mut CodeEntryAndPosition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CodeEntryAndPosition(__result) as *mut rt::c_void,
        __to_address_CodeEntryAndPosition(__first) as *const rt::c_void,
        size_of::<CodeEntryAndPosition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d110(
    __alloc: *mut allocator_ContextWorklistPair,
    __first: *mut ContextWorklistPair,
    __last: *mut ContextWorklistPair,
    mut __result: *mut ContextWorklistPair,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9a24);
        __make_exception_guard_1cc1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_44dd::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ContextWorklistPair::construct_ef01(
                *__alloc,
                __to_address_ContextWorklistPair(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9a24::__complete(&raw mut guard);
        __allocator_destroy_ff9b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f331(
    __alloc: *mut allocator_CoverageBlock,
    __first: *mut CoverageBlock,
    __last: *mut CoverageBlock,
    __result: *mut CoverageBlock,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CoverageBlock(__result) as *mut rt::c_void,
        __to_address_CoverageBlock(__first) as *const rt::c_void,
        size_of::<CoverageBlock>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_92f2(
    __alloc: *mut allocator_CoverageFunction,
    __first: *mut CoverageFunction,
    __last: *mut CoverageFunction,
    mut __result: *mut CoverageFunction,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_321f);
        __make_exception_guard_0aa1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1f3a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CoverageFunction::construct_CoverageFunction_5936(
                *__alloc,
                __to_address_CoverageFunction(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_321f::__complete(&raw mut guard);
        __allocator_destroy_8e67(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5842(
    __alloc: *mut allocator_CoverageScript,
    __first: *mut CoverageScript,
    __last: *mut CoverageScript,
    mut __result: *mut CoverageScript,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_8762);
        __make_exception_guard_f421(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e3e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CoverageScript::construct_CoverageScript_CoverageScript_0(
                *__alloc,
                __to_address_CoverageScript(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_8762::__complete(&raw mut guard);
        __allocator_destroy_a53f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dcd5(
    __alloc: *mut allocator_ContextChainElement,
    __first: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    mut __result: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0ae0);
        __make_exception_guard_ff2d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8016::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ContextChainElement::construct_9fd4(
                *__alloc,
                __to_address_ContextChainElement(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0ae0::__complete(&raw mut guard);
        __allocator_destroy_a851(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c4ef(
    __alloc: *mut allocator_DeferredFinalizationJobData,
    __first: *mut DeferredFinalizationJobData,
    __last: *mut DeferredFinalizationJobData,
    mut __result: *mut DeferredFinalizationJobData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6d64);
        __make_exception_guard_961a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ed30::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_b77f::construct_de0a(*__alloc, __to_address_DeferredFinalizationJobData(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6d64::__complete(&raw mut guard);
        __allocator_destroy_5dec(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e18b(
    __alloc: *mut allocator_ValueToMaterialize,
    __first: *mut Deoptimizer_ValueToMaterialize,
    __last: *mut Deoptimizer_ValueToMaterialize,
    __result: *mut Deoptimizer_ValueToMaterialize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ValueToMaterialize(__result) as *mut rt::c_void,
        __to_address_ValueToMaterialize(__first) as *const rt::c_void,
        size_of::<Deoptimizer_ValueToMaterialize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f42d(
    __alloc: *mut __Cr_allocator_UnresolvedForwardRef_700a2,
    __first: *mut Deserializer_Isolate_UnresolvedForwardRef,
    __last: *mut Deserializer_Isolate_UnresolvedForwardRef,
    __result: *mut Deserializer_Isolate_UnresolvedForwardRef,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_658ca(__result) as *mut rt::c_void,
        __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_658ca(__first) as *const rt::c_void,
        size_of::<Deserializer_Isolate_UnresolvedForwardRef>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c803(
    __alloc: *mut __Cr_allocator_UnresolvedForwardRef_e51f5,
    __first: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
    __last: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
    __result: *mut Deserializer_LocalIsolate_UnresolvedForwardRef,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_cc236(__result) as *mut rt::c_void,
        __Cr___to_address_UnresolvedForwardRef_UnresolvedForwardRef_ptr_141_cc236(__first) as *const rt::c_void,
        size_of::<Deserializer_LocalIsolate_UnresolvedForwardRef>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_439a(
    __alloc: *mut allocator_20af,
    __first: *mut DirectHandleUnchecked_AccessorInfo,
    __last: *mut DirectHandleUnchecked_AccessorInfo,
    __result: *mut DirectHandleUnchecked_AccessorInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_8927(__result) as *mut rt::c_void,
        __to_address_8927(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_AccessorInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_55da(
    __alloc: *mut allocator_9d6e,
    __first: *mut DirectHandleUnchecked_AccessorPair,
    __last: *mut DirectHandleUnchecked_AccessorPair,
    __result: *mut DirectHandleUnchecked_AccessorPair,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_db7f(__result) as *mut rt::c_void,
        __to_address_db7f(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_AccessorPair>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2b3d(
    __alloc: *mut allocator_DirectHandleUnchecked_BigInt,
    __first: *mut DirectHandleUnchecked_BigInt,
    __last: *mut DirectHandleUnchecked_BigInt,
    __result: *mut DirectHandleUnchecked_BigInt,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_BigInt(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_BigInt(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_BigInt>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1d6e(
    __alloc: *mut allocator_788d,
    __first: *mut DirectHandleUnchecked_ExposedTrustedObject,
    __last: *mut DirectHandleUnchecked_ExposedTrustedObject,
    __result: *mut DirectHandleUnchecked_ExposedTrustedObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_36ee(__result) as *mut rt::c_void,
        __to_address_36ee(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_ExposedTrustedObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0958(
    __alloc: *mut allocator_92dc,
    __first: *mut DirectHandleUnchecked_FeedbackCell,
    __last: *mut DirectHandleUnchecked_FeedbackCell,
    __result: *mut DirectHandleUnchecked_FeedbackCell,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_bfab(__result) as *mut rt::c_void,
        __to_address_bfab(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_FeedbackCell>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b45e(
    __alloc: *mut allocator_2eef,
    __first: *mut DirectHandleUnchecked_FeedbackVector,
    __last: *mut DirectHandleUnchecked_FeedbackVector,
    __result: *mut DirectHandleUnchecked_FeedbackVector,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_de70(__result) as *mut rt::c_void,
        __to_address_de70(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_FeedbackVector>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b124(
    __alloc: *mut allocator_0d07,
    __first: *mut DirectHandleUnchecked_FunctionTemplateInfo,
    __last: *mut DirectHandleUnchecked_FunctionTemplateInfo,
    __result: *mut DirectHandleUnchecked_FunctionTemplateInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_a4a9(__result) as *mut rt::c_void,
        __to_address_a4a9(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_FunctionTemplateInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f1cf(
    __alloc: *mut allocator_DirectHandleUnchecked_HeapObject,
    __first: *mut DirectHandleUnchecked_HeapObject,
    __last: *mut DirectHandleUnchecked_HeapObject,
    __result: *mut DirectHandleUnchecked_HeapObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_HeapObject(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_HeapObject(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_HeapObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f763(
    __alloc: *mut allocator_7b3a,
    __first: *mut DirectHandleUnchecked_InstructionStream,
    __last: *mut DirectHandleUnchecked_InstructionStream,
    __result: *mut DirectHandleUnchecked_InstructionStream,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_713c(__result) as *mut rt::c_void,
        __to_address_713c(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_InstructionStream>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a8e0(
    __alloc: *mut allocator_0743,
    __first: *mut DirectHandleUnchecked_InterceptorInfo,
    __last: *mut DirectHandleUnchecked_InterceptorInfo,
    __result: *mut DirectHandleUnchecked_InterceptorInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_4168(__result) as *mut rt::c_void,
        __to_address_4168(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_InterceptorInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_af17(
    __alloc: *mut allocator_f3a6,
    __first: *mut DirectHandleUnchecked_InternalizedString,
    __last: *mut DirectHandleUnchecked_InternalizedString,
    __result: *mut DirectHandleUnchecked_InternalizedString,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_e059(__result) as *mut rt::c_void,
        __to_address_e059(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_InternalizedString>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d637(
    __alloc: *mut allocator_69af,
    __first: *mut DirectHandleUnchecked_JSMessageObject,
    __last: *mut DirectHandleUnchecked_JSMessageObject,
    __result: *mut DirectHandleUnchecked_JSMessageObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_045b(__result) as *mut rt::c_void,
        __to_address_045b(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_JSMessageObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_af1f(
    __alloc: *mut allocator_DirectHandleUnchecked_JSPromise,
    __first: *mut DirectHandleUnchecked_JSPromise,
    __last: *mut DirectHandleUnchecked_JSPromise,
    __result: *mut DirectHandleUnchecked_JSPromise,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_JSPromise(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_JSPromise(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_JSPromise>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_df6f(
    __alloc: *mut allocator_DirectHandleUnchecked_JSReceiver,
    __first: *mut DirectHandleUnchecked_JSReceiver,
    __last: *mut DirectHandleUnchecked_JSReceiver,
    __result: *mut DirectHandleUnchecked_JSReceiver,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_JSReceiver(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_JSReceiver(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_JSReceiver>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3b36(
    __alloc: *mut allocator_DirectHandleUnchecked_Map,
    __first: *mut DirectHandleUnchecked_Map,
    __last: *mut DirectHandleUnchecked_Map,
    __result: *mut DirectHandleUnchecked_Map,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_Map(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_Map(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_Map>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0878(
    __alloc: *mut allocator_DirectHandleUnchecked_Object,
    __first: *mut DirectHandleUnchecked_Object,
    __last: *mut DirectHandleUnchecked_Object,
    __result: *mut DirectHandleUnchecked_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_Object(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_Object(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6da6(
    __alloc: *mut allocator_DirectHandleUnchecked_Script,
    __first: *mut DirectHandleUnchecked_Script,
    __last: *mut DirectHandleUnchecked_Script,
    __result: *mut DirectHandleUnchecked_Script,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_Script(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_Script(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_Script>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1537(
    __alloc: *mut allocator_146d,
    __first: *mut DirectHandleUnchecked_SourceTextModule,
    __last: *mut DirectHandleUnchecked_SourceTextModule,
    __result: *mut DirectHandleUnchecked_SourceTextModule,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_1e94(__result) as *mut rt::c_void,
        __to_address_1e94(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_SourceTextModule>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_51c9(
    __alloc: *mut allocator_DirectHandleUnchecked_String_,
    __first: *mut DirectHandleUnchecked_String_,
    __last: *mut DirectHandleUnchecked_String_,
    __result: *mut DirectHandleUnchecked_String_,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_String_(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_String_(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_String_>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2f8e(
    __alloc: *mut allocator_33a1,
    __first: *mut DirectHandleUnchecked_WasmModuleObject,
    __last: *mut DirectHandleUnchecked_WasmModuleObject,
    __result: *mut DirectHandleUnchecked_WasmModuleObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_0f3c(__result) as *mut rt::c_void,
        __to_address_0f3c(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_WasmModuleObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b5d5(
    __alloc: *mut allocator_e3ab,
    __first: *mut DirectHandleUnchecked_WasmTagObject,
    __last: *mut DirectHandleUnchecked_WasmTagObject,
    __result: *mut DirectHandleUnchecked_WasmTagObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7822(__result) as *mut rt::c_void,
        __to_address_7822(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_WasmTagObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e324(
    __alloc: *mut allocator_ElementsKind,
    __first: *mut ElementsKind,
    __last: *mut ElementsKind,
    __result: *mut ElementsKind,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ElementsKind(__result) as *mut rt::c_void,
        __to_address_ElementsKind(__first) as *const rt::c_void,
        size_of::<ElementsKind>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Edge_Edge_ptr_allocator_Edge_ref_Edge_ptr_Edge_ptr_Edge_ptr_4_53a85(
    __alloc: *mut __Cr_allocator_Edge_78ffc,
    __first: *mut EmbedderGraphImpl_Edge,
    __last: *mut EmbedderGraphImpl_Edge,
    __result: *mut EmbedderGraphImpl_Edge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Edge_Edge_ptr_141_fd950(__result) as *mut rt::c_void,
        __Cr___to_address_Edge_Edge_ptr_141_fd950(__first) as *const rt::c_void,
        size_of::<EmbedderGraphImpl_Edge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0306(
    __alloc: *mut allocator_EntrySourceLocation,
    __first: *mut EntrySourceLocation,
    __last: *mut EntrySourceLocation,
    __result: *mut EntrySourceLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EntrySourceLocation(__result) as *mut rt::c_void,
        __to_address_EntrySourceLocation(__first) as *const rt::c_void,
        size_of::<EntrySourceLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_52ee(
    __alloc: *mut allocator_ExternalPointerSlot,
    __first: *mut ExternalPointerSlot,
    __last: *mut ExternalPointerSlot,
    __result: *mut ExternalPointerSlot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ExternalPointerSlot(__result) as *mut rt::c_void,
        __to_address_ExternalPointerSlot(__first) as *const rt::c_void,
        size_of::<ExternalPointerSlot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_57f7(
    __alloc: *mut allocator_49c8,
    __first: *mut FinalizeUnoptimizedCompilationData,
    __last: *mut FinalizeUnoptimizedCompilationData,
    __result: *mut FinalizeUnoptimizedCompilationData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f2be(__result) as *mut rt::c_void,
        __to_address_f2be(__first) as *const rt::c_void,
        size_of::<FinalizeUnoptimizedCompilationData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Flag_ptr_Flag_ptr_ptr(
    __alloc: *mut allocator_Flag_ptr,
    __first: *mut *mut Flag,
    __last: *mut *mut Flag,
    __result: *mut *mut Flag,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Flag_ptr(__result) as *mut rt::c_void,
        __to_address_Flag_ptr(__first) as *const rt::c_void,
        size_of::<*mut Flag>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8428(
    __alloc: *mut allocator_FunctionLiteral_ptr,
    __first: *mut *mut FunctionLiteral,
    __last: *mut *mut FunctionLiteral,
    __result: *mut *mut FunctionLiteral,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FunctionLiteral_ptr(__result) as *mut rt::c_void,
        __to_address_FunctionLiteral_ptr(__first) as *const rt::c_void,
        size_of::<*mut FunctionLiteral>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5d23(
    __alloc: *mut __Cr_allocator_CallbackData_b32e3,
    __first: *mut GCCallbacks_CallbackData,
    __last: *mut GCCallbacks_CallbackData,
    __result: *mut GCCallbacks_CallbackData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_CallbackData_CallbackData_ptr_141_06675(__result) as *mut rt::c_void,
        __Cr___to_address_CallbackData_CallbackData_ptr_141_06675(__first) as *const rt::c_void,
        size_of::<GCCallbacks_CallbackData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ddd9(
    __alloc: *mut __Cr_allocator_CallbackData_92c6a,
    __first: *mut GCCallbacksInSafepoint_CallbackData,
    __last: *mut GCCallbacksInSafepoint_CallbackData,
    __result: *mut GCCallbacksInSafepoint_CallbackData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_CallbackData_CallbackData_ptr_141_72738(__result) as *mut rt::c_void,
        __Cr___to_address_CallbackData_CallbackData_ptr_141_72738(__first) as *const rt::c_void,
        size_of::<GCCallbacksInSafepoint_CallbackData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_8ce2a(
    __alloc: *mut __Cr_allocator_Node_ptr_b265c,
    __first: *mut *mut GlobalHandles_Node,
    __last: *mut *mut GlobalHandles_Node,
    __result: *mut *mut GlobalHandles_Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_f0b38(__result) as *mut rt::c_void,
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_f0b38(__first) as *const rt::c_void,
        size_of::<*mut GlobalHandles_Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_639b(
    __alloc: *mut allocator_PendingPhantomCallback,
    __first: *mut GlobalHandles_PendingPhantomCallback,
    __last: *mut GlobalHandles_PendingPhantomCallback,
    __result: *mut GlobalHandles_PendingPhantomCallback,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PendingPhantomCallback(__result) as *mut rt::c_void,
        __to_address_PendingPhantomCallback(__first) as *const rt::c_void,
        size_of::<GlobalHandles_PendingPhantomCallback>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5408(
    __alloc: *mut allocator_Handle_BytecodeArray,
    __first: *mut Handle_BytecodeArray,
    __last: *mut Handle_BytecodeArray,
    __result: *mut Handle_BytecodeArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_BytecodeArray(__result) as *mut rt::c_void,
        __to_address_Handle_BytecodeArray(__first) as *const rt::c_void,
        size_of::<Handle_BytecodeArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_81e6(
    __alloc: *mut allocator_Handle_Code,
    __first: *mut Handle_Code,
    __last: *mut Handle_Code,
    __result: *mut Handle_Code,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_Code(__result) as *mut rt::c_void,
        __to_address_Handle_Code(__first) as *const rt::c_void,
        size_of::<Handle_Code>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_75b0(
    __alloc: *mut allocator_Handle_HeapObject,
    __first: *mut Handle_HeapObject,
    __last: *mut Handle_HeapObject,
    __result: *mut Handle_HeapObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_HeapObject(__result) as *mut rt::c_void,
        __to_address_Handle_HeapObject(__first) as *const rt::c_void,
        size_of::<Handle_HeapObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_595d(
    __alloc: *mut allocator_Handle_JSFunction,
    __first: *mut Handle_JSFunction,
    __last: *mut Handle_JSFunction,
    __result: *mut Handle_JSFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_JSFunction(__result) as *mut rt::c_void,
        __to_address_Handle_JSFunction(__first) as *const rt::c_void,
        size_of::<Handle_JSFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f5e5(
    __alloc: *mut allocator_Handle_JSObject,
    __first: *mut Handle_JSObject,
    __last: *mut Handle_JSObject,
    __result: *mut Handle_JSObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_JSObject(__result) as *mut rt::c_void,
        __to_address_Handle_JSObject(__first) as *const rt::c_void,
        size_of::<Handle_JSObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d195(
    __alloc: *mut allocator_Handle_JSTypedArray,
    __first: *mut Handle_JSTypedArray,
    __last: *mut Handle_JSTypedArray,
    __result: *mut Handle_JSTypedArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_JSTypedArray(__result) as *mut rt::c_void,
        __to_address_Handle_JSTypedArray(__first) as *const rt::c_void,
        size_of::<Handle_JSTypedArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a106(
    __alloc: *mut allocator_Handle_NativeContext,
    __first: *mut Handle_NativeContext,
    __last: *mut Handle_NativeContext,
    __result: *mut Handle_NativeContext,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_NativeContext(__result) as *mut rt::c_void,
        __to_address_Handle_NativeContext(__first) as *const rt::c_void,
        size_of::<Handle_NativeContext>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1342(
    __alloc: *mut allocator_Handle_Object,
    __first: *mut Handle_Object,
    __last: *mut Handle_Object,
    __result: *mut Handle_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_Object(__result) as *mut rt::c_void,
        __to_address_Handle_Object(__first) as *const rt::c_void,
        size_of::<Handle_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b8a9(
    __alloc: *mut allocator_Handle_PrototypeInfo,
    __first: *mut Handle_PrototypeInfo,
    __last: *mut Handle_PrototypeInfo,
    __result: *mut Handle_PrototypeInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_PrototypeInfo(__result) as *mut rt::c_void,
        __to_address_Handle_PrototypeInfo(__first) as *const rt::c_void,
        size_of::<Handle_PrototypeInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_277f(
    __alloc: *mut allocator_Handle_ScopeInfo,
    __first: *mut Handle_ScopeInfo,
    __last: *mut Handle_ScopeInfo,
    __result: *mut Handle_ScopeInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_ScopeInfo(__result) as *mut rt::c_void,
        __to_address_Handle_ScopeInfo(__first) as *const rt::c_void,
        size_of::<Handle_ScopeInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_88b4(
    __alloc: *mut allocator_Handle_Script,
    __first: *mut Handle_Script,
    __last: *mut Handle_Script,
    __result: *mut Handle_Script,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_Script(__result) as *mut rt::c_void,
        __to_address_Handle_Script(__first) as *const rt::c_void,
        size_of::<Handle_Script>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c8aa(
    __alloc: *mut allocator_Handle_SharedFunctionInfo,
    __first: *mut Handle_SharedFunctionInfo,
    __last: *mut Handle_SharedFunctionInfo,
    __result: *mut Handle_SharedFunctionInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_SharedFunctionInfo(__result) as *mut rt::c_void,
        __to_address_Handle_SharedFunctionInfo(__first) as *const rt::c_void,
        size_of::<Handle_SharedFunctionInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7f81(
    __alloc: *mut allocator_b6a8,
    __first: *mut Handle_3ca6,
    __last: *mut Handle_3ca6,
    __result: *mut Handle_3ca6,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_5b60(__result) as *mut rt::c_void,
        __to_address_5b60(__first) as *const rt::c_void,
        size_of::<Handle_3ca6>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b189(
    __alloc: *mut allocator_HeapGraphEdge_ptr,
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapGraphEdge_ptr(__result) as *mut rt::c_void,
        __to_address_HeapGraphEdge_ptr(__first) as *const rt::c_void,
        size_of::<*mut HeapGraphEdge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8eae(
    __alloc: *mut allocator_HeapObjectAllocationTracker_ptr,
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __result: *mut *mut HeapObjectAllocationTracker,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapObjectAllocationTracker_ptr(__result) as *mut rt::c_void,
        __to_address_HeapObjectAllocationTracker_ptr(__first) as *const rt::c_void,
        size_of::<*mut HeapObjectAllocationTracker>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc7b(
    __alloc: *mut allocator_EntryInfo,
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
    __result: *mut HeapObjectsMap_EntryInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EntryInfo(__result) as *mut rt::c_void,
        __to_address_EntryInfo(__first) as *const rt::c_void,
        size_of::<HeapObjectsMap_EntryInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4b74(
    __alloc: *mut allocator_TimeInterval,
    __first: *mut HeapObjectsMap_TimeInterval,
    __last: *mut HeapObjectsMap_TimeInterval,
    __result: *mut HeapObjectsMap_TimeInterval,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TimeInterval(__result) as *mut rt::c_void,
        __to_address_TimeInterval(__first) as *const rt::c_void,
        size_of::<HeapObjectsMap_TimeInterval>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9480(
    __alloc: *mut allocator_IsCompiledScope,
    __first: *mut IsCompiledScope,
    __last: *mut IsCompiledScope,
    __result: *mut IsCompiledScope,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_IsCompiledScope(__result) as *mut rt::c_void,
        __to_address_IsCompiledScope(__first) as *const rt::c_void,
        size_of::<IsCompiledScope>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c6fe(
    __alloc: *mut allocator_Isolate_ptr,
    __first: *mut *mut crate::src::execution::isolate::Isolate,
    __last: *mut *mut crate::src::execution::isolate::Isolate,
    __result: *mut *mut crate::src::execution::isolate::Isolate,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Isolate_ptr(__result) as *mut rt::c_void,
        __to_address_Isolate_ptr(__first) as *const rt::c_void,
        size_of::<*mut crate::src::execution::isolate::Isolate>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d24a(
    __alloc: *mut __Cr_allocator_JsonContinuation_113fc,
    __first: *mut JsonParser_u8_JsonContinuation,
    __last: *mut JsonParser_u8_JsonContinuation,
    mut __result: *mut JsonParser_u8_JsonContinuation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2f67);
        __make_exception_guard_9875(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_939f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_JsonContinuation_29ba2::construct_JsonContinuation_f10f(
                *__alloc,
                __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_bab23(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2f67::__complete(&raw mut guard);
        __allocator_destroy_d075(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8b54(
    __alloc: *mut __Cr_allocator_JsonContinuation_82d90,
    __first: *mut JsonParser_u16_JsonContinuation,
    __last: *mut JsonParser_u16_JsonContinuation,
    mut __result: *mut JsonParser_u16_JsonContinuation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b74b);
        __make_exception_guard_2437(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b2be::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_JsonContinuation_050f1::construct_JsonContinuation_66be(
                *__alloc,
                __Cr___to_address_JsonContinuation_JsonContinuation_ptr_141_5931c(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b74b::__complete(&raw mut guard);
        __allocator_destroy_8226(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_JumpInfo_JumpInfo_ptr(
    __alloc: *mut allocator_JumpInfo,
    __first: *mut JumpOptimizationInfo_JumpInfo,
    __last: *mut JumpOptimizationInfo_JumpInfo,
    __result: *mut JumpOptimizationInfo_JumpInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_JumpInfo(__result) as *mut rt::c_void,
        __to_address_JumpInfo(__first) as *const rt::c_void,
        size_of::<JumpOptimizationInfo_JumpInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7ed8(
    __alloc: *mut allocator_JumpTableInfoEntry,
    __first: *mut JumpTableInfoEntry,
    __last: *mut JumpTableInfoEntry,
    __result: *mut JumpTableInfoEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_JumpTableInfoEntry(__result) as *mut rt::c_void,
        __to_address_JumpTableInfoEntry(__first) as *const rt::c_void,
        size_of::<JumpTableInfoEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_be82(
    __alloc: *mut allocator_LargePage_ptr,
    __first: *mut *mut LargePage,
    __last: *mut *mut LargePage,
    __result: *mut *mut LargePage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LargePage_ptr(__result) as *mut rt::c_void,
        __to_address_LargePage_ptr(__first) as *const rt::c_void,
        size_of::<*mut LargePage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Job_ptr_Job_ptr_ptr(
    __alloc: *mut allocator_Job_ptr,
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __result: *mut *mut LazyCompileDispatcher_Job,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Job_ptr(__result) as *mut rt::c_void,
        __to_address_Job_ptr(__first) as *const rt::c_void,
        size_of::<*mut LazyCompileDispatcher_Job>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_416b(
    __alloc: *mut allocator_LocalUnchecked_Array,
    __first: *mut LocalUnchecked_Array,
    __last: *mut LocalUnchecked_Array,
    __result: *mut LocalUnchecked_Array,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Array(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Array(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Array>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e511(
    __alloc: *mut allocator_LocalUnchecked_Context,
    __first: *mut LocalUnchecked_Context,
    __last: *mut LocalUnchecked_Context,
    __result: *mut LocalUnchecked_Context,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Context(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Context(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Context>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_78ea(
    __alloc: *mut allocator_LocalUnchecked_Message,
    __first: *mut LocalUnchecked_Message,
    __last: *mut LocalUnchecked_Message,
    __result: *mut LocalUnchecked_Message,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Message(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Message(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Message>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4072(
    __alloc: *mut allocator_LocalUnchecked_Module,
    __first: *mut LocalUnchecked_Module,
    __last: *mut LocalUnchecked_Module,
    __result: *mut LocalUnchecked_Module,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Module(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Module(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Module>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_47af(
    __alloc: *mut allocator_LocalUnchecked_Name,
    __first: *mut LocalUnchecked_Name,
    __last: *mut LocalUnchecked_Name,
    __result: *mut LocalUnchecked_Name,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Name(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Name(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Name>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_df48(
    __alloc: *mut allocator_LocalUnchecked_Value,
    __first: *mut LocalUnchecked_Value,
    __last: *mut LocalUnchecked_Value,
    __result: *mut LocalUnchecked_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Value(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Value(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2725(
    __alloc: *mut allocator_LogEventListener_ptr,
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __result: *mut *mut LogEventListener,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LogEventListener_ptr(__result) as *mut rt::c_void,
        __to_address_LogEventListener_ptr(__first) as *const rt::c_void,
        size_of::<*mut LogEventListener>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_06ac(
    __alloc: *mut allocator_MachineType,
    __first: *mut MachineType,
    __last: *mut MachineType,
    __result: *mut MachineType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MachineType(__result) as *mut rt::c_void,
        __to_address_MachineType(__first) as *const rt::c_void,
        size_of::<MachineType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_414a(
    __alloc: *mut allocator_PooledVirtualMemory,
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    mut __result: *mut MemoryPool_PooledVirtualMemory,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_88ac);
        __make_exception_guard_139c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_98d5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PooledVirtualMemory::construct_e7a9(
                *__alloc,
                __to_address_PooledVirtualMemory(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_88ac::__complete(&raw mut guard);
        __allocator_destroy_6f18(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d4e8(
    __alloc: *mut allocator_MigrationObserver_ptr,
    __first: *mut *mut MigrationObserver,
    __last: *mut *mut MigrationObserver,
    __result: *mut *mut MigrationObserver,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MigrationObserver_ptr(__result) as *mut rt::c_void,
        __to_address_MigrationObserver_ptr(__first) as *const rt::c_void,
        size_of::<*mut MigrationObserver>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ae6c(
    __alloc: *mut allocator_MutablePage_ptr,
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __result: *mut *mut MutablePage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MutablePage_ptr(__result) as *mut rt::c_void,
        __to_address_MutablePage_ptr(__first) as *const rt::c_void,
        size_of::<*mut MutablePage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e385(
    __alloc: *mut __Cr_allocator_NormalPage_ptr_7e188,
    __first: *mut *mut crate::src::heap::normal_page::NormalPage,
    __last: *mut *mut crate::src::heap::normal_page::NormalPage,
    __result: *mut *mut crate::src::heap::normal_page::NormalPage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(__result) as *mut rt::c_void,
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(__first) as *const rt::c_void,
        size_of::<*mut crate::src::heap::normal_page::NormalPage>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1695(
    __alloc: *mut allocator_NumberFormatSpan,
    __first: *mut NumberFormatSpan,
    __last: *mut NumberFormatSpan,
    __result: *mut NumberFormatSpan,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NumberFormatSpan(__result) as *mut rt::c_void,
        __to_address_NumberFormatSpan(__first) as *const rt::c_void,
        size_of::<NumberFormatSpan>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_eb52(
    __alloc: *mut allocator_ObjectData,
    __first: *mut ObjectStats_ObjectData,
    __last: *mut ObjectStats_ObjectData,
    __result: *mut ObjectStats_ObjectData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectData(__result) as *mut rt::c_void,
        __to_address_ObjectData(__first) as *const rt::c_void,
        size_of::<ObjectStats_ObjectData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9e58(
    __alloc: *mut allocator_InlinedFunctionHolder,
    __first: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
    __last: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
    __result: *mut OptimizedCompilationInfo_InlinedFunctionHolder,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_InlinedFunctionHolder(__result) as *mut rt::c_void,
        __to_address_InlinedFunctionHolder(__first) as *const rt::c_void,
        size_of::<OptimizedCompilationInfo_InlinedFunctionHolder>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9793(
    __alloc: *mut __Cr_allocator_Declaration_7de0e,
    __first: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
    __last: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
    __result: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Declaration_Declaration_ptr_141_79255(__result) as *mut rt::c_void,
        __Cr___to_address_Declaration_Declaration_ptr_141_79255(__first) as *const rt::c_void,
        size_of::<ParserBase_Parser_DeclarationParsingResult_Declaration>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0c5b(
    __alloc: *mut __Cr_allocator_Declaration_6afc9,
    __first: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
    __last: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
    __result: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Declaration_Declaration_ptr_141_e7150(__result) as *mut rt::c_void,
        __Cr___to_address_Declaration_Declaration_ptr_141_e7150(__first) as *const rt::c_void,
        size_of::<ParserBase_PreParser_DeclarationParsingResult_Declaration>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8e3f(
    __alloc: *mut allocator_PerClientSafepointData,
    __first: *mut PerClientSafepointData,
    __last: *mut PerClientSafepointData,
    mut __result: *mut PerClientSafepointData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fc3e);
        __make_exception_guard_76da(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a3b7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PerClientSafepointData::construct_c99c(
                *__alloc,
                __to_address_PerClientSafepointData(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fc3e::__complete(&raw mut guard);
        __allocator_destroy_1dcd(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b034(
    __alloc: *mut allocator_PinnedObjectEntry,
    __first: *mut PinnedObjectEntry,
    __last: *mut PinnedObjectEntry,
    __result: *mut PinnedObjectEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PinnedObjectEntry(__result) as *mut rt::c_void,
        __to_address_PinnedObjectEntry(__first) as *const rt::c_void,
        size_of::<PinnedObjectEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_33a8(
    __alloc: *mut allocator_PooledPage,
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    mut __result: *mut PooledPage,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ade1);
        __make_exception_guard_cb9f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bb55::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PooledPage::construct_PooledPage_PooledPage_0(
                *__alloc,
                __to_address_PooledPage(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ade1::__complete(&raw mut guard);
        __allocator_destroy_271a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Position_Position_ptr(
    __alloc: *mut allocator_Position,
    __first: *mut Position,
    __last: *mut Position,
    __result: *mut Position,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Position(__result) as *mut rt::c_void,
        __to_address_Position(__first) as *const rt::c_void,
        size_of::<Position>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cebe(
    __alloc: *mut allocator_PrivateMember,
    __first: *mut PrivateMember,
    __last: *mut PrivateMember,
    __result: *mut PrivateMember,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PrivateMember(__result) as *mut rt::c_void,
        __to_address_PrivateMember(__first) as *const rt::c_void,
        size_of::<PrivateMember>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e486(
    __alloc: *mut allocator_ProfileNode_ptr,
    __first: *mut *mut ProfileNode,
    __last: *mut *mut ProfileNode,
    __result: *mut *mut ProfileNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ProfileNode_ptr(__result) as *mut rt::c_void,
        __to_address_ProfileNode_ptr(__first) as *const rt::c_void,
        size_of::<*mut ProfileNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a9b3(
    __alloc: *mut allocator_ExternalPointerRegistryEntry,
    __first: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    __last: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    __result: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ExternalPointerRegistryEntry(__result) as *mut rt::c_void,
        __to_address_ExternalPointerRegistryEntry(__first) as *const rt::c_void,
        size_of::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef41(
    __alloc: *mut allocator_TrustedPointerRegistryEntry,
    __first: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    __last: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    __result: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TrustedPointerRegistryEntry(__result) as *mut rt::c_void,
        __to_address_TrustedPointerRegistryEntry(__first) as *const rt::c_void,
        size_of::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f5c8(
    __alloc: *mut allocator_ReadOnlyPage_ptr,
    __first: *mut *mut ReadOnlyPage,
    __last: *mut *mut ReadOnlyPage,
    __result: *mut *mut ReadOnlyPage,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ReadOnlyPage_ptr(__result) as *mut rt::c_void,
        __to_address_ReadOnlyPage_ptr(__first) as *const rt::c_void,
        size_of::<*mut ReadOnlyPage>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7105(
    __alloc: *mut allocator_Scope_ptr,
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Scope_ptr(__result) as *mut rt::c_void,
        __to_address_Scope_ptr(__first) as *const rt::c_void,
        size_of::<*mut Scope>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Segment_Segment_ptr_allocator_Segment_ref_Segment_ptr_Segment_ptr_S_bf70e(
    __alloc: *mut __Cr_allocator_Segment_396e8,
    __first: *mut SegmentedTable_f810_Segment,
    __last: *mut SegmentedTable_f810_Segment,
    __result: *mut SegmentedTable_f810_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Segment_Segment_ptr_141_afd3b(__result) as *mut rt::c_void,
        __Cr___to_address_Segment_Segment_ptr_141_afd3b(__first) as *const rt::c_void,
        size_of::<SegmentedTable_f810_Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Segment_Segment_ptr_allocator_Segment_ref_Segment_ptr_Segment_ptr_S_b83c2(
    __alloc: *mut __Cr_allocator_Segment_030b8,
    __first: *mut SegmentedTable_63dc_Segment,
    __last: *mut SegmentedTable_63dc_Segment,
    __result: *mut SegmentedTable_63dc_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Segment_Segment_ptr_141_df809(__result) as *mut rt::c_void,
        __Cr___to_address_Segment_Segment_ptr_141_df809(__first) as *const rt::c_void,
        size_of::<SegmentedTable_63dc_Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Segment_Segment_ptr_allocator_Segment_ref_Segment_ptr_Segment_ptr_S_69f1e(
    __alloc: *mut __Cr_allocator_Segment_87a5c,
    __first: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
    __last: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
    __result: *mut SegmentedTable_JSDispatchEntry_536870912_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Segment_Segment_ptr_141_c4819(__result) as *mut rt::c_void,
        __Cr___to_address_Segment_Segment_ptr_141_c4819(__first) as *const rt::c_void,
        size_of::<SegmentedTable_JSDispatchEntry_536870912_Segment>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Segment_Segment_ptr_allocator_Segment_ref_Segment_ptr_Segment_ptr_S_4515c(
    __alloc: *mut __Cr_allocator_Segment_15938,
    __first: *mut SegmentedTable_6649_Segment,
    __last: *mut SegmentedTable_6649_Segment,
    __result: *mut SegmentedTable_6649_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Segment_Segment_ptr_141_1ee5c(__result) as *mut rt::c_void,
        __Cr___to_address_Segment_Segment_ptr_141_1ee5c(__first) as *const rt::c_void,
        size_of::<SegmentedTable_6649_Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Stream_Stream_ptr(
    __alloc: *mut allocator_Stream,
    __first: *mut SegmentsIterator_Segment_CompactionResult_Stream,
    __last: *mut SegmentsIterator_Segment_CompactionResult_Stream,
    __result: *mut SegmentsIterator_Segment_CompactionResult_Stream,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Stream(__result) as *mut rt::c_void,
        __to_address_Stream(__first) as *const rt::c_void,
        size_of::<SegmentsIterator_Segment_CompactionResult_Stream>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dfd1(
    __alloc: *mut allocator_SerializeEmbedderFieldsCallback,
    __first: *mut SerializeEmbedderFieldsCallback,
    __last: *mut SerializeEmbedderFieldsCallback,
    __result: *mut SerializeEmbedderFieldsCallback,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SerializeEmbedderFieldsCallback(__result) as *mut rt::c_void,
        __to_address_SerializeEmbedderFieldsCallback(__first) as *const rt::c_void,
        size_of::<SerializeEmbedderFieldsCallback>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_628c(
    __alloc: *mut allocator_BackrefLocation,
    __first: *mut Serializer_BackrefLocation,
    __last: *mut Serializer_BackrefLocation,
    __result: *mut Serializer_BackrefLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BackrefLocation(__result) as *mut rt::c_void,
        __to_address_BackrefLocation(__first) as *const rt::c_void,
        size_of::<Serializer_BackrefLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_83ab(
    __alloc: *mut allocator_SerializableContext,
    __first: *mut SnapshotCreatorImpl_SerializableContext,
    __last: *mut SnapshotCreatorImpl_SerializableContext,
    __result: *mut SnapshotCreatorImpl_SerializableContext,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SerializableContext(__result) as *mut rt::c_void,
        __to_address_SerializableContext(__first) as *const rt::c_void,
        size_of::<SnapshotCreatorImpl_SerializableContext>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_afc6(
    __alloc: *mut allocator_SnapshotData_ptr,
    __first: *mut *mut SnapshotData,
    __last: *mut *mut SnapshotData,
    __result: *mut *mut SnapshotData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_b75e2(__result) as *mut rt::c_void,
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_b75e2(__first) as *const rt::c_void,
        size_of::<*mut SnapshotData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7114(
    __alloc: *mut allocator_SourcePositionInfo,
    __first: *mut SourcePositionInfo,
    __last: *mut SourcePositionInfo,
    __result: *mut SourcePositionInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourcePositionInfo(__result) as *mut rt::c_void,
        __to_address_SourcePositionInfo(__first) as *const rt::c_void,
        size_of::<SourcePositionInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7e52(
    __alloc: *mut allocator_SourcePositionTuple,
    __first: *mut SourcePositionTable_SourcePositionTuple,
    __last: *mut SourcePositionTable_SourcePositionTuple,
    __result: *mut SourcePositionTable_SourcePositionTuple,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourcePositionTuple(__result) as *mut rt::c_void,
        __to_address_SourcePositionTuple(__first) as *const rt::c_void,
        size_of::<SourcePositionTable_SourcePositionTuple>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a88d(
    __alloc: *mut allocator_SourceScopeInfo,
    __first: *mut SourceScopeInfo,
    __last: *mut SourceScopeInfo,
    __result: *mut SourceScopeInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourceScopeInfo(__result) as *mut rt::c_void,
        __to_address_SourceScopeInfo(__first) as *const rt::c_void,
        size_of::<SourceScopeInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6f8b(
    __alloc: *mut allocator_SourceScopeUse,
    __first: *mut SourceScopeUse,
    __last: *mut SourceScopeUse,
    __result: *mut SourceScopeUse,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourceScopeUse(__result) as *mut rt::c_void,
        __to_address_SourceScopeUse(__first) as *const rt::c_void,
        size_of::<SourceScopeUse>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b4ec(
    __alloc: *mut allocator_ConcurrentMajorSweeper,
    __first: *mut Sweeper_ConcurrentMajorSweeper,
    __last: *mut Sweeper_ConcurrentMajorSweeper,
    __result: *mut Sweeper_ConcurrentMajorSweeper,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ConcurrentMajorSweeper(__result) as *mut rt::c_void,
        __to_address_ConcurrentMajorSweeper(__first) as *const rt::c_void,
        size_of::<Sweeper_ConcurrentMajorSweeper>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5340(
    __alloc: *mut allocator_ConcurrentMinorSweeper,
    __first: *mut Sweeper_ConcurrentMinorSweeper,
    __last: *mut Sweeper_ConcurrentMinorSweeper,
    __result: *mut Sweeper_ConcurrentMinorSweeper,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ConcurrentMinorSweeper(__result) as *mut rt::c_void,
        __to_address_ConcurrentMinorSweeper(__first) as *const rt::c_void,
        size_of::<Sweeper_ConcurrentMinorSweeper>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ff8d(
    __alloc: *mut allocator_Tagged_Context,
    __first: *mut Tagged_Context,
    __last: *mut Tagged_Context,
    __result: *mut Tagged_Context,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_Context(__result) as *mut rt::c_void,
        __to_address_Tagged_Context(__first) as *const rt::c_void,
        size_of::<Tagged_Context>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2c70(
    __alloc: *mut allocator_Tagged_HeapObject,
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_HeapObject(__result) as *mut rt::c_void,
        __to_address_Tagged_HeapObject(__first) as *const rt::c_void,
        size_of::<Tagged_HeapObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_293f(
    __alloc: *mut allocator_Tagged_Object,
    __first: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __result: *mut Tagged_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_Object(__result) as *mut rt::c_void,
        __to_address_Tagged_Object(__first) as *const rt::c_void,
        size_of::<Tagged_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7dfd(
    __alloc: *mut allocator_Tagged_SharedFunctionInfo,
    __first: *mut Tagged_SharedFunctionInfo,
    __last: *mut Tagged_SharedFunctionInfo,
    __result: *mut Tagged_SharedFunctionInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_SharedFunctionInfo(__result) as *mut rt::c_void,
        __to_address_Tagged_SharedFunctionInfo(__first) as *const rt::c_void,
        size_of::<Tagged_SharedFunctionInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4b56(
    __alloc: *mut allocator_Tagged_WeakArrayList,
    __first: *mut Tagged_WeakArrayList,
    __last: *mut Tagged_WeakArrayList,
    __result: *mut Tagged_WeakArrayList,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_WeakArrayList(__result) as *mut rt::c_void,
        __to_address_Tagged_WeakArrayList(__first) as *const rt::c_void,
        size_of::<Tagged_WeakArrayList>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b012(
    __alloc: *mut allocator_TaggedImpl_1_usize,
    __first: *mut TaggedImpl_1_usize,
    __last: *mut TaggedImpl_1_usize,
    __result: *mut TaggedImpl_1_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TaggedImpl_1_usize(__result) as *mut rt::c_void,
        __to_address_TaggedImpl_1_usize(__first) as *const rt::c_void,
        size_of::<TaggedImpl_1_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1834(
    __alloc: *mut allocator_TracedNodeBlock_ptr,
    __first: *mut *mut TracedNodeBlock,
    __last: *mut *mut TracedNodeBlock,
    __result: *mut *mut TracedNodeBlock,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TracedNodeBlock_ptr(__result) as *mut rt::c_void,
        __to_address_TracedNodeBlock_ptr(__first) as *const rt::c_void,
        size_of::<*mut TracedNodeBlock>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_iterator_iterator_ptr(
    __alloc: *mut allocator_iterator,
    __first: *mut TranslatedFrame_iterator,
    __last: *mut TranslatedFrame_iterator,
    __result: *mut TranslatedFrame_iterator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_iterator(__result) as *mut rt::c_void,
        __to_address_iterator(__first) as *const rt::c_void,
        size_of::<TranslatedFrame_iterator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c4ce(
    __alloc: *mut allocator_ObjectPosition,
    __first: *mut TranslatedState_ObjectPosition,
    __last: *mut TranslatedState_ObjectPosition,
    __result: *mut TranslatedState_ObjectPosition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectPosition(__result) as *mut rt::c_void,
        __to_address_ObjectPosition(__first) as *const rt::c_void,
        size_of::<TranslatedState_ObjectPosition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2748(
    __alloc: *mut allocator_TrustedPointerTableEntry_ptr,
    __first: *mut *mut TrustedPointerTableEntry,
    __last: *mut *mut TrustedPointerTableEntry,
    __result: *mut *mut TrustedPointerTableEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TrustedPointerTableEntry_ptr(__result) as *mut rt::c_void,
        __to_address_TrustedPointerTableEntry_ptr(__first) as *const rt::c_void,
        size_of::<*mut TrustedPointerTableEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7e69(
    __alloc: *mut allocator_TypedSlot,
    __first: *mut TypedSlots_TypedSlot,
    __last: *mut TypedSlots_TypedSlot,
    __result: *mut TypedSlots_TypedSlot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypedSlot(__result) as *mut rt::c_void,
        __to_address_TypedSlot(__first) as *const rt::c_void,
        size_of::<TypedSlots_TypedSlot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_d6650(
    __alloc: *mut __Cr_allocator_Chunk_1ecb3,
    __first: *mut Utf8ExternalStreamingStream_Chunk,
    __last: *mut Utf8ExternalStreamingStream_Chunk,
    mut __result: *mut Utf8ExternalStreamingStream_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_d8ae);
        __make_exception_guard_b8eb(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Chunk_8fea3::construct_Chunk_Chunk_0(
                *__alloc,
                __Cr___to_address_Chunk_Chunk_ptr_141_92395(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_d8ae::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_d555(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bebc(
    __alloc: *mut __Cr_allocator_Variable_ptr_3c9eb,
    __first: *mut *mut Variable,
    __last: *mut *mut Variable,
    __result: *mut *mut Variable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7(__result) as *mut rt::c_void,
        __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_b96f7(__first) as *const rt::c_void,
        size_of::<*mut Variable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1fd3(
    __alloc: *mut allocator_VirtualMemory,
    __first: *mut VirtualMemory,
    __last: *mut VirtualMemory,
    mut __result: *mut VirtualMemory,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_969e);
        __make_exception_guard_4472(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e20c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_VirtualMemory::construct_VirtualMemory_VirtualMemory_0(
                *__alloc,
                __to_address_VirtualMemory(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_969e::__complete(&raw mut guard);
        __allocator_destroy_0358(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_007b(
    __alloc: *mut allocator_MarkingItem,
    __first: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __last: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    __result: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MarkingItem(__result) as *mut rt::c_void,
        __to_address_MarkingItem(__first) as *const rt::c_void,
        size_of::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Zone_ptr_Zone_ptr_ptr(
    __alloc: *mut allocator_Zone_ptr,
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __result: *mut *mut Zone,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Zone_ptr(__result) as *mut rt::c_void,
        __to_address_Zone_ptr(__first) as *const rt::c_void,
        size_of::<*mut Zone>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4c93(
    __alloc: *mut allocator_BaselineCompilerTask,
    __first: *mut BaselineCompilerTask,
    __last: *mut BaselineCompilerTask,
    __result: *mut BaselineCompilerTask,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BaselineCompilerTask(__result) as *mut rt::c_void,
        __to_address_BaselineCompilerTask(__first) as *const rt::c_void,
        size_of::<BaselineCompilerTask>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1faa(
    __alloc: *mut __Cr_allocator_BasicBlock_ptr_573b6,
    __first: *mut *mut crate::src::compiler::schedule::BasicBlock,
    __last: *mut *mut crate::src::compiler::schedule::BasicBlock,
    __result: *mut *mut crate::src::compiler::schedule::BasicBlock,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_ef8f3(__result) as *mut rt::c_void,
        __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_ef8f3(__first) as *const rt::c_void,
        size_of::<*mut crate::src::compiler::schedule::BasicBlock>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5c0d(
    __alloc: *mut allocator_aa64,
    __first: *mut *mut CodeAssemblerExceptionHandlerLabel,
    __last: *mut *mut CodeAssemblerExceptionHandlerLabel,
    __result: *mut *mut CodeAssemblerExceptionHandlerLabel,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_25a6(__result) as *mut rt::c_void,
        __to_address_25a6(__first) as *const rt::c_void,
        size_of::<*mut CodeAssemblerExceptionHandlerLabel>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Edge_Edge_ptr_allocator_Edge_ref_Edge_ptr_Edge_ptr_Edge_ptr_4_60e47(
    __alloc: *mut __Cr_allocator_Edge_0b36a,
    __first: *mut Edge,
    __last: *mut Edge,
    __result: *mut Edge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Edge_Edge_ptr_141_b0d5f(__result) as *mut rt::c_void,
        __Cr___to_address_Edge_Edge_ptr_141_b0d5f(__first) as *const rt::c_void,
        size_of::<Edge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_df6d(
    __alloc: *mut allocator_MoveOperands_ptr,
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __result: *mut *mut MoveOperands,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MoveOperands_ptr(__result) as *mut rt::c_void,
        __to_address_MoveOperands_ptr(__first) as *const rt::c_void,
        size_of::<*mut MoveOperands>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_32c79(
    __alloc: *mut __Cr_allocator_Node_ptr_7b282,
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__result) as *mut rt::c_void,
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__first) as *const rt::c_void,
        size_of::<*mut Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5b59(
    __alloc: *mut allocator_StatsScope_ptr,
    __first: *mut *mut ZoneStats_StatsScope,
    __last: *mut *mut ZoneStats_StatsScope,
    __result: *mut *mut ZoneStats_StatsScope,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StatsScope_ptr(__result) as *mut rt::c_void,
        __to_address_StatsScope_ptr(__first) as *const rt::c_void,
        size_of::<*mut ZoneStats_StatsScope>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ed09(
    __alloc: *mut allocator_GeneratorSplitEdge,
    __first: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
    __last: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
    __result: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_GeneratorSplitEdge(__result) as *mut rt::c_void,
        __to_address_GeneratorSplitEdge(__first) as *const rt::c_void,
        size_of::<GraphBuildingNodeProcessor_GeneratorSplitEdge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ff7a(
    __alloc: *mut __Cr_allocator_BasicBlock_ptr_c2c1c,
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __result: *mut *mut BasicBlock,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(__result) as *mut rt::c_void,
        __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(__first) as *const rt::c_void,
        size_of::<*mut BasicBlock>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bd50(
    __alloc: *mut allocator_DeferredCodeInfo_ptr,
    __first: *mut *mut DeferredCodeInfo,
    __last: *mut *mut DeferredCodeInfo,
    __result: *mut *mut DeferredCodeInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DeferredCodeInfo_ptr(__result) as *mut rt::c_void,
        __to_address_DeferredCodeInfo_ptr(__first) as *const rt::c_void,
        size_of::<*mut DeferredCodeInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ae53(
    __alloc: *mut allocator_EagerDeoptInfo_ptr,
    __first: *mut *mut EagerDeoptInfo,
    __last: *mut *mut EagerDeoptInfo,
    __result: *mut *mut EagerDeoptInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EagerDeoptInfo_ptr(__result) as *mut rt::c_void,
        __to_address_EagerDeoptInfo_ptr(__first) as *const rt::c_void,
        size_of::<*mut EagerDeoptInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_108e(
    __alloc: *mut allocator_StackEntry,
    __first: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
    __last: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
    __result: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StackEntry(__result) as *mut rt::c_void,
        __to_address_StackEntry(__first) as *const rt::c_void,
        size_of::<HAMT_ValueNode_ptr_Range_Iterator__StackEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fdd2(
    __alloc: *mut allocator_LazyDeoptInfo_ptr,
    __first: *mut *mut LazyDeoptInfo,
    __last: *mut *mut LazyDeoptInfo,
    __result: *mut *mut LazyDeoptInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LazyDeoptInfo_ptr(__result) as *mut rt::c_void,
        __to_address_LazyDeoptInfo_ptr(__first) as *const rt::c_void,
        size_of::<*mut LazyDeoptInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d6a2(
    __alloc: *mut allocator_LoopUsedNodes,
    __first: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    mut __result: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fadc);
        __make_exception_guard_8b37(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_362c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_LoopUsedNodes::construct_LoopUsedNodes_LoopUsedNodes_0(
                *__alloc,
                __to_address_LoopUsedNodes(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fadc::__complete(&raw mut guard);
        __allocator_destroy_9aaa(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_1bfa7(
    __alloc: *mut __Cr_allocator_Node_ptr_44b5c,
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __result: *mut *mut crate::src::maglev::maglev_ir::Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(__result) as *mut rt::c_void,
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(__first) as *const rt::c_void,
        size_of::<*mut crate::src::maglev::maglev_ir::Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b5c(
    __alloc: *mut allocator_NodeBase_ptr,
    __first: *mut *mut NodeBase,
    __last: *mut *mut NodeBase,
    __result: *mut *mut NodeBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NodeBase_ptr(__result) as *mut rt::c_void,
        __to_address_NodeBase_ptr(__first) as *const rt::c_void,
        size_of::<*mut NodeBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_af0c(
    __alloc: *mut allocator_SpillSlotInfo,
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __result: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SpillSlotInfo(__result) as *mut rt::c_void,
        __to_address_SpillSlotInfo(__first) as *const rt::c_void,
        size_of::<StraightForwardRegisterAllocator_SpillSlotInfo>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3956(
    __alloc: *mut allocator_VirtualObject_ptr,
    __first: *mut *mut VirtualObject,
    __last: *mut *mut VirtualObject,
    __result: *mut *mut VirtualObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_VirtualObject_ptr(__result) as *mut rt::c_void,
        __to_address_VirtualObject_ptr(__first) as *const rt::c_void,
        size_of::<*mut VirtualObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bf89(
    __alloc: *mut allocator_BytecodeArgument,
    __first: *mut BytecodeArgument,
    __last: *mut BytecodeArgument,
    __result: *mut BytecodeArgument,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BytecodeArgument(__result) as *mut rt::c_void,
        __to_address_BytecodeArgument(__first) as *const rt::c_void,
        size_of::<BytecodeArgument>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1936(
    __alloc: *mut allocator_BytecodeArgumentCheck,
    __first: *mut BytecodeArgumentCheck,
    __last: *mut BytecodeArgumentCheck,
    __result: *mut BytecodeArgumentCheck,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BytecodeArgumentCheck(__result) as *mut rt::c_void,
        __to_address_BytecodeArgumentCheck(__first) as *const rt::c_void,
        size_of::<BytecodeArgumentCheck>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3d6d(
    __alloc: *mut allocator_BytecodeArgumentMapping,
    __first: *mut BytecodeArgumentMapping,
    __last: *mut BytecodeArgumentMapping,
    __result: *mut BytecodeArgumentMapping,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BytecodeArgumentMapping(__result) as *mut rt::c_void,
        __to_address_BytecodeArgumentMapping(__first) as *const rt::c_void,
        size_of::<BytecodeArgumentMapping>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_BigUnit_BigUnit_ptr(
    __alloc: *mut allocator_BigUnit,
    __first: *mut CompilationUnitQueues_BigUnit,
    __last: *mut CompilationUnitQueues_BigUnit,
    __result: *mut CompilationUnitQueues_BigUnit,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BigUnit(__result) as *mut rt::c_void,
        __to_address_BigUnit(__first) as *const rt::c_void,
        size_of::<CompilationUnitQueues_BigUnit>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8195(
    __alloc: *mut allocator_NonblockingPriorityUnit,
    __first: *mut CompilationUnitQueues_NonblockingPriorityUnit,
    __last: *mut CompilationUnitQueues_NonblockingPriorityUnit,
    __result: *mut CompilationUnitQueues_NonblockingPriorityUnit,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NonblockingPriorityUnit(__result) as *mut rt::c_void,
        __to_address_NonblockingPriorityUnit(__first) as *const rt::c_void,
        size_of::<CompilationUnitQueues_NonblockingPriorityUnit>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f73c(
    __alloc: *mut allocator_EntryBuilder,
    __first: *mut DebugSideTableBuilder_EntryBuilder,
    __last: *mut DebugSideTableBuilder_EntryBuilder,
    mut __result: *mut DebugSideTableBuilder_EntryBuilder,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f733);
        __make_exception_guard_d89d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dd4f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_EntryBuilder::construct_EntryBuilder_EntryBuilder_0(
                *__alloc,
                __to_address_EntryBuilder(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f733::__complete(&raw mut guard);
        __allocator_destroy_06ea(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_785f(
    __alloc: *mut allocator_WeakScriptHandle,
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    mut __result: *mut WeakScriptHandle,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6ffd);
        __make_exception_guard_d269(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9405::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_WeakScriptHandle::construct_WeakScriptHandle_69a7(
                *__alloc,
                __to_address_WeakScriptHandle(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6ffd::__complete(&raw mut guard);
        __allocator_destroy_c882(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_NameMap_NameMap_ptr(
    __alloc: *mut allocator_NameMap,
    __first: *mut NameMap,
    __last: *mut NameMap,
    mut __result: *mut NameMap,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c52f);
        __make_exception_guard_91b4(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_NameMap::construct_NameMap_NameMap_0(
                *__alloc,
                __to_address_NameMap(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c52f::__complete(&raw mut guard);
        __allocator_destroy_a938(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4180(
    __alloc: *mut allocator_CanonicalTypeIndex,
    __first: *mut CanonicalTypeIndex,
    __last: *mut CanonicalTypeIndex,
    __result: *mut CanonicalTypeIndex,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CanonicalTypeIndex(__result) as *mut rt::c_void,
        __to_address_CanonicalTypeIndex(__first) as *const rt::c_void,
        size_of::<CanonicalTypeIndex>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_67e7(
    __alloc: *mut allocator_CustomSectionOffset,
    __first: *mut CustomSectionOffset,
    __last: *mut CustomSectionOffset,
    __result: *mut CustomSectionOffset,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CustomSectionOffset(__result) as *mut rt::c_void,
        __to_address_CustomSectionOffset(__first) as *const rt::c_void,
        size_of::<CustomSectionOffset>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e7f2(
    __alloc: *mut allocator_CachedDebuggingCode,
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c8e0);
        __make_exception_guard_b7ca(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e708::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CachedDebuggingCode::construct_3108(
                *__alloc,
                __to_address_CachedDebuggingCode(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c8e0::__complete(&raw mut guard);
        __allocator_destroy_455e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Value_Value_ptr(
    __alloc: *mut __Cr_allocator_Value_dfcb7,
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Value_Value_ptr_141_8056b(__result) as *mut rt::c_void,
        __Cr___to_address_Value_Value_ptr_141_8056b(__first) as *const rt::c_void,
        size_of::<DebugSideTable_Entry_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Entry_Entry_ptr_allocator_Entry_ref_Entry_ptr_Entry_ptr_Entry_p_0a5b6(
    __alloc: *mut __Cr_allocator_Entry_6c963,
    __first: *mut DebugSideTable_Entry,
    __last: *mut DebugSideTable_Entry,
    mut __result: *mut DebugSideTable_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_390d);
        __make_exception_guard_0d96(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Entry_384f0::construct_Entry_Entry_0(
                *__alloc,
                __Cr___to_address_Entry_Entry_ptr_141_2b1d2(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_390d::__complete(&raw mut guard);
        __allocator_destroy_allocator_Entry_ff4c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4e58(
    __alloc: *mut allocator_DeserializationUnit,
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    mut __result: *mut DeserializationUnit,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_47ca);
        __make_exception_guard_c69d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_25e3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DeserializationUnit::construct_4ce1(
                *__alloc,
                __to_address_DeserializationUnit(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_47ca::__complete(&raw mut guard);
        __allocator_destroy_30dd(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d4d5(
    __alloc: *mut allocator_GlobalTraceEntry,
    __first: *mut GlobalTraceEntry,
    __last: *mut GlobalTraceEntry,
    __result: *mut GlobalTraceEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_GlobalTraceEntry(__result) as *mut rt::c_void,
        __to_address_GlobalTraceEntry(__first) as *const rt::c_void,
        size_of::<GlobalTraceEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4d8a(
    __alloc: *mut allocator_InliningTree_ptr,
    __first: *mut *mut InliningTree,
    __last: *mut *mut InliningTree,
    __result: *mut *mut InliningTree,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_InliningTree_ptr(__result) as *mut rt::c_void,
        __to_address_InliningTree_ptr(__first) as *const rt::c_void,
        size_of::<*mut InliningTree>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3841(
    __alloc: *mut allocator_LabelInfo,
    __first: *mut LabelInfo,
    __last: *mut LabelInfo,
    __result: *mut LabelInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LabelInfo(__result) as *mut rt::c_void,
        __to_address_LabelInfo(__first) as *const rt::c_void,
        size_of::<LabelInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_afbd(
    __alloc: *mut allocator_MemoryTraceEntry,
    __first: *mut MemoryTraceEntry,
    __last: *mut MemoryTraceEntry,
    __result: *mut MemoryTraceEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MemoryTraceEntry(__result) as *mut rt::c_void,
        __to_address_MemoryTraceEntry(__first) as *const rt::c_void,
        size_of::<MemoryTraceEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3900(
    __alloc: *mut allocator_ModuleTypeIndex,
    __first: *mut ModuleTypeIndex,
    __last: *mut ModuleTypeIndex,
    __result: *mut ModuleTypeIndex,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ModuleTypeIndex(__result) as *mut rt::c_void,
        __to_address_ModuleTypeIndex(__first) as *const rt::c_void,
        size_of::<ModuleTypeIndex>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Line_Line_ptr(
    __alloc: *mut allocator_Line,
    __first: *mut MultiLineStringBuilder_Line,
    __last: *mut MultiLineStringBuilder_Line,
    __result: *mut MultiLineStringBuilder_Line,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Line(__result) as *mut rt::c_void,
        __to_address_Line(__first) as *const rt::c_void,
        size_of::<MultiLineStringBuilder_Line>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4d98(
    __alloc: *mut allocator_CodeSpaceData,
    __first: *mut NativeModule_CodeSpaceData,
    __last: *mut NativeModule_CodeSpaceData,
    __result: *mut NativeModule_CodeSpaceData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CodeSpaceData(__result) as *mut rt::c_void,
        __to_address_CodeSpaceData(__first) as *const rt::c_void,
        size_of::<NativeModule_CodeSpaceData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_RecGroup_RecGroup_ptr(
    __alloc: *mut allocator_RecGroup,
    __first: *mut OffsetsProvider_RecGroup,
    __last: *mut OffsetsProvider_RecGroup,
    __result: *mut OffsetsProvider_RecGroup,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RecGroup(__result) as *mut rt::c_void,
        __to_address_RecGroup(__first) as *const rt::c_void,
        size_of::<OffsetsProvider_RecGroup>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_672f(
    __alloc: *mut allocator_RefTypeKind,
    __first: *mut RefTypeKind,
    __last: *mut RefTypeKind,
    __result: *mut RefTypeKind,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RefTypeKind(__result) as *mut rt::c_void,
        __to_address_RefTypeKind(__first) as *const rt::c_void,
        size_of::<RefTypeKind>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f6e2(
    __alloc: *mut allocator_TypeDefinition,
    __first: *mut TypeDefinition,
    __last: *mut TypeDefinition,
    __result: *mut TypeDefinition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypeDefinition(__result) as *mut rt::c_void,
        __to_address_TypeDefinition(__first) as *const rt::c_void,
        size_of::<TypeDefinition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_45c2(
    __alloc: *mut allocator_UnpublishedWasmCode,
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    mut __result: *mut UnpublishedWasmCode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6a3e);
        __make_exception_guard_f2dd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e867::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_UnpublishedWasmCode::construct_a0cd(
                *__alloc,
                __to_address_UnpublishedWasmCode(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6a3e::__complete(&raw mut guard);
        __allocator_destroy_4381(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0443(
    __alloc: *mut allocator_ValueType,
    __first: *mut ValueType,
    __last: *mut ValueType,
    __result: *mut ValueType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ValueType(__result) as *mut rt::c_void,
        __to_address_ValueType(__first) as *const rt::c_void,
        size_of::<ValueType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_693a(
    __alloc: *mut allocator_WasmCode_ptr,
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmCode_ptr(__result) as *mut rt::c_void,
        __to_address_WasmCode_ptr(__first) as *const rt::c_void,
        size_of::<*mut WasmCode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a35c(
    __alloc: *mut allocator_WasmCompilationResult,
    __first: *mut WasmCompilationResult,
    __last: *mut WasmCompilationResult,
    mut __result: *mut WasmCompilationResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2107);
        __make_exception_guard_e54b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b8e0::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_WasmCompilationResult::construct_1e72(
                *__alloc,
                __to_address_WasmCompilationResult(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2107::__complete(&raw mut guard);
        __allocator_destroy_a797(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ff5f(
    __alloc: *mut allocator_WasmCompilationUnit,
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmCompilationUnit(__result) as *mut rt::c_void,
        __to_address_WasmCompilationUnit(__first) as *const rt::c_void,
        size_of::<WasmCompilationUnit>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7202(
    __alloc: *mut allocator_WasmDataSegment,
    __first: *mut WasmDataSegment,
    __last: *mut WasmDataSegment,
    __result: *mut WasmDataSegment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmDataSegment(__result) as *mut rt::c_void,
        __to_address_WasmDataSegment(__first) as *const rt::c_void,
        size_of::<WasmDataSegment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0238(
    __alloc: *mut allocator_WasmElemSegment,
    __first: *mut WasmElemSegment,
    __last: *mut WasmElemSegment,
    __result: *mut WasmElemSegment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmElemSegment(__result) as *mut rt::c_void,
        __to_address_WasmElemSegment(__first) as *const rt::c_void,
        size_of::<WasmElemSegment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a274(
    __alloc: *mut allocator_WasmExport,
    __first: *mut WasmExport,
    __last: *mut WasmExport,
    __result: *mut WasmExport,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmExport(__result) as *mut rt::c_void,
        __to_address_WasmExport(__first) as *const rt::c_void,
        size_of::<WasmExport>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6f0e(
    __alloc: *mut allocator_WasmFunction,
    __first: *mut WasmFunction,
    __last: *mut WasmFunction,
    __result: *mut WasmFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmFunction(__result) as *mut rt::c_void,
        __to_address_WasmFunction(__first) as *const rt::c_void,
        size_of::<WasmFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4204(
    __alloc: *mut allocator_WasmFunctionBuilder_ptr,
    __first: *mut *mut WasmFunctionBuilder,
    __last: *mut *mut WasmFunctionBuilder,
    __result: *mut *mut WasmFunctionBuilder,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmFunctionBuilder_ptr(__result) as *mut rt::c_void,
        __to_address_WasmFunctionBuilder_ptr(__first) as *const rt::c_void,
        size_of::<*mut WasmFunctionBuilder>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_05e8(
    __alloc: *mut allocator_WasmGlobal,
    __first: *mut WasmGlobal,
    __last: *mut WasmGlobal,
    __result: *mut WasmGlobal,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmGlobal(__result) as *mut rt::c_void,
        __to_address_WasmGlobal(__first) as *const rt::c_void,
        size_of::<WasmGlobal>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cadf(
    __alloc: *mut allocator_WasmImport,
    __first: *mut WasmImport,
    __last: *mut WasmImport,
    __result: *mut WasmImport,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmImport(__result) as *mut rt::c_void,
        __to_address_WasmImport(__first) as *const rt::c_void,
        size_of::<WasmImport>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e0e2(
    __alloc: *mut allocator_WasmInitExpr,
    __first: *mut WasmInitExpr,
    __last: *mut WasmInitExpr,
    __result: *mut WasmInitExpr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmInitExpr(__result) as *mut rt::c_void,
        __to_address_WasmInitExpr(__first) as *const rt::c_void,
        size_of::<WasmInitExpr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0d18(
    __alloc: *mut allocator_WasmMemory,
    __first: *mut WasmMemory,
    __last: *mut WasmMemory,
    __result: *mut WasmMemory,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmMemory(__result) as *mut rt::c_void,
        __to_address_WasmMemory(__first) as *const rt::c_void,
        size_of::<WasmMemory>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d339(
    __alloc: *mut allocator_WasmStringRefLiteral,
    __first: *mut WasmStringRefLiteral,
    __last: *mut WasmStringRefLiteral,
    __result: *mut WasmStringRefLiteral,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmStringRefLiteral(__result) as *mut rt::c_void,
        __to_address_WasmStringRefLiteral(__first) as *const rt::c_void,
        size_of::<WasmStringRefLiteral>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6325(
    __alloc: *mut allocator_WasmTable,
    __first: *mut WasmTable,
    __last: *mut WasmTable,
    __result: *mut WasmTable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmTable(__result) as *mut rt::c_void,
        __to_address_WasmTable(__first) as *const rt::c_void,
        size_of::<WasmTable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_WasmTag_WasmTag_ptr(
    __alloc: *mut allocator_WasmTag,
    __first: *mut WasmTag,
    __last: *mut WasmTag,
    __result: *mut WasmTag,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmTag(__result) as *mut rt::c_void,
        __to_address_WasmTag(__first) as *const rt::c_void,
        size_of::<WasmTag>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a00d(
    __alloc: *mut allocator_WellKnownImport,
    __first: *mut WellKnownImport,
    __last: *mut WellKnownImport,
    __result: *mut WellKnownImport,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WellKnownImport(__result) as *mut rt::c_void,
        __to_address_WellKnownImport(__first) as *const rt::c_void,
        size_of::<WellKnownImport>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_412a(
    __alloc: *mut allocator_WireBytesRef,
    __first: *mut WireBytesRef,
    __last: *mut WireBytesRef,
    __result: *mut WireBytesRef,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WireBytesRef(__result) as *mut rt::c_void,
        __to_address_WireBytesRef(__first) as *const rt::c_void,
        size_of::<WireBytesRef>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_24ff(
    __alloc: *mut allocator_ExportData,
    __first: *mut ExportData,
    __last: *mut ExportData,
    mut __result: *mut ExportData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3dec);
        __make_exception_guard_785d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5dbb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ExportData::construct_ExportData_ExportData_0(
                *__alloc,
                __to_address_ExportData(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3dec::__complete(&raw mut guard);
        __allocator_destroy_6829(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9584(
    __alloc: *mut allocator_f089,
    __first: *mut GarbageCollectionFullMainThreadIncrementalMark,
    __last: *mut GarbageCollectionFullMainThreadIncrementalMark,
    __result: *mut GarbageCollectionFullMainThreadIncrementalMark,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_a20a(__result) as *mut rt::c_void,
        __to_address_a20a(__first) as *const rt::c_void,
        size_of::<GarbageCollectionFullMainThreadIncrementalMark>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dddf(
    __alloc: *mut allocator_27b1,
    __first: *mut GarbageCollectionFullMainThreadIncrementalSweep,
    __last: *mut GarbageCollectionFullMainThreadIncrementalSweep,
    __result: *mut GarbageCollectionFullMainThreadIncrementalSweep,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_8f36(__result) as *mut rt::c_void,
        __to_address_8f36(__first) as *const rt::c_void,
        size_of::<GarbageCollectionFullMainThreadIncrementalSweep>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c868(
    __alloc: *mut allocator_DelayedEntry,
    __first: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __last: *mut DefaultForegroundTaskRunner_DelayedEntry,
    mut __result: *mut DefaultForegroundTaskRunner_DelayedEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c0d2);
        __make_exception_guard_0e5f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ae76::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DelayedEntry::construct_DelayedEntry_DelayedEntry_0(
                *__alloc,
                __to_address_DelayedEntry(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c0d2::__complete(&raw mut guard);
        __allocator_destroy_083f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ffdb(
    __alloc: *mut allocator_WorkerThread_ptr,
    __first: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    __last: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    __result: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WorkerThread_ptr(__result) as *mut rt::c_void,
        __to_address_WorkerThread_ptr(__first) as *const rt::c_void,
        size_of::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9db2(
    __alloc: *mut allocator_Sampler_ptr,
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __result: *mut *mut Sampler,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Sampler_ptr(__result) as *mut rt::c_void,
        __to_address_Sampler_ptr(__first) as *const rt::c_void,
        size_of::<*mut Sampler>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Segment_Segment_ptr_allocator_Segment_ref_Segment_ptr_Segment_ptr_S_8ed71(
    __alloc: *mut __Cr_allocator_Segment_d2fd7,
    __first: *mut ErrorSupport_Segment,
    __last: *mut ErrorSupport_Segment,
    __result: *mut ErrorSupport_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Segment_Segment_ptr_141_3c0c2(__result) as *mut rt::c_void,
        __Cr___to_address_Segment_Segment_ptr_141_3c0c2(__first) as *const rt::c_void,
        size_of::<ErrorSupport_Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f0c5(
    __alloc: *mut allocator_EnvelopeEncoder,
    __first: *mut EnvelopeEncoder,
    __last: *mut EnvelopeEncoder,
    __result: *mut EnvelopeEncoder,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EnvelopeEncoder(__result) as *mut rt::c_void,
        __to_address_EnvelopeEncoder(__first) as *const rt::c_void,
        size_of::<EnvelopeEncoder>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7f3b(
    __alloc: *mut allocator_EntryMirror,
    __first: *mut EntryMirror,
    __last: *mut EntryMirror,
    mut __result: *mut EntryMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e8f6);
        __make_exception_guard_a24e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_42b3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_EntryMirror::construct_EntryMirror_EntryMirror_0(
                *__alloc,
                __to_address_EntryMirror(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e8f6::__complete(&raw mut guard);
        __allocator_destroy_f511(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1047(
    __alloc: *mut allocator_DisassemblyChunk,
    __first: *mut DisassemblyChunk,
    __last: *mut DisassemblyChunk,
    mut __result: *mut DisassemblyChunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_bf9c);
        __make_exception_guard_adf3(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a9c7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DisassemblyChunk::construct_DisassemblyChunk_0002(
                *__alloc,
                __to_address_DisassemblyChunk(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_bf9c::__complete(&raw mut guard);
        __allocator_destroy_6f8c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8967(
    __alloc: *mut allocator_InternalPropertyMirror,
    __first: *mut InternalPropertyMirror,
    __last: *mut InternalPropertyMirror,
    mut __result: *mut InternalPropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_305e);
        __make_exception_guard_497d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b52f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_InternalPropertyMirror::construct_1220(
                *__alloc,
                __to_address_InternalPropertyMirror(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_305e::__complete(&raw mut guard);
        __allocator_destroy_ab7d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bc23(
    __alloc: *mut allocator_PrivatePropertyMirror,
    __first: *mut PrivatePropertyMirror,
    __last: *mut PrivatePropertyMirror,
    mut __result: *mut PrivatePropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_21f9);
        __make_exception_guard_be14(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_84db::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PrivatePropertyMirror::construct_41d2(
                *__alloc,
                __to_address_PrivatePropertyMirror(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_21f9::__complete(&raw mut guard);
        __allocator_destroy_386a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_23ab(
    __alloc: *mut allocator_PropertyMirror,
    __first: *mut PropertyMirror,
    __last: *mut PropertyMirror,
    mut __result: *mut PropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e5c4);
        __make_exception_guard_3025(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f265::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PropertyMirror::construct_PropertyMirror_PropertyMirror_0(
                *__alloc,
                __to_address_PropertyMirror(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e5c4::__complete(&raw mut guard);
        __allocator_destroy_874b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_String16_String16_ptr(
    __alloc: *mut allocator_String16,
    __first: *mut String16,
    __last: *mut String16,
    mut __result: *mut String16,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a98e);
        __make_exception_guard_b168(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_String16::construct_String16_String16_0(
                *__alloc,
                __to_address_String16(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a98e::__complete(&raw mut guard);
        __allocator_destroy_201a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7e64(
    __alloc: *mut allocator_HeapSnapshotTask_ptr,
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __result: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapSnapshotTask_ptr(__result) as *mut rt::c_void,
        __to_address_HeapSnapshotTask_ptr(__first) as *const rt::c_void,
        size_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3144(
    __alloc: *mut allocator_ProfileDescriptor,
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    mut __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_45b9);
        __make_exception_guard_29ef(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_28cc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ProfileDescriptor::construct_071e(
                *__alloc,
                __to_address_ProfileDescriptor(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_45b9::__complete(&raw mut guard);
        __allocator_destroy_5394(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_11d5(
    __alloc: *mut allocator_V8StackFrame,
    __first: *mut V8StackFrame,
    __last: *mut V8StackFrame,
    __result: *mut V8StackFrame,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_V8StackFrame(__result) as *mut rt::c_void,
        __to_address_V8StackFrame(__first) as *const rt::c_void,
        size_of::<V8StackFrame>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_012f(
    __alloc: *mut allocator_V8StackTraceId,
    __first: *mut V8StackTraceId,
    __last: *mut V8StackTraceId,
    mut __result: *mut V8StackTraceId,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c7d1);
        __make_exception_guard_aee1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e4d4::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_V8StackTraceId::construct_V8StackTraceId_V8StackTraceId_0(
                *__alloc,
                __to_address_V8StackTraceId(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c7d1::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3a0c(
    __alloc: *mut allocator_ContainerState,
    __first: *mut ValueParserHandler_ContainerState,
    __last: *mut ValueParserHandler_ContainerState,
    __result: *mut ValueParserHandler_ContainerState,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ContainerState(__result) as *mut rt::c_void,
        __to_address_ContainerState(__first) as *const rt::c_void,
        size_of::<ValueParserHandler_ContainerState>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_60b2(
    __alloc: *mut allocator_DictionaryValue_ptr,
    __first: *mut *mut DictionaryValue,
    __last: *mut *mut DictionaryValue,
    __result: *mut *mut DictionaryValue,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DictionaryValue_ptr(__result) as *mut rt::c_void,
        __to_address_DictionaryValue_ptr(__first) as *const rt::c_void,
        size_of::<*mut DictionaryValue>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_fn_fn_ptr(
    __alloc: *mut allocator_fn,
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_fn(__result) as *mut rt::c_void,
        __to_address_fn(__first) as *const rt::c_void,
        size_of::<Option<unsafe fn(*mut Isolate)>>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_void_ptr_void_ptr_ptr(
    __alloc: *mut allocator_void_ptr,
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_void_ptr(__result) as *mut rt::c_void,
        __to_address_void_ptr(__first) as *const rt::c_void,
        size_of::<*mut rt::c_void>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a629(
    __alloc: *mut StrongRootAllocator_usize,
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_usize(__result) as *mut rt::c_void,
        __to_address_usize(__first) as *const rt::c_void,
        size_of::<usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

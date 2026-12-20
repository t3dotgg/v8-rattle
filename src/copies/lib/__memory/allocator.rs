// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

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
use crate::lib::__memory::allocator::{
    allocator_28b7, allocator_3095, allocator_3c13, allocator_AlignedType_8, allocator___hash_node_string_void_ptr,
    allocator___tree_node_string_void_ptr, allocator_i8, allocator_pair_string_string, allocator_string,
    allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_3d58, allocator_traits_5304, allocator_traits_5957, allocator_traits_a5a6,
    allocator_traits_allocator_i8, allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
    allocator_traits_eb5f,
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
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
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
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_8788_b8788, __Cr_allocator_traits_allocator_BasicBlock_ptr_ca15d,
    __Cr_allocator_traits_allocator_BasicBlock_ptr_db845, __Cr_allocator_traits_allocator_Block_ptr_47507,
    __Cr_allocator_traits_allocator_Block_ptr_aba34, __Cr_allocator_traits_allocator_BreakLocation_10015,
    __Cr_allocator_traits_allocator_BreakLocation_667f8, __Cr_allocator_traits_allocator_CallbackData_3384d,
    __Cr_allocator_traits_allocator_CallbackData_7ad5d, __Cr_allocator_traits_allocator_Chunk_8fea3,
    __Cr_allocator_traits_allocator_Chunk_96d65, __Cr_allocator_traits_allocator_Chunk_a11ac,
    __Cr_allocator_traits_allocator_Chunk_d3b97, __Cr_allocator_traits_allocator_Declaration_eb981,
    __Cr_allocator_traits_allocator_Declaration_f482b, __Cr_allocator_traits_allocator_DecodedLocalEntry_7bf02,
    __Cr_allocator_traits_allocator_DecodedLocalEntry_843ac, __Cr_allocator_traits_allocator_Edge_6b67f,
    __Cr_allocator_traits_allocator_Edge_751f9, __Cr_allocator_traits_allocator_Entry_384f0,
    __Cr_allocator_traits_allocator_Entry_9f9c3, __Cr_allocator_traits_allocator_Entry_ccb62,
    __Cr_allocator_traits_allocator_Entry_f4d54, __Cr_allocator_traits_allocator_JsonContinuation_050f1,
    __Cr_allocator_traits_allocator_JsonContinuation_29ba2, __Cr_allocator_traits_allocator_LeafNode_ptr_1d24d,
    __Cr_allocator_traits_allocator_LeafNode_ptr_394b3, __Cr_allocator_traits_allocator_LeafNode_ptr_52175,
    __Cr_allocator_traits_allocator_LeafNode_ptr_78135, __Cr_allocator_traits_allocator_LeafNode_ptr_a4485,
    __Cr_allocator_traits_allocator_LeafNode_ptr_fec91, __Cr_allocator_traits_allocator_Node_ptr_08781,
    __Cr_allocator_traits_allocator_Node_ptr_39c0b, __Cr_allocator_traits_allocator_Node_ptr_8c314,
    __Cr_allocator_traits_allocator_Node_ptr_c9102, __Cr_allocator_traits_allocator_NormalPage_ptr_449aa,
    __Cr_allocator_traits_allocator_NormalPage_ptr_9072f, __Cr_allocator_traits_allocator_Segment_35dd3,
    __Cr_allocator_traits_allocator_Segment_38246, __Cr_allocator_traits_allocator_Segment_4c916,
    __Cr_allocator_traits_allocator_Segment_c31ef, __Cr_allocator_traits_allocator_Segment_f6e00,
    __Cr_allocator_traits_allocator_Snapshot_133c3, __Cr_allocator_traits_allocator_Snapshot_dd9ff,
    __Cr_allocator_traits_allocator_State_19e6e, __Cr_allocator_traits_allocator_State_59a1e,
    __Cr_allocator_traits_allocator_State_ptr_08732, __Cr_allocator_traits_allocator_State_ptr_c4cfe,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_26e51, __Cr_allocator_traits_allocator_TreeNodeBase_ptr_2bd66,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_63121, __Cr_allocator_traits_allocator_TreeNodeBase_ptr_ba6dd,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_e2377, __Cr_allocator_traits_allocator_TreeNodeBase_ptr_fb751,
    __Cr_allocator_traits_allocator_Type_38b21, __Cr_allocator_traits_allocator_Type_f2c7b,
    __Cr_allocator_traits_allocator_UnresolvedForwardRef_1b332,
    __Cr_allocator_traits_allocator_UnresolvedForwardRef_9199d, __Cr_allocator_traits_allocator_Value_47d9d,
    __Cr_allocator_traits_allocator_Value_498e4, __Cr_allocator_traits_allocator_Value_76c39,
    __Cr_allocator_traits_allocator_Value_b61f9, __Cr_allocator_traits_allocator_Variable_ptr_d2cea,
    __Cr_allocator_traits_allocator_Variable_ptr_d80cb, __Cr_allocator_traits_allocator_pair_fn_void_ptr_4a339,
    __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f, __Cr_allocator_traits_allocator_pair_fn_void_ptr_ae773,
    __Cr_allocator_traits_allocator_u16_64007, __Cr_allocator_traits_allocator_u16_78224,
    __Cr_allocator_traits_allocator_unique_ptr_CallFrame_9f275,
    __Cr_allocator_traits_allocator_unique_ptr_CallFrame_f42fb,
    __Cr_allocator_traits_allocator_unique_ptr_Domain_b1431, __Cr_allocator_traits_allocator_unique_ptr_Domain_d413a,
    __Cr_allocator_traits_allocator_unique_ptr_SearchMatch_3ddfe,
    __Cr_allocator_traits_allocator_unique_ptr_SearchMatch_4f913, __Cr_allocator_traits_c78f_ac78f,
    __Cr_allocator_traits_c8ea_7c8ea, __Cr_allocator_traits_c8ea_bc8ea, __Cr_allocator_traits_e5b3_4e5b3,
    __Cr_allocator_traits_ec32_9ec32, __Cr_allocator_traits_ec32_bec32, allocator_traits_0051, allocator_traits_006f,
    allocator_traits_0077, allocator_traits_022a, allocator_traits_029d, allocator_traits_02aa, allocator_traits_0383,
    allocator_traits_03df, allocator_traits_0466, allocator_traits_048b, allocator_traits_04e5, allocator_traits_0510,
    allocator_traits_0544, allocator_traits_06af, allocator_traits_0757, allocator_traits_07a9, allocator_traits_07ac,
    allocator_traits_07dc, allocator_traits_082a, allocator_traits_09e2, allocator_traits_09f9, allocator_traits_0a3e,
    allocator_traits_0b44, allocator_traits_0b4c, allocator_traits_0b79, allocator_traits_0b94, allocator_traits_0c17,
    allocator_traits_0c70, allocator_traits_0c82, allocator_traits_0d66, allocator_traits_0dea, allocator_traits_0e09,
    allocator_traits_0e0c, allocator_traits_0ffe, allocator_traits_1005, allocator_traits_1057, allocator_traits_10c1,
    allocator_traits_1147, allocator_traits_11bf, allocator_traits_11ca, allocator_traits_1279, allocator_traits_12dc,
    allocator_traits_142b, allocator_traits_1487, allocator_traits_153a, allocator_traits_15a9, allocator_traits_1635,
    allocator_traits_16d2, allocator_traits_1717, allocator_traits_17b4, allocator_traits_17e8, allocator_traits_18a8,
    allocator_traits_18d5, allocator_traits_193d, allocator_traits_19f4, allocator_traits_19fc, allocator_traits_1a1b,
    allocator_traits_1a64, allocator_traits_1ae1, allocator_traits_1b02, allocator_traits_1b0d, allocator_traits_1d0a,
    allocator_traits_1d49, allocator_traits_1d71, allocator_traits_1dd8, allocator_traits_1de4, allocator_traits_1eda,
    allocator_traits_1f35, allocator_traits_1f4b, allocator_traits_1f99, allocator_traits_2088, allocator_traits_20fe,
    allocator_traits_2102, allocator_traits_2120, allocator_traits_21e2, allocator_traits_2224, allocator_traits_2272,
    allocator_traits_2277, allocator_traits_228a, allocator_traits_2343, allocator_traits_2356, allocator_traits_237e,
    allocator_traits_2462, allocator_traits_24dc, allocator_traits_2567, allocator_traits_25f3, allocator_traits_2712,
    allocator_traits_2750, allocator_traits_2752, allocator_traits_2800, allocator_traits_28f3, allocator_traits_296f,
    allocator_traits_2a7e, allocator_traits_2ae2, allocator_traits_2b02, allocator_traits_2b1f, allocator_traits_2b48,
    allocator_traits_2c55, allocator_traits_2c6f, allocator_traits_2ca2, allocator_traits_2cec, allocator_traits_2d21,
    allocator_traits_2df5, allocator_traits_2e2a, allocator_traits_2e4a, allocator_traits_2f97, allocator_traits_3045,
    allocator_traits_3065, allocator_traits_3089, allocator_traits_30b0, allocator_traits_319e, allocator_traits_3221,
    allocator_traits_3310, allocator_traits_3376, allocator_traits_33cc, allocator_traits_3424, allocator_traits_348f,
    allocator_traits_349a, allocator_traits_34d0, allocator_traits_34d6, allocator_traits_353a, allocator_traits_35e8,
    allocator_traits_360d, allocator_traits_36dc, allocator_traits_3858, allocator_traits_392c, allocator_traits_3936,
    allocator_traits_3a95, allocator_traits_3aa3, allocator_traits_3b84, allocator_traits_3ba8, allocator_traits_3d34,
    allocator_traits_3d37, allocator_traits_3d40, allocator_traits_3d84, allocator_traits_3db0, allocator_traits_3e2e,
    allocator_traits_3e8a, allocator_traits_3ff8, allocator_traits_401f, allocator_traits_40d2, allocator_traits_40d6,
    allocator_traits_4127, allocator_traits_41b3, allocator_traits_41df, allocator_traits_4206, allocator_traits_44ba,
    allocator_traits_4596, allocator_traits_46f9, allocator_traits_4704, allocator_traits_4793, allocator_traits_49ac,
    allocator_traits_49f9, allocator_traits_4a17, allocator_traits_4aa9, allocator_traits_4c2c, allocator_traits_4c57,
    allocator_traits_4d43, allocator_traits_4d59, allocator_traits_4db7, allocator_traits_4e31, allocator_traits_4e60,
    allocator_traits_4ed0, allocator_traits_516f, allocator_traits_51d6, allocator_traits_5399, allocator_traits_5464,
    allocator_traits_5520, allocator_traits_5651, allocator_traits_5732, allocator_traits_57b8, allocator_traits_5855,
    allocator_traits_5876, allocator_traits_5927, allocator_traits_59bc, allocator_traits_5afc, allocator_traits_5bbc,
    allocator_traits_5c90, allocator_traits_5cef, allocator_traits_5d1d, allocator_traits_5d22, allocator_traits_5d80,
    allocator_traits_5f0f, allocator_traits_600f, allocator_traits_6073, allocator_traits_60d5, allocator_traits_6184,
    allocator_traits_623f, allocator_traits_627d, allocator_traits_635b, allocator_traits_641b, allocator_traits_6501,
    allocator_traits_6557, allocator_traits_6564, allocator_traits_658b, allocator_traits_6593, allocator_traits_6604,
    allocator_traits_6658, allocator_traits_6740, allocator_traits_675c, allocator_traits_6807, allocator_traits_6868,
    allocator_traits_68b4, allocator_traits_692c, allocator_traits_6930, allocator_traits_6b3a, allocator_traits_6be6,
    allocator_traits_6c09, allocator_traits_6ccd, allocator_traits_6d92, allocator_traits_6e2e, allocator_traits_6e4a,
    allocator_traits_6ee6, allocator_traits_6f2e, allocator_traits_7029, allocator_traits_70d0, allocator_traits_7124,
    allocator_traits_71cb, allocator_traits_721e, allocator_traits_722c, allocator_traits_72a9, allocator_traits_72c2,
    allocator_traits_73b9, allocator_traits_753a, allocator_traits_755b, allocator_traits_76a6, allocator_traits_7849,
    allocator_traits_78da, allocator_traits_7925, allocator_traits_7a10, allocator_traits_7a1d, allocator_traits_7af6,
    allocator_traits_7b07, allocator_traits_7b17, allocator_traits_7b34, allocator_traits_7b45, allocator_traits_7b50,
    allocator_traits_7c11, allocator_traits_7c12, allocator_traits_7c23, allocator_traits_7cdf, allocator_traits_7d7f,
    allocator_traits_7d86, allocator_traits_7dfd, allocator_traits_7e2f, allocator_traits_7e53, allocator_traits_7eb1,
    allocator_traits_7eb7, allocator_traits_7ec3, allocator_traits_7f37, allocator_traits_8018, allocator_traits_803d,
    allocator_traits_8041, allocator_traits_8054, allocator_traits_80ca, allocator_traits_816a, allocator_traits_8180,
    allocator_traits_81b4, allocator_traits_823f, allocator_traits_82b2, allocator_traits_830d, allocator_traits_8375,
    allocator_traits_8420, allocator_traits_849e, allocator_traits_84b5, allocator_traits_84ec, allocator_traits_85b1,
    allocator_traits_861e, allocator_traits_86eb, allocator_traits_8765, allocator_traits_87ba, allocator_traits_87c5,
    allocator_traits_87d5, allocator_traits_87e1, allocator_traits_88a8, allocator_traits_8972, allocator_traits_8989,
    allocator_traits_89ef, allocator_traits_8a09, allocator_traits_8ac8, allocator_traits_8b37, allocator_traits_8b44,
    allocator_traits_8b60, allocator_traits_8bb7, allocator_traits_8be8, allocator_traits_8c08, allocator_traits_8c30,
    allocator_traits_8cba, allocator_traits_8cd6, allocator_traits_8d0c, allocator_traits_8d6b, allocator_traits_8d9a,
    allocator_traits_8e10, allocator_traits_8e7b, allocator_traits_8f48, allocator_traits_902a, allocator_traits_907b,
    allocator_traits_9109, allocator_traits_9137, allocator_traits_9442, allocator_traits_9505, allocator_traits_958b,
    allocator_traits_9597, allocator_traits_95a7, allocator_traits_95ac, allocator_traits_95f8, allocator_traits_962a,
    allocator_traits_9676, allocator_traits_96a8, allocator_traits_9706, allocator_traits_972c, allocator_traits_972e,
    allocator_traits_97c1, allocator_traits_9904, allocator_traits_993d, allocator_traits_996a, allocator_traits_9a4b,
    allocator_traits_9ad1, allocator_traits_9b9b, allocator_traits_9bf5, allocator_traits_9c1e, allocator_traits_9c2d,
    allocator_traits_9e15, allocator_traits_9e45, allocator_traits_9eba, allocator_traits_9ed3, allocator_traits_9ed7,
    allocator_traits_9fda, allocator_traits_9ff7, allocator_traits_a01d, allocator_traits_a05e, allocator_traits_a0ef,
    allocator_traits_a225, allocator_traits_a320, allocator_traits_a3a6, allocator_traits_a41d, allocator_traits_a512,
    allocator_traits_a51c, allocator_traits_a53d, allocator_traits_a592, allocator_traits_a63a, allocator_traits_a657,
    allocator_traits_a8e2, allocator_traits_a9d3, allocator_traits_aab8, allocator_traits_aad2, allocator_traits_ab02,
    allocator_traits_ab4f, allocator_traits_ab9f, allocator_traits_ac48, allocator_traits_ad46, allocator_traits_adfb,
    allocator_traits_af2b, allocator_traits_allocator_AddressRegion, allocator_traits_allocator_AlignedType_4,
    allocator_traits_allocator_Allocation, allocator_traits_allocator_AllocationObserver_ptr,
    allocator_traits_allocator_BackrefLocation, allocator_traits_allocator_BasePage_ptr,
    allocator_traits_allocator_BaselineCompilerTask, allocator_traits_allocator_BigUnit,
    allocator_traits_allocator_Block, allocator_traits_allocator_Builtin,
    allocator_traits_allocator_BuiltinDensitySlot, allocator_traits_allocator_BuiltinLookupEntry,
    allocator_traits_allocator_BytecodeArgument, allocator_traits_allocator_BytecodeArgumentCheck,
    allocator_traits_allocator_CachedDebuggingCode, allocator_traits_allocator_CachedScript,
    allocator_traits_allocator_CachedScript_ptr, allocator_traits_allocator_CallTarget,
    allocator_traits_allocator_CanonicalTypeIndex, allocator_traits_allocator_Case,
    allocator_traits_allocator_CaseInfo, allocator_traits_allocator_CharacterRange,
    allocator_traits_allocator_Cluster_ptr, allocator_traits_allocator_CodeCommentEntry,
    allocator_traits_allocator_CodeEntryAndPosition, allocator_traits_allocator_CodeEntry_ptr,
    allocator_traits_allocator_CodeSpaceData, allocator_traits_allocator_CompiledWasmModule,
    allocator_traits_allocator_ConcurrentMajorSweeper, allocator_traits_allocator_ConcurrentMinorSweeper,
    allocator_traits_allocator_ContainerState, allocator_traits_allocator_ContextChainElement,
    allocator_traits_allocator_ContextWorklistPair, allocator_traits_allocator_ContinuationRecord,
    allocator_traits_allocator_ControlNode_ptr, allocator_traits_allocator_CoverageBlock,
    allocator_traits_allocator_CoverageFunction, allocator_traits_allocator_CoverageScript,
    allocator_traits_allocator_CpuProfileDeoptFrame, allocator_traits_allocator_CpuProfileDeoptInfo,
    allocator_traits_allocator_CustomSectionOffset, allocator_traits_allocator_DebugSymbols,
    allocator_traits_allocator_DeferredCodeInfo_ptr, allocator_traits_allocator_DelayedEntry,
    allocator_traits_allocator_DeoptimizationLiteral, allocator_traits_allocator_DeserializationUnit,
    allocator_traits_allocator_DictionaryValue_ptr, allocator_traits_allocator_DisassemblyChunk,
    allocator_traits_allocator_DotCandidate, allocator_traits_allocator_EagerDeoptInfo_ptr,
    allocator_traits_allocator_ElementsKind, allocator_traits_allocator_EntryBuilder,
    allocator_traits_allocator_EntryInfo, allocator_traits_allocator_EntryMirror,
    allocator_traits_allocator_EntrySourceLocation, allocator_traits_allocator_EnvelopeEncoder,
    allocator_traits_allocator_ExportData, allocator_traits_allocator_ExternalPointerSlot,
    allocator_traits_allocator_Flag, allocator_traits_allocator_Flag_ptr, allocator_traits_allocator_FormatArgImpl,
    allocator_traits_allocator_FrameSummary, allocator_traits_allocator_FunctionInfo_ptr,
    allocator_traits_allocator_FunctionLiteral_ptr, allocator_traits_allocator_GCRootsProvider_ptr,
    allocator_traits_allocator_GeneratorSplitEdge, allocator_traits_allocator_GlobalTraceEntry,
    allocator_traits_allocator_Global_ArrayBuffer, allocator_traits_allocator_Global_Object,
    allocator_traits_allocator_Global_Script, allocator_traits_allocator_Global_String_,
    allocator_traits_allocator_Handle_BytecodeArray, allocator_traits_allocator_Handle_Code,
    allocator_traits_allocator_Handle_HeapObject, allocator_traits_allocator_Handle_JSFunction,
    allocator_traits_allocator_Handle_JSObject, allocator_traits_allocator_Handle_JSTypedArray,
    allocator_traits_allocator_Handle_Map, allocator_traits_allocator_Handle_NativeContext,
    allocator_traits_allocator_Handle_Object, allocator_traits_allocator_Handle_PrototypeInfo,
    allocator_traits_allocator_Handle_ScopeInfo, allocator_traits_allocator_Handle_Script,
    allocator_traits_allocator_HeapBase_ptr, allocator_traits_allocator_HeapEntry,
    allocator_traits_allocator_HeapEntry_ptr, allocator_traits_allocator_HeapGraphEdge,
    allocator_traits_allocator_HeapGraphEdge_ptr, allocator_traits_allocator_HeapSnapshotTask_ptr,
    allocator_traits_allocator_HeapStatsUpdate, allocator_traits_allocator_ICInfo,
    allocator_traits_allocator_InlinedFunctionHolder, allocator_traits_allocator_InliningTree_ptr,
    allocator_traits_allocator_Instr, allocator_traits_allocator_InstructionOperand,
    allocator_traits_allocator_InternalPropertyMirror, allocator_traits_allocator_IsCompiledScope,
    allocator_traits_allocator_Isolate_ptr, allocator_traits_allocator_JSDispatchHandle,
    allocator_traits_allocator_Job_ptr, allocator_traits_allocator_JsonProperty, allocator_traits_allocator_JumpInfo,
    allocator_traits_allocator_JumpTableInfoEntry, allocator_traits_allocator_LabelInfo,
    allocator_traits_allocator_Label_ptr, allocator_traits_allocator_LargePage_ptr,
    allocator_traits_allocator_LayoutDescription, allocator_traits_allocator_LazyDeoptInfo_ptr,
    allocator_traits_allocator_LiftoffRegister, allocator_traits_allocator_LiftoffVarState,
    allocator_traits_allocator_Line, allocator_traits_allocator_LineTick, allocator_traits_allocator_Local,
    allocator_traits_allocator_LocalHeap_ptr, allocator_traits_allocator_LocalUnchecked_Array,
    allocator_traits_allocator_LocalUnchecked_Context, allocator_traits_allocator_LocalUnchecked_Message,
    allocator_traits_allocator_LocalUnchecked_Module, allocator_traits_allocator_LocalUnchecked_Name,
    allocator_traits_allocator_LocalUnchecked_Value, allocator_traits_allocator_Local_Value,
    allocator_traits_allocator_Locale, allocator_traits_allocator_LogEventListener_ptr,
    allocator_traits_allocator_LoopHeader, allocator_traits_allocator_LoopUsedNodes,
    allocator_traits_allocator_MachineRepresentation, allocator_traits_allocator_MachineType,
    allocator_traits_allocator_MapRef, allocator_traits_allocator_MarkingItem, allocator_traits_allocator_MeasureUnit,
    allocator_traits_allocator_MemoryRange, allocator_traits_allocator_MemoryRepresentation,
    allocator_traits_allocator_MemoryTraceEntry, allocator_traits_allocator_MigrationObserver_ptr,
    allocator_traits_allocator_ModuleTypeIndex, allocator_traits_allocator_Move,
    allocator_traits_allocator_MoveListener_ptr, allocator_traits_allocator_MoveOperands_ptr,
    allocator_traits_allocator_MutablePage_ptr, allocator_traits_allocator_Name, allocator_traits_allocator_NameMap,
    allocator_traits_allocator_NarrowShuffleCandidate, allocator_traits_allocator_Node,
    allocator_traits_allocator_NodeBase_ptr, allocator_traits_allocator_Node_ptr_ptr,
    allocator_traits_allocator_NormalPageSpace_ptr, allocator_traits_allocator_NumberFormatSpan,
    allocator_traits_allocator_ObjectData, allocator_traits_allocator_ObjectPosition,
    allocator_traits_allocator_ObjectStatsEntry, allocator_traits_allocator_OpIndex,
    allocator_traits_allocator_PageMemoryRegion_ptr, allocator_traits_allocator_PageStatistics,
    allocator_traits_allocator_ParallelItem_ptr, allocator_traits_allocator_Part,
    allocator_traits_allocator_PatternData, allocator_traits_allocator_PatternItem,
    allocator_traits_allocator_PatternMap, allocator_traits_allocator_PendingPhantomCallback,
    allocator_traits_allocator_PerClientSafepointData, allocator_traits_allocator_PinnedObjectEntry,
    allocator_traits_allocator_PooledPage, allocator_traits_allocator_PooledVirtualMemory,
    allocator_traits_allocator_Position, allocator_traits_allocator_PreFinalizer,
    allocator_traits_allocator_PrivateMember, allocator_traits_allocator_PrivatePropertyMirror,
    allocator_traits_allocator_ProfileDescriptor, allocator_traits_allocator_ProfileNode_ptr,
    allocator_traits_allocator_PropertyDescriptor, allocator_traits_allocator_PropertyMirror,
    allocator_traits_allocator_ReadOnlyPage_ptr, allocator_traits_allocator_RecGroup,
    allocator_traits_allocator_RefTypeKind, allocator_traits_allocator_RegisterRepresentation,
    allocator_traits_allocator_ReplacementPart, allocator_traits_allocator_Sample,
    allocator_traits_allocator_SampleInfo, allocator_traits_allocator_SampleInfo_ptr,
    allocator_traits_allocator_Sampler_ptr, allocator_traits_allocator_ScheduleGraphNode_ptr,
    allocator_traits_allocator_Scope_ptr, allocator_traits_allocator_ScriptData,
    allocator_traits_allocator_SerializableContext, allocator_traits_allocator_Slot,
    allocator_traits_allocator_SmallVector_OpIndex_2, allocator_traits_allocator_SnapshotData_ptr,
    allocator_traits_allocator_SourcePositionInfo, allocator_traits_allocator_SourcePositionTuple,
    allocator_traits_allocator_SourceScopeInfo, allocator_traits_allocator_SourceScopeUse,
    allocator_traits_allocator_SpaceStatistics, allocator_traits_allocator_SpillSlotInfo,
    allocator_traits_allocator_StackEntry, allocator_traits_allocator_StackTraceDebugDetails,
    allocator_traits_allocator_StartupData, allocator_traits_allocator_StatsScope_ptr,
    allocator_traits_allocator_Stream, allocator_traits_allocator_String16, allocator_traits_allocator_SweepingState,
    allocator_traits_allocator_SweptPageState, allocator_traits_allocator_TaggedImpl_1_usize,
    allocator_traits_allocator_Tagged_Context, allocator_traits_allocator_Tagged_HeapObject,
    allocator_traits_allocator_Tagged_Map, allocator_traits_allocator_Tagged_Object,
    allocator_traits_allocator_Tagged_String_, allocator_traits_allocator_Tagged_WeakArrayList,
    allocator_traits_allocator_TimeInterval, allocator_traits_allocator_TracedNodeBlock_ptr,
    allocator_traits_allocator_TranslatedFrame, allocator_traits_allocator_TranslatedValue,
    allocator_traits_allocator_TypeDefinition, allocator_traits_allocator_TypedSlot,
    allocator_traits_allocator_UnicodeString, allocator_traits_allocator_UniqueArray_i8,
    allocator_traits_allocator_UnpublishedWasmCode, allocator_traits_allocator_UntaggingKind,
    allocator_traits_allocator_UseCounterFeature, allocator_traits_allocator_V8StackFrame,
    allocator_traits_allocator_V8StackTraceId, allocator_traits_allocator_V_Any, allocator_traits_allocator_V_BigInt,
    allocator_traits_allocator_V_Boolean, allocator_traits_allocator_V_Float64,
    allocator_traits_allocator_V_HeapObject, allocator_traits_allocator_V_InternalizedString,
    allocator_traits_allocator_V_Map, allocator_traits_allocator_V_Number, allocator_traits_allocator_V_Object,
    allocator_traits_allocator_V_Smi, allocator_traits_allocator_V_String_, allocator_traits_allocator_V_WasmFuncRef,
    allocator_traits_allocator_V_Word32, allocator_traits_allocator_V_Word64, allocator_traits_allocator_ValueNode_ptr,
    allocator_traits_allocator_ValueToMaterialize, allocator_traits_allocator_ValueType,
    allocator_traits_allocator_Vector_const_i8, allocator_traits_allocator_Vector_const_u8,
    allocator_traits_allocator_VirtualMemory, allocator_traits_allocator_VirtualObject_ptr,
    allocator_traits_allocator_WasmCode_ptr, allocator_traits_allocator_WasmCompilationResult,
    allocator_traits_allocator_WasmCompilationUnit, allocator_traits_allocator_WasmDataSegment,
    allocator_traits_allocator_WasmElemSegment, allocator_traits_allocator_WasmExport,
    allocator_traits_allocator_WasmFunction, allocator_traits_allocator_WasmGlobal,
    allocator_traits_allocator_WasmImport, allocator_traits_allocator_WasmInitExpr,
    allocator_traits_allocator_WasmMemory, allocator_traits_allocator_WasmStringRefLiteral,
    allocator_traits_allocator_WasmTable, allocator_traits_allocator_WasmTag,
    allocator_traits_allocator_WeakScriptHandle, allocator_traits_allocator_WellKnownImport,
    allocator_traits_allocator_WireBytesRef, allocator_traits_allocator_WorkerThread_ptr,
    allocator_traits_allocator_Zone_ptr, allocator_traits_allocator___state_i8,
    allocator_traits_allocator___state_i8_ptr, allocator_traits_allocator_bool,
    allocator_traits_allocator_const_BasicBlock_ptr, allocator_traits_allocator_const_Block_ptr,
    allocator_traits_allocator_const_FrameStateOp_ptr, allocator_traits_allocator_const_NodeBase_ptr,
    allocator_traits_allocator_const_Operation_ptr, allocator_traits_allocator_const_ProfileNode_ptr,
    allocator_traits_allocator_const_i8_ptr, allocator_traits_allocator_csub_match, allocator_traits_allocator_f32,
    allocator_traits_allocator_f64, allocator_traits_allocator_fn, allocator_traits_allocator_i16,
    allocator_traits_allocator_i32, allocator_traits_allocator_i32_ptr, allocator_traits_allocator_i8_ptr,
    allocator_traits_allocator_isize, allocator_traits_allocator_iterator, allocator_traits_allocator_line_info_t,
    allocator_traits_allocator_pair_const_i8_ptr_i32, allocator_traits_allocator_pair_fn_void_ptr_ptr,
    allocator_traits_allocator_pair_i32_Label_ptr, allocator_traits_allocator_pair_i32_String16,
    allocator_traits_allocator_pair_i32_ValueNode_ptr, allocator_traits_allocator_pair_i32_i32,
    allocator_traits_allocator_pair_i32_usize, allocator_traits_allocator_pair_i8_i8,
    allocator_traits_allocator_pair_string_f64, allocator_traits_allocator_pair_u32_u32,
    allocator_traits_allocator_pair_u32_u8, allocator_traits_allocator_pair_usize_u32,
    allocator_traits_allocator_pair_usize_usize, allocator_traits_allocator_pair_usize_usize_ptr,
    allocator_traits_allocator_shared_ptr_StackFrame, allocator_traits_allocator_span_const_i8,
    allocator_traits_allocator_ssub_match, allocator_traits_allocator_string_view, allocator_traits_allocator_thread,
    allocator_traits_allocator_tuple_u32_u32_u32, allocator_traits_allocator_u32, allocator_traits_allocator_u8,
    allocator_traits_allocator_unique_ptr_BaseSpace, allocator_traits_allocator_unique_ptr_BlockVector,
    allocator_traits_allocator_unique_ptr_CpuProfile, allocator_traits_allocator_unique_ptr_Evacuator,
    allocator_traits_allocator_unique_ptr_IdleTask, allocator_traits_allocator_unique_ptr_Inspectable,
    allocator_traits_allocator_unique_ptr_Location, allocator_traits_allocator_unique_ptr_Node,
    allocator_traits_allocator_unique_ptr_ProfileNode, allocator_traits_allocator_unique_ptr_QueueImpl,
    allocator_traits_allocator_unique_ptr_Scavenger, allocator_traits_allocator_unique_ptr_Scope,
    allocator_traits_allocator_unique_ptr_StackMemory, allocator_traits_allocator_unique_ptr_Task,
    allocator_traits_allocator_unique_ptr_TaskState, allocator_traits_allocator_unique_ptr_Task_ptr,
    allocator_traits_allocator_unique_ptr_Value, allocator_traits_allocator_unique_ptr_WasmCode,
    allocator_traits_allocator_unique_ptr_i8_array, allocator_traits_allocator_usize_ptr,
    allocator_traits_allocator_vector_Node_ptr, allocator_traits_allocator_vector_Part,
    allocator_traits_allocator_vector_ValueType, allocator_traits_allocator_vector_u16,
    allocator_traits_allocator_vector_u8, allocator_traits_allocator_void_ptr,
    allocator_traits_allocator_weak_ptr_NativeModule, allocator_traits_b07f, allocator_traits_b0d5,
    allocator_traits_b142, allocator_traits_b190, allocator_traits_b1bd, allocator_traits_b22e, allocator_traits_b246,
    allocator_traits_b367, allocator_traits_b3e3, allocator_traits_b535, allocator_traits_b719, allocator_traits_b77f,
    allocator_traits_b7c2, allocator_traits_b829, allocator_traits_b84d, allocator_traits_b850, allocator_traits_b88e,
    allocator_traits_b8d3, allocator_traits_b8eb, allocator_traits_b950, allocator_traits_b959, allocator_traits_b9e5,
    allocator_traits_b9f4, allocator_traits_baf7, allocator_traits_bb09, allocator_traits_bc0e, allocator_traits_bdbc,
    allocator_traits_be88, allocator_traits_beb0, allocator_traits_bf1a, allocator_traits_bf36, allocator_traits_bf3e,
    allocator_traits_bf44, allocator_traits_bf50, allocator_traits_bf64, allocator_traits_bf76, allocator_traits_bf96,
    allocator_traits_c112, allocator_traits_c11d, allocator_traits_c29a, allocator_traits_c2c0, allocator_traits_c364,
    allocator_traits_c440, allocator_traits_c448, allocator_traits_c4ae, allocator_traits_c50b, allocator_traits_c519,
    allocator_traits_c68e, allocator_traits_c712, allocator_traits_c793, allocator_traits_c7a4, allocator_traits_c7ff,
    allocator_traits_c839, allocator_traits_c86d, allocator_traits_c875, allocator_traits_c8f7, allocator_traits_c90a,
    allocator_traits_ca48, allocator_traits_cb1f, allocator_traits_cb75, allocator_traits_cca8, allocator_traits_cd04,
    allocator_traits_cd8a, allocator_traits_cdbc, allocator_traits_cdbe, allocator_traits_ce09, allocator_traits_ce49,
    allocator_traits_cf01, allocator_traits_cf45, allocator_traits_d040, allocator_traits_d203, allocator_traits_d352,
    allocator_traits_d3bc, allocator_traits_d3fc, allocator_traits_d554, allocator_traits_d556, allocator_traits_d596,
    allocator_traits_d608, allocator_traits_d652, allocator_traits_d69b, allocator_traits_d71a, allocator_traits_d72f,
    allocator_traits_d742, allocator_traits_d78c, allocator_traits_d7c5, allocator_traits_d8cd, allocator_traits_d907,
    allocator_traits_d90f, allocator_traits_d942, allocator_traits_d9ae, allocator_traits_da2d, allocator_traits_da6c,
    allocator_traits_db8d, allocator_traits_dc40, allocator_traits_dd57, allocator_traits_dd6d, allocator_traits_ddb9,
    allocator_traits_dddd, allocator_traits_df27, allocator_traits_df62, allocator_traits_df6a, allocator_traits_e049,
    allocator_traits_e1a0, allocator_traits_e2ee, allocator_traits_e2f6, allocator_traits_e35b, allocator_traits_e3b4,
    allocator_traits_e3b7, allocator_traits_e3bc, allocator_traits_e46d, allocator_traits_e482, allocator_traits_e4b3,
    allocator_traits_e4cb, allocator_traits_e4d5, allocator_traits_e4de, allocator_traits_e5ed, allocator_traits_e60e,
    allocator_traits_e62b, allocator_traits_e6a1, allocator_traits_e7d2, allocator_traits_e7d8, allocator_traits_e89c,
    allocator_traits_e93d, allocator_traits_e944, allocator_traits_e95c, allocator_traits_e9f0, allocator_traits_ea10,
    allocator_traits_eb4c, allocator_traits_ec72, allocator_traits_ecc2, allocator_traits_ecda, allocator_traits_ece8,
    allocator_traits_ecef, allocator_traits_ed4f, allocator_traits_ee6d, allocator_traits_efeb, allocator_traits_f031,
    allocator_traits_f0af, allocator_traits_f1ef, allocator_traits_f24a, allocator_traits_f349, allocator_traits_f374,
    allocator_traits_f384, allocator_traits_f386, allocator_traits_f3a8, allocator_traits_f46d, allocator_traits_f608,
    allocator_traits_f64e, allocator_traits_f70e, allocator_traits_f7f2, allocator_traits_f835, allocator_traits_f880,
    allocator_traits_f89e, allocator_traits_f9e8, allocator_traits_fa8c, allocator_traits_fae4, allocator_traits_fb7d,
    allocator_traits_fcfb, allocator_traits_fd08, allocator_traits_fd0a, allocator_traits_fd16, allocator_traits_fd1c,
    allocator_traits_fdad, allocator_traits_fdf7, allocator_traits_fe1d, allocator_traits_fe94, allocator_traits_feb7,
    allocator_traits_ff3d, allocator_traits_ff48, allocator_traits_ff4e, allocator_traits_ff63, allocator_traits_ff86,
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
use crate::src::copies::lib::__new::allocate::{
    __Cr___libcpp_allocate_02ac___element_count_usize_35_202ac,
    __Cr___libcpp_allocate_02ac___element_count_usize_35_802ac,
    __Cr___libcpp_allocate_700d___element_count_usize_35_2700d,
    __Cr___libcpp_allocate_700d___element_count_usize_35_5700d,
    __Cr___libcpp_allocate_90d6___element_count_usize_35_290d6,
    __Cr___libcpp_allocate_90d6___element_count_usize_35_390d6,
    __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_28a59,
    __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_8c302,
    __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_9610f,
    __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_d094e,
    __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_4a49c,
    __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_7423d,
    __Cr___libcpp_allocate_CallbackData___element_count_usize_35_382f4,
    __Cr___libcpp_allocate_CallbackData___element_count_usize_35_c8ae0,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_58d7a,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_9c471,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_cfcf3,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_f5a49,
    __Cr___libcpp_allocate_Declaration___element_count_usize_35_73ec9,
    __Cr___libcpp_allocate_Declaration___element_count_usize_35_e253b,
    __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_7ac6a,
    __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_c183f,
    __Cr___libcpp_allocate_Edge___element_count_usize_35_48146,
    __Cr___libcpp_allocate_Edge___element_count_usize_35_a0bf0,
    __Cr___libcpp_allocate_Entry___element_count_usize_35_6ade4,
    __Cr___libcpp_allocate_Entry___element_count_usize_35_8a7c2,
    __Cr___libcpp_allocate_Entry___element_count_usize_35_a2729,
    __Cr___libcpp_allocate_Entry___element_count_usize_35_d7eb6,
    __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_23289,
    __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_9ff1e,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_03f05,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_46194,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_6043f,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cee2c,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cf323,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_fdb9b,
    __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_1a9dc,
    __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_a0ba8,
    __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_b96f5,
    __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_c9b4f,
    __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_7580c,
    __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_df2fb,
    __Cr___libcpp_allocate_Segment___element_count_usize_35_0de79,
    __Cr___libcpp_allocate_Segment___element_count_usize_35_10dc1,
    __Cr___libcpp_allocate_Segment___element_count_usize_35_1e8f2,
    __Cr___libcpp_allocate_Segment___element_count_usize_35_300b1,
    __Cr___libcpp_allocate_Segment___element_count_usize_35_30c18,
    __Cr___libcpp_allocate_Snapshot___element_count_usize_35_2ce3b,
    __Cr___libcpp_allocate_Snapshot___element_count_usize_35_a6697,
    __Cr___libcpp_allocate_State___element_count_usize_35_294b8,
    __Cr___libcpp_allocate_State___element_count_usize_35_e7525,
    __Cr___libcpp_allocate_State_ptr___element_count_usize_35_8b509,
    __Cr___libcpp_allocate_State_ptr___element_count_usize_35_9f561,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_0f457,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27f9a,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_44dec,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_97c06,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f07a1,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f8f5e,
    __Cr___libcpp_allocate_Type___element_count_usize_35_7e0af,
    __Cr___libcpp_allocate_Type___element_count_usize_35_bf0f7,
    __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_66a27,
    __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_d9d35,
    __Cr___libcpp_allocate_Value___element_count_usize_35_54585,
    __Cr___libcpp_allocate_Value___element_count_usize_35_c5b9f,
    __Cr___libcpp_allocate_Value___element_count_usize_35_d8919,
    __Cr___libcpp_allocate_Value___element_count_usize_35_fc06f,
    __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_004a8,
    __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_d69fa,
    __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_0e9cc,
    __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_3604d,
    __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_71511,
    __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_8f748,
    __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_491a8,
    __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_7de94,
    __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_85b00,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_1c6c1,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_23e9a,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_2b233,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_68788,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_7652d,
    __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_de8fb,
    __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_23d7c,
    __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_51aeb,
    __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_07912,
    __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_d6e8d,
    __Cr___libcpp_allocate_u16___element_count_usize_35_8e338,
    __Cr___libcpp_allocate_u16___element_count_usize_35_9e94e,
    __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_74951,
    __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_e4880,
    __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_57c55,
    __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_79449,
    __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_0c0f8,
    __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_75ed4,
    __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_42d2d,
    __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_a5567,
    __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_8e043,
    __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_a98e4,
    __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_9b692,
    __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_ea08f,
    __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_56d6b,
    __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_efce5,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_12d4f,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_23fe0,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_46ac9,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_68245,
    __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_14fd4,
    __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_eeac2,
    __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_b670e,
    __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_d1fe2,
    __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_35289,
    __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_f9c00,
    __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_09866,
    __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_29afc,
    __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_79e6e,
    __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_c6a84,
    __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_4fd20,
    __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_abc12,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1046d,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1a7de,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_20fec,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_52892,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_98421,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_f4927,
    __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_069de,
    __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_390d2,
    __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_ad738,
    __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_e7a3a,
    __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_1f088,
    __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_3518a,
    __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_2661e,
    __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_7a1a8,
    __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_bb727,
    __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_e15b9,
    __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_f9fdb,
    __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_8d980,
    __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_bb22a,
    __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_3c785,
    __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_d36a9,
    __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_cd718,
    __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_f7117,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_421cc,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_76215,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_8f02a,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_c1cd4,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_cac61,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_f9629,
    __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_1eea8,
    __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_3d281,
    __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__a41d6,
    __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__e70e5,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_16797,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_4156e,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_5360a,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_69d19,
    __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_2b2e3,
    __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_c6b19,
    __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_6f872,
    __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_751fa,
    __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_9c399,
    __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_ae15b,
    __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_6ea28,
    __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_94801,
    __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_af0e9,
    __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_7fe8e,
    __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_e01e7,
    __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_8ed84,
    __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_9973f,
    __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_71b65,
    __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_8c98f,
    __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__8fe6a,
    __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__ac730,
    __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_3365a,
    __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_6d073,
    __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_5b65c,
    __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_fbd36,
    __libcpp_allocate_0037, __libcpp_allocate_0175, __libcpp_allocate_0187, __libcpp_allocate_0328,
    __libcpp_allocate_03ae, __libcpp_allocate_0467, __libcpp_allocate_049a, __libcpp_allocate_058d,
    __libcpp_allocate_0709, __libcpp_allocate_070a, __libcpp_allocate_07a6, __libcpp_allocate_07dc,
    __libcpp_allocate_0957, __libcpp_allocate_095a, __libcpp_allocate_0b30, __libcpp_allocate_0b90,
    __libcpp_allocate_0c09, __libcpp_allocate_0cae, __libcpp_allocate_0e35, __libcpp_allocate_0e87,
    __libcpp_allocate_0ed3, __libcpp_allocate_10a5, __libcpp_allocate_1261, __libcpp_allocate_139d,
    __libcpp_allocate_13ed, __libcpp_allocate_1454, __libcpp_allocate_14a3, __libcpp_allocate_1576,
    __libcpp_allocate_1608, __libcpp_allocate_16a3, __libcpp_allocate_17e0, __libcpp_allocate_17ec,
    __libcpp_allocate_1822, __libcpp_allocate_1986, __libcpp_allocate_19b6, __libcpp_allocate_19e5,
    __libcpp_allocate_1ae9, __libcpp_allocate_1c3e, __libcpp_allocate_1cbb, __libcpp_allocate_1d2a,
    __libcpp_allocate_1d50, __libcpp_allocate_1de9, __libcpp_allocate_218d, __libcpp_allocate_2329,
    __libcpp_allocate_23b0, __libcpp_allocate_24e3, __libcpp_allocate_25cf, __libcpp_allocate_261d,
    __libcpp_allocate_2630, __libcpp_allocate_2730, __libcpp_allocate_2797, __libcpp_allocate_279f,
    __libcpp_allocate_28a1, __libcpp_allocate_2923, __libcpp_allocate_296d, __libcpp_allocate_2a26,
    __libcpp_allocate_2b24, __libcpp_allocate_2b3a, __libcpp_allocate_2b73, __libcpp_allocate_2c35,
    __libcpp_allocate_2c97, __libcpp_allocate_2d4c, __libcpp_allocate_2eee, __libcpp_allocate_2ef2,
    __libcpp_allocate_2f76, __libcpp_allocate_3145, __libcpp_allocate_31f9, __libcpp_allocate_3224,
    __libcpp_allocate_329d, __libcpp_allocate_3307, __libcpp_allocate_3315, __libcpp_allocate_3334,
    __libcpp_allocate_336d, __libcpp_allocate_3378, __libcpp_allocate_345b, __libcpp_allocate_34d3,
    __libcpp_allocate_358e, __libcpp_allocate_35c3, __libcpp_allocate_35d3, __libcpp_allocate_36b1,
    __libcpp_allocate_37fd, __libcpp_allocate_392c, __libcpp_allocate_3969, __libcpp_allocate_39ac,
    __libcpp_allocate_3b0e, __libcpp_allocate_3c70, __libcpp_allocate_3ddc, __libcpp_allocate_3e5d,
    __libcpp_allocate_3e5e, __libcpp_allocate_3ee0, __libcpp_allocate_3fda, __libcpp_allocate_4004,
    __libcpp_allocate_4081, __libcpp_allocate_40a9, __libcpp_allocate_40ed, __libcpp_allocate_4153,
    __libcpp_allocate_42db, __libcpp_allocate_4368, __libcpp_allocate_437a, __libcpp_allocate_4447,
    __libcpp_allocate_4498, __libcpp_allocate_44bd, __libcpp_allocate_45e7, __libcpp_allocate_46bb,
    __libcpp_allocate_4809, __libcpp_allocate_4823, __libcpp_allocate_48ff, __libcpp_allocate_4975,
    __libcpp_allocate_4a49, __libcpp_allocate_4bbd, __libcpp_allocate_4c3f, __libcpp_allocate_4c7b,
    __libcpp_allocate_4cae, __libcpp_allocate_4cf9, __libcpp_allocate_4d5e, __libcpp_allocate_4e62,
    __libcpp_allocate_4f26, __libcpp_allocate_4f5d, __libcpp_allocate_4f9e, __libcpp_allocate_4fdb,
    __libcpp_allocate_518b, __libcpp_allocate_51cf, __libcpp_allocate_5220, __libcpp_allocate_52eb,
    __libcpp_allocate_5378, __libcpp_allocate_53e3, __libcpp_allocate_5460, __libcpp_allocate_54c7,
    __libcpp_allocate_5646, __libcpp_allocate_5773, __libcpp_allocate_5808, __libcpp_allocate_58dc,
    __libcpp_allocate_58e5, __libcpp_allocate_59f9, __libcpp_allocate_5a3f, __libcpp_allocate_5a81,
    __libcpp_allocate_5ad8, __libcpp_allocate_5b11, __libcpp_allocate_5b3d, __libcpp_allocate_5d9e,
    __libcpp_allocate_5e2e, __libcpp_allocate_5e4d, __libcpp_allocate_5f64, __libcpp_allocate_6115,
    __libcpp_allocate_6148, __libcpp_allocate_61f5, __libcpp_allocate_631a, __libcpp_allocate_639d,
    __libcpp_allocate_63ff, __libcpp_allocate_6467, __libcpp_allocate_64c0, __libcpp_allocate_664a,
    __libcpp_allocate_66f5, __libcpp_allocate_6735, __libcpp_allocate_673c, __libcpp_allocate_6761,
    __libcpp_allocate_67a6, __libcpp_allocate_6813, __libcpp_allocate_6821, __libcpp_allocate_6872,
    __libcpp_allocate_698a, __libcpp_allocate_6ade, __libcpp_allocate_6b1d, __libcpp_allocate_6b88,
    __libcpp_allocate_6b8b, __libcpp_allocate_6be8, __libcpp_allocate_6c23, __libcpp_allocate_6c50,
    __libcpp_allocate_6c68, __libcpp_allocate_6ca2, __libcpp_allocate_6d10, __libcpp_allocate_7352,
    __libcpp_allocate_739b, __libcpp_allocate_744b, __libcpp_allocate_745e, __libcpp_allocate_750d,
    __libcpp_allocate_75a8, __libcpp_allocate_7610, __libcpp_allocate_766d, __libcpp_allocate_76bf,
    __libcpp_allocate_77f6, __libcpp_allocate_77fb, __libcpp_allocate_790a, __libcpp_allocate_7a8f,
    __libcpp_allocate_7b1a, __libcpp_allocate_7be6, __libcpp_allocate_7d1e, __libcpp_allocate_7d33,
    __libcpp_allocate_7e56, __libcpp_allocate_7f2d, __libcpp_allocate_7f4b, __libcpp_allocate_8000,
    __libcpp_allocate_8009, __libcpp_allocate_801e, __libcpp_allocate_8108, __libcpp_allocate_839e,
    __libcpp_allocate_8527, __libcpp_allocate_8538, __libcpp_allocate_8565, __libcpp_allocate_85a7,
    __libcpp_allocate_863c, __libcpp_allocate_86a6, __libcpp_allocate_86e3, __libcpp_allocate_8742,
    __libcpp_allocate_8793, __libcpp_allocate_87eb, __libcpp_allocate_882e, __libcpp_allocate_8873,
    __libcpp_allocate_8957, __libcpp_allocate_8974, __libcpp_allocate_89c2, __libcpp_allocate_8db8,
    __libcpp_allocate_8ef4, __libcpp_allocate_8f38, __libcpp_allocate_9018, __libcpp_allocate_9214,
    __libcpp_allocate_92a0, __libcpp_allocate_92b1, __libcpp_allocate_930d, __libcpp_allocate_9316,
    __libcpp_allocate_9381, __libcpp_allocate_945b, __libcpp_allocate_94f3, __libcpp_allocate_95e4,
    __libcpp_allocate_96d3, __libcpp_allocate_9758, __libcpp_allocate_97c3, __libcpp_allocate_981f,
    __libcpp_allocate_99cb, __libcpp_allocate_9bad, __libcpp_allocate_9c72, __libcpp_allocate_9f02,
    __libcpp_allocate_9f36, __libcpp_allocate_AddressRegion, __libcpp_allocate_AlignedType_4,
    __libcpp_allocate_Allocation, __libcpp_allocate_AllocationObserverCounter,
    __libcpp_allocate_AllocationObserver_ptr, __libcpp_allocate_AllocationTraceNode_ptr,
    __libcpp_allocate_BackrefLocation, __libcpp_allocate_BasePage_ptr, __libcpp_allocate_BaselineCompilerTask,
    __libcpp_allocate_BigUnit, __libcpp_allocate_Block, __libcpp_allocate_Builtin,
    __libcpp_allocate_BuiltinDensitySlot, __libcpp_allocate_BuiltinLookupEntry, __libcpp_allocate_BytecodeArgument,
    __libcpp_allocate_BytecodeArgumentCheck, __libcpp_allocate_BytecodeArgumentMapping,
    __libcpp_allocate_CachedDebuggingCode, __libcpp_allocate_CachedScript, __libcpp_allocate_CachedScript_ptr,
    __libcpp_allocate_CallTarget, __libcpp_allocate_CanonicalTypeIndex, __libcpp_allocate_Case,
    __libcpp_allocate_CaseInfo, __libcpp_allocate_CharacterRange, __libcpp_allocate_Cluster_ptr,
    __libcpp_allocate_CodeCommentEntry, __libcpp_allocate_CodeEntryAndPosition, __libcpp_allocate_CodeEntry_ptr,
    __libcpp_allocate_CodeSpaceData, __libcpp_allocate_CompiledWasmModule, __libcpp_allocate_ConcurrentMajorSweeper,
    __libcpp_allocate_ConcurrentMinorSweeper, __libcpp_allocate_ContainerState, __libcpp_allocate_ContextChainElement,
    __libcpp_allocate_ContextWorklistPair, __libcpp_allocate_ContinuationRecord, __libcpp_allocate_ControlNode_ptr,
    __libcpp_allocate_CoverageBlock, __libcpp_allocate_CoverageFunction, __libcpp_allocate_CoverageScript,
    __libcpp_allocate_CpuProfileDeoptFrame, __libcpp_allocate_CpuProfileDeoptInfo,
    __libcpp_allocate_CustomSectionOffset, __libcpp_allocate_DebugSymbols, __libcpp_allocate_DeferredCodeInfo_ptr,
    __libcpp_allocate_DeferredFinalizationJobData, __libcpp_allocate_DeinterleaveLoadCandidate,
    __libcpp_allocate_DelayedEntry, __libcpp_allocate_DeoptimizationLiteral, __libcpp_allocate_DeserializationUnit,
    __libcpp_allocate_DictionaryValue_ptr, __libcpp_allocate_DirectHandleUnchecked_BigInt,
    __libcpp_allocate_DirectHandleUnchecked_HeapObject, __libcpp_allocate_DirectHandleUnchecked_JSAny,
    __libcpp_allocate_DirectHandleUnchecked_JSPromise, __libcpp_allocate_DirectHandleUnchecked_JSReceiver,
    __libcpp_allocate_DirectHandleUnchecked_Map, __libcpp_allocate_DirectHandleUnchecked_Object,
    __libcpp_allocate_DirectHandleUnchecked_Script, __libcpp_allocate_DirectHandleUnchecked_String_,
    __libcpp_allocate_DisassemblyChunk, __libcpp_allocate_DotCandidate, __libcpp_allocate_EagerDeoptInfo_ptr,
    __libcpp_allocate_ElementsKind, __libcpp_allocate_EntryBuilder, __libcpp_allocate_EntryInfo,
    __libcpp_allocate_EntryMirror, __libcpp_allocate_EntrySourceLocation, __libcpp_allocate_EnvelopeEncoder,
    __libcpp_allocate_ExportData, __libcpp_allocate_ExternalPointerRegistryEntry,
    __libcpp_allocate_ExternalPointerSlot, __libcpp_allocate_Flag, __libcpp_allocate_Flag_ptr,
    __libcpp_allocate_FormatArgImpl, __libcpp_allocate_FrameSummary, __libcpp_allocate_FunctionInfo_ptr,
    __libcpp_allocate_FunctionLiteral_ptr, __libcpp_allocate_GCRootsProvider_ptr, __libcpp_allocate_GeneratorSplitEdge,
    __libcpp_allocate_GlobalTraceEntry, __libcpp_allocate_Global_ArrayBuffer, __libcpp_allocate_Global_Object,
    __libcpp_allocate_Global_Script, __libcpp_allocate_Global_String_, __libcpp_allocate_Handle_BytecodeArray,
    __libcpp_allocate_Handle_Code, __libcpp_allocate_Handle_HeapObject, __libcpp_allocate_Handle_JSFunction,
    __libcpp_allocate_Handle_JSObject, __libcpp_allocate_Handle_JSTypedArray, __libcpp_allocate_Handle_Map,
    __libcpp_allocate_Handle_NativeContext, __libcpp_allocate_Handle_Object, __libcpp_allocate_Handle_PrototypeInfo,
    __libcpp_allocate_Handle_ScopeInfo, __libcpp_allocate_Handle_Script, __libcpp_allocate_Handle_SharedFunctionInfo,
    __libcpp_allocate_HeapBase_ptr, __libcpp_allocate_HeapEntry, __libcpp_allocate_HeapEntry_ptr,
    __libcpp_allocate_HeapGraphEdge, __libcpp_allocate_HeapGraphEdge_ptr,
    __libcpp_allocate_HeapObjectAllocationTracker_ptr, __libcpp_allocate_HeapObjectReferenceType,
    __libcpp_allocate_HeapSnapshotTask_ptr, __libcpp_allocate_HeapStatsUpdate, __libcpp_allocate_ICInfo,
    __libcpp_allocate_InlinedFunctionHolder, __libcpp_allocate_InliningTree_ptr, __libcpp_allocate_Instr,
    __libcpp_allocate_InstructionOperand, __libcpp_allocate_InternalPropertyMirror, __libcpp_allocate_IsCompiledScope,
    __libcpp_allocate_Isolate_ptr, __libcpp_allocate_JSDispatchHandle, __libcpp_allocate_Job_ptr,
    __libcpp_allocate_JsonProperty, __libcpp_allocate_JumpInfo, __libcpp_allocate_JumpTableInfoEntry,
    __libcpp_allocate_LabelInfo, __libcpp_allocate_Label_ptr, __libcpp_allocate_LargePage_ptr,
    __libcpp_allocate_LayoutDescription, __libcpp_allocate_LazyDeoptInfo_ptr, __libcpp_allocate_LiftoffRegister,
    __libcpp_allocate_LiftoffVarState, __libcpp_allocate_Line, __libcpp_allocate_LineTick, __libcpp_allocate_Local,
    __libcpp_allocate_LocalHeap_ptr, __libcpp_allocate_LocalUnchecked_Array, __libcpp_allocate_LocalUnchecked_Context,
    __libcpp_allocate_LocalUnchecked_Message, __libcpp_allocate_LocalUnchecked_Module,
    __libcpp_allocate_LocalUnchecked_Name, __libcpp_allocate_LocalUnchecked_Value, __libcpp_allocate_Local_Value,
    __libcpp_allocate_Locale, __libcpp_allocate_LogEventListener_ptr, __libcpp_allocate_LoopHeader,
    __libcpp_allocate_LoopUsedNodes, __libcpp_allocate_MachineRepresentation, __libcpp_allocate_MachineType,
    __libcpp_allocate_MapRef, __libcpp_allocate_MarkingItem, __libcpp_allocate_MeasureUnit,
    __libcpp_allocate_MemoryRange, __libcpp_allocate_MemoryRepresentation, __libcpp_allocate_MemoryTraceEntry,
    __libcpp_allocate_MigrationObserver_ptr, __libcpp_allocate_ModuleTypeIndex, __libcpp_allocate_Move,
    __libcpp_allocate_MoveListener_ptr, __libcpp_allocate_MoveOperands_ptr, __libcpp_allocate_MutablePage_ptr,
    __libcpp_allocate_Name, __libcpp_allocate_NameMap, __libcpp_allocate_NarrowShuffleCandidate,
    __libcpp_allocate_NewCompiledDataForCachedSfi, __libcpp_allocate_Node, __libcpp_allocate_NodeBase_ptr,
    __libcpp_allocate_Node_ptr_ptr, __libcpp_allocate_NonblockingPriorityUnit, __libcpp_allocate_NormalPageSpace_ptr,
    __libcpp_allocate_NumberFormatSpan, __libcpp_allocate_ObjectData, __libcpp_allocate_ObjectPosition,
    __libcpp_allocate_ObjectStatsEntry, __libcpp_allocate_OpIndex, __libcpp_allocate_PageMemoryRegion_ptr,
    __libcpp_allocate_PageStatistics, __libcpp_allocate_ParallelItem_ptr, __libcpp_allocate_Part,
    __libcpp_allocate_PatternData, __libcpp_allocate_PatternItem, __libcpp_allocate_PatternMap,
    __libcpp_allocate_PendingPhantomCallback, __libcpp_allocate_PerClientSafepointData,
    __libcpp_allocate_PinnedObjectEntry, __libcpp_allocate_PooledPage, __libcpp_allocate_PooledVirtualMemory,
    __libcpp_allocate_Position, __libcpp_allocate_PreFinalizer, __libcpp_allocate_PrivateMember,
    __libcpp_allocate_PrivatePropertyMirror, __libcpp_allocate_ProfileDescriptor, __libcpp_allocate_ProfileNode_ptr,
    __libcpp_allocate_PropertyDescriptor, __libcpp_allocate_PropertyMirror, __libcpp_allocate_ReadOnlyPage_ptr,
    __libcpp_allocate_RecGroup, __libcpp_allocate_RefTypeKind, __libcpp_allocate_RegisterRepresentation,
    __libcpp_allocate_ReplacementPart, __libcpp_allocate_Sample, __libcpp_allocate_SampleInfo,
    __libcpp_allocate_SampleInfo_ptr, __libcpp_allocate_Sampler_ptr, __libcpp_allocate_ScheduleGraphNode_ptr,
    __libcpp_allocate_Scope_ptr, __libcpp_allocate_ScriptData, __libcpp_allocate_SerializableContext,
    __libcpp_allocate_SerializeEmbedderFieldsCallback, __libcpp_allocate_SharedFunctionInfoAndCount,
    __libcpp_allocate_Slot, __libcpp_allocate_SmallVector_OpIndex_2, __libcpp_allocate_SnapshotData_ptr,
    __libcpp_allocate_SourcePositionInfo, __libcpp_allocate_SourcePositionTuple, __libcpp_allocate_SourceScopeInfo,
    __libcpp_allocate_SourceScopeUse, __libcpp_allocate_SpaceStatistics, __libcpp_allocate_SpillSlotInfo,
    __libcpp_allocate_StackEntry, __libcpp_allocate_StackTraceDebugDetails, __libcpp_allocate_StartupData,
    __libcpp_allocate_StatsScope_ptr, __libcpp_allocate_Stream, __libcpp_allocate_String16,
    __libcpp_allocate_SweepingState, __libcpp_allocate_SweptPageState, __libcpp_allocate_TaggedImpl_1_usize,
    __libcpp_allocate_Tagged_Context, __libcpp_allocate_Tagged_HeapObject, __libcpp_allocate_Tagged_Map,
    __libcpp_allocate_Tagged_Object, __libcpp_allocate_Tagged_SharedFunctionInfo, __libcpp_allocate_Tagged_String_,
    __libcpp_allocate_Tagged_WeakArrayList, __libcpp_allocate_TimeInterval, __libcpp_allocate_TracedNodeBlock_ptr,
    __libcpp_allocate_TranslatedFrame, __libcpp_allocate_TranslatedValue,
    __libcpp_allocate_TrustedPointerRegistryEntry, __libcpp_allocate_TrustedPointerTableEntry_ptr,
    __libcpp_allocate_TurbofanCompilationJob_ptr, __libcpp_allocate_TurbofanCompilationJob_ptr_ptr,
    __libcpp_allocate_TypeDefinition, __libcpp_allocate_TypedSlot, __libcpp_allocate_UnicodeString,
    __libcpp_allocate_UniqueArray_i8, __libcpp_allocate_UnpublishedWasmCode, __libcpp_allocate_UntaggingKind,
    __libcpp_allocate_UseCounterFeature, __libcpp_allocate_V8StackFrame, __libcpp_allocate_V8StackTraceId,
    __libcpp_allocate_V_Any, __libcpp_allocate_V_BigInt, __libcpp_allocate_V_Boolean, __libcpp_allocate_V_Float64,
    __libcpp_allocate_V_HeapObject, __libcpp_allocate_V_InternalizedString, __libcpp_allocate_V_Map,
    __libcpp_allocate_V_Number, __libcpp_allocate_V_Object, __libcpp_allocate_V_Smi, __libcpp_allocate_V_String_,
    __libcpp_allocate_V_Union_HeapNumber_Undefined, __libcpp_allocate_V_Union_Smi_HeapNumber_Undefined,
    __libcpp_allocate_V_WasmFuncRef, __libcpp_allocate_V_Word32, __libcpp_allocate_V_Word64,
    __libcpp_allocate_ValueNode_ptr, __libcpp_allocate_ValueToMaterialize, __libcpp_allocate_ValueType,
    __libcpp_allocate_Vector_const_i8, __libcpp_allocate_Vector_const_u8, __libcpp_allocate_VirtualMemory,
    __libcpp_allocate_VirtualObject_ptr, __libcpp_allocate_WasmCode_ptr, __libcpp_allocate_WasmCompilationResult,
    __libcpp_allocate_WasmCompilationUnit, __libcpp_allocate_WasmDataSegment, __libcpp_allocate_WasmElemSegment,
    __libcpp_allocate_WasmExport, __libcpp_allocate_WasmFunction, __libcpp_allocate_WasmFunctionBuilder_ptr,
    __libcpp_allocate_WasmGlobal, __libcpp_allocate_WasmImport, __libcpp_allocate_WasmInitExpr,
    __libcpp_allocate_WasmMemory, __libcpp_allocate_WasmStringRefLiteral, __libcpp_allocate_WasmTable,
    __libcpp_allocate_WasmTag, __libcpp_allocate_WeakScriptHandle, __libcpp_allocate_WellKnownImport,
    __libcpp_allocate_WireBytesRef, __libcpp_allocate_WorkerThread_ptr, __libcpp_allocate_Zone_ptr,
    __libcpp_allocate___hash_node_Builtin_void_ptr, __libcpp_allocate___hash_node_Isolate_ptr_void_ptr,
    __libcpp_allocate___hash_node_Node_ptr_void_ptr, __libcpp_allocate___hash_node_String16_void_ptr,
    __libcpp_allocate___hash_node_WeakPtr_ptr_void_ptr, __libcpp_allocate___hash_node_i32_ptr_void_ptr,
    __libcpp_allocate___hash_node_i32_void_ptr, __libcpp_allocate___hash_node_string_void_ptr,
    __libcpp_allocate___hash_node_u32_void_ptr, __libcpp_allocate___hash_node_void_ptr_void_ptr,
    __libcpp_allocate___list_node_Request_void_ptr, __libcpp_allocate___state_i8, __libcpp_allocate___state_i8_ptr,
    __libcpp_allocate___tree_node_Builtin_void_ptr, __libcpp_allocate___tree_node_Node_ptr_void_ptr,
    __libcpp_allocate___tree_node_RpoNumber_void_ptr, __libcpp_allocate___tree_node_String16_void_ptr,
    __libcpp_allocate___tree_node_i32_void_ptr, __libcpp_allocate___tree_node_string_view_void_ptr,
    __libcpp_allocate___tree_node_string_void_ptr, __libcpp_allocate___tree_node_u16_void_ptr,
    __libcpp_allocate___tree_node_u32_void_ptr, __libcpp_allocate___tree_node_usize_void_ptr,
    __libcpp_allocate___tree_node_void_ptr_void_ptr, __libcpp_allocate_a01d, __libcpp_allocate_a090,
    __libcpp_allocate_a0a2, __libcpp_allocate_a0c9, __libcpp_allocate_a0da, __libcpp_allocate_a205,
    __libcpp_allocate_a20e, __libcpp_allocate_a224, __libcpp_allocate_a391, __libcpp_allocate_a3dd,
    __libcpp_allocate_a465, __libcpp_allocate_a4ce, __libcpp_allocate_a530, __libcpp_allocate_a586,
    __libcpp_allocate_a58d, __libcpp_allocate_a63a, __libcpp_allocate_a6db, __libcpp_allocate_a6f8,
    __libcpp_allocate_a704, __libcpp_allocate_a789, __libcpp_allocate_a8d7, __libcpp_allocate_a9b1,
    __libcpp_allocate_aa04, __libcpp_allocate_aa18, __libcpp_allocate_aa28, __libcpp_allocate_aa5a,
    __libcpp_allocate_aaa3, __libcpp_allocate_aaef, __libcpp_allocate_ab41, __libcpp_allocate_ab9e,
    __libcpp_allocate_ac7a, __libcpp_allocate_ac91, __libcpp_allocate_ad6e, __libcpp_allocate_aea1,
    __libcpp_allocate_aea4, __libcpp_allocate_aeef, __libcpp_allocate_aef0, __libcpp_allocate_af39,
    __libcpp_allocate_afe1, __libcpp_allocate_afef, __libcpp_allocate_b11a, __libcpp_allocate_b149,
    __libcpp_allocate_b1e0, __libcpp_allocate_b20c, __libcpp_allocate_b2bc, __libcpp_allocate_b2ea,
    __libcpp_allocate_b448, __libcpp_allocate_b48d, __libcpp_allocate_b496, __libcpp_allocate_b4bf,
    __libcpp_allocate_b5eb, __libcpp_allocate_b60c, __libcpp_allocate_b611, __libcpp_allocate_b7bf,
    __libcpp_allocate_b87b, __libcpp_allocate_b89c, __libcpp_allocate_b8df, __libcpp_allocate_b8fd,
    __libcpp_allocate_b959, __libcpp_allocate_b98e, __libcpp_allocate_b9a8, __libcpp_allocate_ba1e,
    __libcpp_allocate_ba29, __libcpp_allocate_ba3f, __libcpp_allocate_ba9d, __libcpp_allocate_bb8d,
    __libcpp_allocate_bba9, __libcpp_allocate_bbe8, __libcpp_allocate_bbfa, __libcpp_allocate_bc16,
    __libcpp_allocate_bee7, __libcpp_allocate_bf2c, __libcpp_allocate_bf44, __libcpp_allocate_bf77,
    __libcpp_allocate_bool, __libcpp_allocate_c0b6, __libcpp_allocate_c0e0, __libcpp_allocate_c0f3,
    __libcpp_allocate_c2c9, __libcpp_allocate_c301, __libcpp_allocate_c31e, __libcpp_allocate_c341,
    __libcpp_allocate_c4fd, __libcpp_allocate_c520, __libcpp_allocate_c594, __libcpp_allocate_c644,
    __libcpp_allocate_c646, __libcpp_allocate_c68e, __libcpp_allocate_c6ad, __libcpp_allocate_c71f,
    __libcpp_allocate_c7c5, __libcpp_allocate_ca55, __libcpp_allocate_cb49, __libcpp_allocate_cb7e,
    __libcpp_allocate_cce0, __libcpp_allocate_cde1, __libcpp_allocate_cec6, __libcpp_allocate_cef5,
    __libcpp_allocate_cf5c, __libcpp_allocate_cf78, __libcpp_allocate_const_BasicBlock_ptr,
    __libcpp_allocate_const_Block_ptr, __libcpp_allocate_const_CompilationDependency_ptr,
    __libcpp_allocate_const_CpuProfileNode_ptr, __libcpp_allocate_const_FrameStateOp_ptr,
    __libcpp_allocate_const_HeapObjectHeader_ptr, __libcpp_allocate_const_NodeBase_ptr,
    __libcpp_allocate_const_Operation_ptr, __libcpp_allocate_const_ProfileNode_ptr,
    __libcpp_allocate_const_VirtualObject_ptr, __libcpp_allocate_const_i8_ptr, __libcpp_allocate_csub_match,
    __libcpp_allocate_d232, __libcpp_allocate_d297, __libcpp_allocate_d37a, __libcpp_allocate_d3ae,
    __libcpp_allocate_d544, __libcpp_allocate_d60f, __libcpp_allocate_d782, __libcpp_allocate_d886,
    __libcpp_allocate_d8f3, __libcpp_allocate_d951, __libcpp_allocate_d9a7, __libcpp_allocate_da24,
    __libcpp_allocate_da59, __libcpp_allocate_dac9, __libcpp_allocate_dc44, __libcpp_allocate_dc5d,
    __libcpp_allocate_dcb7, __libcpp_allocate_dcf9, __libcpp_allocate_dd0f, __libcpp_allocate_de19,
    __libcpp_allocate_dfe5, __libcpp_allocate_e09c, __libcpp_allocate_e1cd, __libcpp_allocate_e284,
    __libcpp_allocate_e2ad, __libcpp_allocate_e2b7, __libcpp_allocate_e2ba, __libcpp_allocate_e3ea,
    __libcpp_allocate_e4b4, __libcpp_allocate_e5e6, __libcpp_allocate_e5fb, __libcpp_allocate_e61e,
    __libcpp_allocate_e650, __libcpp_allocate_e6be, __libcpp_allocate_e85f, __libcpp_allocate_e92b,
    __libcpp_allocate_e96a, __libcpp_allocate_e9b5, __libcpp_allocate_ea27, __libcpp_allocate_eb15,
    __libcpp_allocate_eb47, __libcpp_allocate_ec71, __libcpp_allocate_ed77, __libcpp_allocate_ed98,
    __libcpp_allocate_ee97, __libcpp_allocate_eef8, __libcpp_allocate_ef0d, __libcpp_allocate_ef11,
    __libcpp_allocate_ef24, __libcpp_allocate_ef4b, __libcpp_allocate_ef60, __libcpp_allocate_ef69,
    __libcpp_allocate_efe9, __libcpp_allocate_f02c, __libcpp_allocate_f063, __libcpp_allocate_f07e,
    __libcpp_allocate_f0e1, __libcpp_allocate_f134, __libcpp_allocate_f235, __libcpp_allocate_f30a,
    __libcpp_allocate_f32, __libcpp_allocate_f3a9, __libcpp_allocate_f505, __libcpp_allocate_f56f,
    __libcpp_allocate_f596, __libcpp_allocate_f5a9, __libcpp_allocate_f64, __libcpp_allocate_f6bd,
    __libcpp_allocate_f72c, __libcpp_allocate_f751, __libcpp_allocate_f916, __libcpp_allocate_f9bb,
    __libcpp_allocate_fb1d, __libcpp_allocate_fb7b, __libcpp_allocate_fc97, __libcpp_allocate_fcca,
    __libcpp_allocate_fcf2, __libcpp_allocate_fe15, __libcpp_allocate_fe3e, __libcpp_allocate_fe65,
    __libcpp_allocate_ff80, __libcpp_allocate_fn, __libcpp_allocate_i16, __libcpp_allocate_i32,
    __libcpp_allocate_i32_ptr, __libcpp_allocate_i8, __libcpp_allocate_i8_ptr, __libcpp_allocate_isize,
    __libcpp_allocate_iterator, __libcpp_allocate_line_info_t, __libcpp_allocate_pair_Global_Context_const_i8_ptr,
    __libcpp_allocate_pair_Handle_Object_Handle_Object, __libcpp_allocate_pair_InstanceType_MapRef,
    __libcpp_allocate_pair_JSDispatchHandle_u16, __libcpp_allocate_pair_Nestability_unique_ptr_Task,
    __libcpp_allocate_pair_Tagged_String__i32, __libcpp_allocate_pair_Tagged_String__i32_ptr,
    __libcpp_allocate_pair_VariableProxy_ptr_i32, __libcpp_allocate_pair_Variable_ptr_Variable_ptr,
    __libcpp_allocate_pair_const_i8_ptr_i32, __libcpp_allocate_pair_fn_void_ptr_ptr,
    __libcpp_allocate_pair_i32_Label_ptr, __libcpp_allocate_pair_i32_String16,
    __libcpp_allocate_pair_i32_V8StackTraceId, __libcpp_allocate_pair_i32_V8StackTraceId_ptr,
    __libcpp_allocate_pair_i32_ValueNode_ptr, __libcpp_allocate_pair_i32_i32, __libcpp_allocate_pair_i32_usize,
    __libcpp_allocate_pair_i8_i8, __libcpp_allocate_pair_span_const_u8_span_const_u8,
    __libcpp_allocate_pair_string_f64, __libcpp_allocate_pair_string_string,
    __libcpp_allocate_pair_u32_CallTargetVector, __libcpp_allocate_pair_u32_WellKnownImport,
    __libcpp_allocate_pair_u32_u32, __libcpp_allocate_pair_u32_u8, __libcpp_allocate_pair_usize_NormalPage_ptr,
    __libcpp_allocate_pair_usize_const_i8_ptr, __libcpp_allocate_pair_usize_u32, __libcpp_allocate_pair_usize_usize,
    __libcpp_allocate_pair_usize_usize_ptr, __libcpp_allocate_shared_ptr_AsyncStackTrace,
    __libcpp_allocate_shared_ptr_Global_Value, __libcpp_allocate_shared_ptr_NativeModule,
    __libcpp_allocate_shared_ptr_SectionBuffer, __libcpp_allocate_shared_ptr_StackFrame,
    __libcpp_allocate_shared_ptr_V8DebuggerScript, __libcpp_allocate_span_const_i8, __libcpp_allocate_ssub_match,
    __libcpp_allocate_string, __libcpp_allocate_string_view, __libcpp_allocate_thread,
    __libcpp_allocate_tuple_Flag_ptr_Flag_ptr, __libcpp_allocate_tuple_u32_u32_u32, __libcpp_allocate_u32,
    __libcpp_allocate_u8, __libcpp_allocate_unique_ptr_AsyncCompileJob, __libcpp_allocate_unique_ptr_BaseSpace,
    __libcpp_allocate_unique_ptr_BlockVector, __libcpp_allocate_unique_ptr_BreakLocation,
    __libcpp_allocate_unique_ptr_CallArgument, __libcpp_allocate_unique_ptr_CoverageRange,
    __libcpp_allocate_unique_ptr_CpuProfile, __libcpp_allocate_unique_ptr_DebugSymbols,
    __libcpp_allocate_unique_ptr_DelayedEventBase, __libcpp_allocate_unique_ptr_DelayedEventBase_ptr,
    __libcpp_allocate_unique_ptr_EntryPreview, __libcpp_allocate_unique_ptr_Evacuator,
    __libcpp_allocate_unique_ptr_FunctionCoverage, __libcpp_allocate_unique_ptr_HeapSnapshot,
    __libcpp_allocate_unique_ptr_IdleTask, __libcpp_allocate_unique_ptr_IdleTask_ptr,
    __libcpp_allocate_unique_ptr_Inspectable, __libcpp_allocate_unique_ptr_Location,
    __libcpp_allocate_unique_ptr_LocationRange, __libcpp_allocate_unique_ptr_Node,
    __libcpp_allocate_unique_ptr_ParallelItem, __libcpp_allocate_unique_ptr_PositionTickInfo,
    __libcpp_allocate_unique_ptr_ProfileNode, __libcpp_allocate_unique_ptr_PropertyDescriptor,
    __libcpp_allocate_unique_ptr_PropertyPreview, __libcpp_allocate_unique_ptr_QueueImpl,
    __libcpp_allocate_unique_ptr_RemoteObject, __libcpp_allocate_unique_ptr_ResolvedBreakpoint,
    __libcpp_allocate_unique_ptr_Scavenger, __libcpp_allocate_unique_ptr_Scope,
    __libcpp_allocate_unique_ptr_ScriptCoverage, __libcpp_allocate_unique_ptr_ScriptPosition,
    __libcpp_allocate_unique_ptr_StackMemory, __libcpp_allocate_unique_ptr_Task,
    __libcpp_allocate_unique_ptr_TaskState, __libcpp_allocate_unique_ptr_Task_ptr,
    __libcpp_allocate_unique_ptr_TraceBufferChunk, __libcpp_allocate_unique_ptr_UpdatingItem,
    __libcpp_allocate_unique_ptr_V8ConsoleMessage, __libcpp_allocate_unique_ptr_V8ConsoleMessage_ptr,
    __libcpp_allocate_unique_ptr_V8DebuggerScript, __libcpp_allocate_unique_ptr_Value,
    __libcpp_allocate_unique_ptr_WasmCode, __libcpp_allocate_unique_ptr_WorkerThread,
    __libcpp_allocate_unique_ptr_i8_array, __libcpp_allocate_usize_ptr, __libcpp_allocate_vector_DeserializationUnit,
    __libcpp_allocate_vector_DeserializationUnit_ptr, __libcpp_allocate_vector_Node_ptr, __libcpp_allocate_vector_Part,
    __libcpp_allocate_vector_ValueType, __libcpp_allocate_vector_u16, __libcpp_allocate_vector_u8,
    __libcpp_allocate_void_ptr, __libcpp_allocate_weak_ptr_NativeModule, __libcpp_deallocate_0090,
    __libcpp_deallocate_00fc, __libcpp_deallocate_0121, __libcpp_deallocate_0187, __libcpp_deallocate_01c2,
    __libcpp_deallocate_0225, __libcpp_deallocate_023d, __libcpp_deallocate_023f, __libcpp_deallocate_0329,
    __libcpp_deallocate_0338, __libcpp_deallocate_03bb, __libcpp_deallocate_05af, __libcpp_deallocate_078d,
    __libcpp_deallocate_07a2, __libcpp_deallocate_07d5, __libcpp_deallocate_07e9, __libcpp_deallocate_082f,
    __libcpp_deallocate_0992, __libcpp_deallocate_0ac5, __libcpp_deallocate_0b5d, __libcpp_deallocate_0bb9,
    __libcpp_deallocate_0c2c, __libcpp_deallocate_0d7a, __libcpp_deallocate_0dbb, __libcpp_deallocate_0e0d,
    __libcpp_deallocate_0f7f, __libcpp_deallocate_0fb3, __libcpp_deallocate_0fd4, __libcpp_deallocate_100b,
    __libcpp_deallocate_1089, __libcpp_deallocate_115e, __libcpp_deallocate_129b, __libcpp_deallocate_12b8,
    __libcpp_deallocate_12ef, __libcpp_deallocate_1399, __libcpp_deallocate_1405, __libcpp_deallocate_1454,
    __libcpp_deallocate_149a, __libcpp_deallocate_1520, __libcpp_deallocate_1598, __libcpp_deallocate_15a3,
    __libcpp_deallocate_15c7, __libcpp_deallocate_1687, __libcpp_deallocate_19d2, __libcpp_deallocate_1b11,
    __libcpp_deallocate_1b28, __libcpp_deallocate_1ca2, __libcpp_deallocate_1d93, __libcpp_deallocate_1ef4,
    __libcpp_deallocate_1fbe, __libcpp_deallocate_1fc7, __libcpp_deallocate_201b, __libcpp_deallocate_2164,
    __libcpp_deallocate_244a, __libcpp_deallocate_2466, __libcpp_deallocate_247f, __libcpp_deallocate_2546,
    __libcpp_deallocate_2551, __libcpp_deallocate_25e5, __libcpp_deallocate_262f, __libcpp_deallocate_26fa,
    __libcpp_deallocate_2721, __libcpp_deallocate_2744, __libcpp_deallocate_275b, __libcpp_deallocate_2822,
    __libcpp_deallocate_282b, __libcpp_deallocate_28bd, __libcpp_deallocate_28c3, __libcpp_deallocate_2945,
    __libcpp_deallocate_29bf, __libcpp_deallocate_29ce, __libcpp_deallocate_29e3, __libcpp_deallocate_2a32,
    __libcpp_deallocate_2ae8, __libcpp_deallocate_2b0e, __libcpp_deallocate_2ba2, __libcpp_deallocate_2d51,
    __libcpp_deallocate_2db5, __libcpp_deallocate_2dd9, __libcpp_deallocate_2e41, __libcpp_deallocate_2eb6,
    __libcpp_deallocate_2fde, __libcpp_deallocate_30a1, __libcpp_deallocate_3132, __libcpp_deallocate_31d3,
    __libcpp_deallocate_31f1, __libcpp_deallocate_321a, __libcpp_deallocate_3241, __libcpp_deallocate_34bc,
    __libcpp_deallocate_3536, __libcpp_deallocate_35b4, __libcpp_deallocate_3a6c, __libcpp_deallocate_3b65,
    __libcpp_deallocate_3b9d, __libcpp_deallocate_3bb4, __libcpp_deallocate_3bb9, __libcpp_deallocate_3bee,
    __libcpp_deallocate_3d39, __libcpp_deallocate_3d5d, __libcpp_deallocate_3dbc, __libcpp_deallocate_3e52,
    __libcpp_deallocate_3eac, __libcpp_deallocate_3ec4, __libcpp_deallocate_3f11, __libcpp_deallocate_3f2d,
    __libcpp_deallocate_3f44, __libcpp_deallocate_404a, __libcpp_deallocate_4065, __libcpp_deallocate_40cf,
    __libcpp_deallocate_4145, __libcpp_deallocate_4152, __libcpp_deallocate_41d9, __libcpp_deallocate_41da,
    __libcpp_deallocate_41e4, __libcpp_deallocate_42e6, __libcpp_deallocate_430f, __libcpp_deallocate_43a8,
    __libcpp_deallocate_4412, __libcpp_deallocate_4688, __libcpp_deallocate_46f0, __libcpp_deallocate_490a,
    __libcpp_deallocate_4973, __libcpp_deallocate_4a29, __libcpp_deallocate_4a38, __libcpp_deallocate_4a3d,
    __libcpp_deallocate_4b53, __libcpp_deallocate_4b5b, __libcpp_deallocate_4bc5, __libcpp_deallocate_4c6c,
    __libcpp_deallocate_4d06, __libcpp_deallocate_4d66, __libcpp_deallocate_4dc3, __libcpp_deallocate_4dcd,
    __libcpp_deallocate_4e0e, __libcpp_deallocate_4f3f, __libcpp_deallocate_4f4b, __libcpp_deallocate_4f61,
    __libcpp_deallocate_5009, __libcpp_deallocate_50f8, __libcpp_deallocate_512a, __libcpp_deallocate_5132,
    __libcpp_deallocate_524c, __libcpp_deallocate_5297, __libcpp_deallocate_5348, __libcpp_deallocate_5467,
    __libcpp_deallocate_554f, __libcpp_deallocate_55ab, __libcpp_deallocate_5677, __libcpp_deallocate_5690,
    __libcpp_deallocate_5741, __libcpp_deallocate_57db, __libcpp_deallocate_5933, __libcpp_deallocate_597f,
    __libcpp_deallocate_59ba, __libcpp_deallocate_5a1b, __libcpp_deallocate_5ac1, __libcpp_deallocate_5aff,
    __libcpp_deallocate_5b81, __libcpp_deallocate_5db4, __libcpp_deallocate_5e23, __libcpp_deallocate_5e4b,
    __libcpp_deallocate_5f43, __libcpp_deallocate_6015, __libcpp_deallocate_60bd, __libcpp_deallocate_60f1,
    __libcpp_deallocate_60f2, __libcpp_deallocate_6176, __libcpp_deallocate_620b, __libcpp_deallocate_621c,
    __libcpp_deallocate_6266, __libcpp_deallocate_62ff, __libcpp_deallocate_63b0, __libcpp_deallocate_6443,
    __libcpp_deallocate_6482, __libcpp_deallocate_6505, __libcpp_deallocate_6510, __libcpp_deallocate_6524,
    __libcpp_deallocate_653d, __libcpp_deallocate_65ba, __libcpp_deallocate_6616, __libcpp_deallocate_6692,
    __libcpp_deallocate_66cb, __libcpp_deallocate_678b, __libcpp_deallocate_685f, __libcpp_deallocate_6886,
    __libcpp_deallocate_6972, __libcpp_deallocate_69ea, __libcpp_deallocate_6a00, __libcpp_deallocate_6a8e,
    __libcpp_deallocate_6aa0, __libcpp_deallocate_6abc, __libcpp_deallocate_6af4, __libcpp_deallocate_6c42,
    __libcpp_deallocate_6ca9, __libcpp_deallocate_6e32, __libcpp_deallocate_6e8d, __libcpp_deallocate_6e91,
    __libcpp_deallocate_6ee1, __libcpp_deallocate_6fbd, __libcpp_deallocate_701b, __libcpp_deallocate_706a,
    __libcpp_deallocate_70ee, __libcpp_deallocate_717b, __libcpp_deallocate_71ae, __libcpp_deallocate_7297,
    __libcpp_deallocate_72fe, __libcpp_deallocate_7325, __libcpp_deallocate_732d, __libcpp_deallocate_7422,
    __libcpp_deallocate_7497, __libcpp_deallocate_7514, __libcpp_deallocate_75a3, __libcpp_deallocate_7602,
    __libcpp_deallocate_76c5, __libcpp_deallocate_77ba, __libcpp_deallocate_7806, __libcpp_deallocate_7816,
    __libcpp_deallocate_7898, __libcpp_deallocate_7946, __libcpp_deallocate_797b, __libcpp_deallocate_7a24,
    __libcpp_deallocate_7afc, __libcpp_deallocate_7b22, __libcpp_deallocate_7b92, __libcpp_deallocate_7c45,
    __libcpp_deallocate_7cf1, __libcpp_deallocate_7d95, __libcpp_deallocate_7df4, __libcpp_deallocate_7f0a,
    __libcpp_deallocate_7f4c, __libcpp_deallocate_7f55, __libcpp_deallocate_8150, __libcpp_deallocate_83b3,
    __libcpp_deallocate_8427, __libcpp_deallocate_8486, __libcpp_deallocate_857a, __libcpp_deallocate_8830,
    __libcpp_deallocate_8920, __libcpp_deallocate_8a2c, __libcpp_deallocate_8aa1, __libcpp_deallocate_8ae1,
    __libcpp_deallocate_8b8a, __libcpp_deallocate_8bb4, __libcpp_deallocate_8bd3, __libcpp_deallocate_8c22,
    __libcpp_deallocate_8c58, __libcpp_deallocate_8c63, __libcpp_deallocate_8d0c, __libcpp_deallocate_8d33,
    __libcpp_deallocate_8d35, __libcpp_deallocate_8dfe, __libcpp_deallocate_8e1a, __libcpp_deallocate_8f7e,
    __libcpp_deallocate_8f8b, __libcpp_deallocate_8ff5, __libcpp_deallocate_9084, __libcpp_deallocate_908e,
    __libcpp_deallocate_916e, __libcpp_deallocate_9248, __libcpp_deallocate_92d8, __libcpp_deallocate_931f,
    __libcpp_deallocate_93d4, __libcpp_deallocate_9592, __libcpp_deallocate_95a5, __libcpp_deallocate_966c,
    __libcpp_deallocate_96ba, __libcpp_deallocate_96d1, __libcpp_deallocate_97a1, __libcpp_deallocate_97ab,
    __libcpp_deallocate_986e, __libcpp_deallocate_98ef, __libcpp_deallocate_990f, __libcpp_deallocate_999a,
    __libcpp_deallocate_9b84, __libcpp_deallocate_9c76, __libcpp_deallocate_9cd2, __libcpp_deallocate_9d2e,
    __libcpp_deallocate_9d37, __libcpp_deallocate_9dba, __libcpp_deallocate_9e25, __libcpp_deallocate_9e6f,
    __libcpp_deallocate_9eca, __libcpp_deallocate_9f1e, __libcpp_deallocate_AddressRegion,
    __libcpp_deallocate_AlignedType_4, __libcpp_deallocate_Allocation, __libcpp_deallocate_AllocationObserverCounter,
    __libcpp_deallocate_AllocationObserver_ptr, __libcpp_deallocate_AllocationTraceNode_ptr,
    __libcpp_deallocate_BackrefLocation, __libcpp_deallocate_BasePage_ptr, __libcpp_deallocate_BaselineCompilerTask,
    __libcpp_deallocate_BigUnit, __libcpp_deallocate_Block, __libcpp_deallocate_Builtin,
    __libcpp_deallocate_BuiltinDensitySlot, __libcpp_deallocate_BuiltinLookupEntry,
    __libcpp_deallocate_BytecodeArgument, __libcpp_deallocate_BytecodeArgumentCheck,
    __libcpp_deallocate_BytecodeArgumentMapping, __libcpp_deallocate_CachedDebuggingCode,
    __libcpp_deallocate_CachedScript, __libcpp_deallocate_CachedScript_ptr, __libcpp_deallocate_CallTarget,
    __libcpp_deallocate_CanonicalTypeIndex, __libcpp_deallocate_Case, __libcpp_deallocate_CaseInfo,
    __libcpp_deallocate_CharacterRange, __libcpp_deallocate_Cluster_ptr, __libcpp_deallocate_CodeCommentEntry,
    __libcpp_deallocate_CodeEntryAndPosition, __libcpp_deallocate_CodeEntry_ptr, __libcpp_deallocate_CodeSpaceData,
    __libcpp_deallocate_CompiledWasmModule, __libcpp_deallocate_ConcurrentMajorSweeper,
    __libcpp_deallocate_ConcurrentMinorSweeper, __libcpp_deallocate_ContainerState,
    __libcpp_deallocate_ContextChainElement, __libcpp_deallocate_ContextWorklistPair,
    __libcpp_deallocate_ContinuationRecord, __libcpp_deallocate_ControlNode_ptr, __libcpp_deallocate_CoverageBlock,
    __libcpp_deallocate_CoverageFunction, __libcpp_deallocate_CoverageScript, __libcpp_deallocate_CpuProfileDeoptFrame,
    __libcpp_deallocate_CpuProfileDeoptInfo, __libcpp_deallocate_CustomSectionOffset,
    __libcpp_deallocate_CustomSpaceIndex, __libcpp_deallocate_DebugSymbols, __libcpp_deallocate_DeferredCodeInfo_ptr,
    __libcpp_deallocate_DeferredFinalizationJobData, __libcpp_deallocate_DeinterleaveLoad,
    __libcpp_deallocate_DeinterleaveLoadCandidate, __libcpp_deallocate_DeinterleaveLoadShuffle,
    __libcpp_deallocate_DelayedEntry, __libcpp_deallocate_DeoptimizationLiteral,
    __libcpp_deallocate_DeserializationUnit, __libcpp_deallocate_DictionaryValue_ptr,
    __libcpp_deallocate_DirectHandleUnchecked_BigInt, __libcpp_deallocate_DirectHandleUnchecked_HeapObject,
    __libcpp_deallocate_DirectHandleUnchecked_JSAny, __libcpp_deallocate_DirectHandleUnchecked_JSPromise,
    __libcpp_deallocate_DirectHandleUnchecked_JSReceiver, __libcpp_deallocate_DirectHandleUnchecked_Map,
    __libcpp_deallocate_DirectHandleUnchecked_Object, __libcpp_deallocate_DirectHandleUnchecked_Script,
    __libcpp_deallocate_DirectHandleUnchecked_String_, __libcpp_deallocate_DisassemblyChunk,
    __libcpp_deallocate_DotCandidate, __libcpp_deallocate_EagerDeoptInfo_ptr, __libcpp_deallocate_ElementsKind,
    __libcpp_deallocate_EntryBuilder, __libcpp_deallocate_EntryInfo, __libcpp_deallocate_EntryMirror,
    __libcpp_deallocate_EntrySourceLocation, __libcpp_deallocate_EnvelopeEncoder, __libcpp_deallocate_ExportData,
    __libcpp_deallocate_ExternalPointerRegistryEntry, __libcpp_deallocate_ExternalPointerSlot,
    __libcpp_deallocate_Flag, __libcpp_deallocate_Flag_ptr, __libcpp_deallocate_FormatArgImpl,
    __libcpp_deallocate_FrameSummary, __libcpp_deallocate_FunctionInfo_ptr, __libcpp_deallocate_FunctionLiteral_ptr,
    __libcpp_deallocate_GCRootsProvider_ptr, __libcpp_deallocate_GeneratorSplitEdge,
    __libcpp_deallocate_GlobalTraceEntry, __libcpp_deallocate_Global_ArrayBuffer, __libcpp_deallocate_Global_Object,
    __libcpp_deallocate_Global_Script, __libcpp_deallocate_Global_String_, __libcpp_deallocate_Handle_BytecodeArray,
    __libcpp_deallocate_Handle_Code, __libcpp_deallocate_Handle_HeapObject, __libcpp_deallocate_Handle_JSFunction,
    __libcpp_deallocate_Handle_JSObject, __libcpp_deallocate_Handle_JSTypedArray, __libcpp_deallocate_Handle_Map,
    __libcpp_deallocate_Handle_NativeContext, __libcpp_deallocate_Handle_Object,
    __libcpp_deallocate_Handle_PrototypeInfo, __libcpp_deallocate_Handle_ScopeInfo, __libcpp_deallocate_Handle_Script,
    __libcpp_deallocate_Handle_SharedFunctionInfo, __libcpp_deallocate_HeapBase_ptr, __libcpp_deallocate_HeapEntry,
    __libcpp_deallocate_HeapEntry_ptr, __libcpp_deallocate_HeapGraphEdge, __libcpp_deallocate_HeapGraphEdge_ptr,
    __libcpp_deallocate_HeapObjectAllocationTracker_ptr, __libcpp_deallocate_HeapObjectReferenceType,
    __libcpp_deallocate_HeapSnapshotTask_ptr, __libcpp_deallocate_HeapStatsUpdate,
    __libcpp_deallocate_InlinedFunctionHolder, __libcpp_deallocate_InliningTree_ptr, __libcpp_deallocate_Instr,
    __libcpp_deallocate_InstructionOperand, __libcpp_deallocate_InternalPropertyMirror,
    __libcpp_deallocate_IsCompiledScope, __libcpp_deallocate_Isolate_ptr, __libcpp_deallocate_JSDispatchHandle,
    __libcpp_deallocate_Job_ptr, __libcpp_deallocate_JsonProperty, __libcpp_deallocate_JumpInfo,
    __libcpp_deallocate_JumpTableInfoEntry, __libcpp_deallocate_LabelInfo, __libcpp_deallocate_Label_ptr,
    __libcpp_deallocate_LargePage_ptr, __libcpp_deallocate_LayoutDescription, __libcpp_deallocate_LazyDeoptInfo_ptr,
    __libcpp_deallocate_LiftoffRegister, __libcpp_deallocate_LiftoffVarState, __libcpp_deallocate_Line,
    __libcpp_deallocate_LineTick, __libcpp_deallocate_Local, __libcpp_deallocate_LocalHeap_ptr,
    __libcpp_deallocate_LocalUnchecked_Array, __libcpp_deallocate_LocalUnchecked_Context,
    __libcpp_deallocate_LocalUnchecked_Message, __libcpp_deallocate_LocalUnchecked_Module,
    __libcpp_deallocate_LocalUnchecked_Name, __libcpp_deallocate_LocalUnchecked_Object,
    __libcpp_deallocate_LocalUnchecked_Value, __libcpp_deallocate_Local_Value, __libcpp_deallocate_Locale,
    __libcpp_deallocate_LogEventListener_ptr, __libcpp_deallocate_LoopHeader, __libcpp_deallocate_LoopUsedNodes,
    __libcpp_deallocate_MachineRepresentation, __libcpp_deallocate_MachineType, __libcpp_deallocate_MaglevVariableInfo,
    __libcpp_deallocate_MapRef, __libcpp_deallocate_MarkingItem, __libcpp_deallocate_MeasureUnit,
    __libcpp_deallocate_MemoryRange, __libcpp_deallocate_MemoryRepresentation, __libcpp_deallocate_MemoryTraceEntry,
    __libcpp_deallocate_MigrationObserver_ptr, __libcpp_deallocate_ModuleTypeIndex, __libcpp_deallocate_Move,
    __libcpp_deallocate_MoveListener_ptr, __libcpp_deallocate_MoveOperands_ptr, __libcpp_deallocate_MutablePage_ptr,
    __libcpp_deallocate_Name, __libcpp_deallocate_NameMap, __libcpp_deallocate_NarrowShuffleCandidate,
    __libcpp_deallocate_NewCompiledDataForCachedSfi, __libcpp_deallocate_Node, __libcpp_deallocate_NodeBase_ptr,
    __libcpp_deallocate_Node_ptr_ptr, __libcpp_deallocate_NonblockingPriorityUnit,
    __libcpp_deallocate_NormalPageSpace_ptr, __libcpp_deallocate_NumberFormatSpan, __libcpp_deallocate_ObjectData,
    __libcpp_deallocate_ObjectPosition, __libcpp_deallocate_ObjectStatsEntry, __libcpp_deallocate_OpIndex,
    __libcpp_deallocate_PageMemoryRegion_ptr, __libcpp_deallocate_PageStatistics, __libcpp_deallocate_ParallelItem_ptr,
    __libcpp_deallocate_Part, __libcpp_deallocate_PatternData, __libcpp_deallocate_PatternItem,
    __libcpp_deallocate_PatternMap, __libcpp_deallocate_PendingPhantomCallback,
    __libcpp_deallocate_PerClientSafepointData, __libcpp_deallocate_PinnedObjectEntry, __libcpp_deallocate_PooledPage,
    __libcpp_deallocate_PooledVirtualMemory, __libcpp_deallocate_Position, __libcpp_deallocate_PreFinalizer,
    __libcpp_deallocate_PrivateMember, __libcpp_deallocate_PrivatePropertyMirror,
    __libcpp_deallocate_ProfileDescriptor, __libcpp_deallocate_ProfileNode_ptr, __libcpp_deallocate_PropertyDescriptor,
    __libcpp_deallocate_PropertyMirror, __libcpp_deallocate_ReadOnlyPage_ptr, __libcpp_deallocate_RecGroup,
    __libcpp_deallocate_RefTypeKind, __libcpp_deallocate_RegisterRepresentation, __libcpp_deallocate_ReplacementPart,
    __libcpp_deallocate_Sample, __libcpp_deallocate_SampleInfo, __libcpp_deallocate_SampleInfo_ptr,
    __libcpp_deallocate_Sampler_ptr, __libcpp_deallocate_ScheduleGraphNode_ptr, __libcpp_deallocate_Scope_ptr,
    __libcpp_deallocate_ScriptData, __libcpp_deallocate_SerializableContext,
    __libcpp_deallocate_SerializeEmbedderFieldsCallback, __libcpp_deallocate_SharedFunctionInfoAndCount,
    __libcpp_deallocate_Slot, __libcpp_deallocate_SmallVector_OpIndex_2, __libcpp_deallocate_SnapshotData_ptr,
    __libcpp_deallocate_SourcePositionInfo, __libcpp_deallocate_SourcePositionTuple,
    __libcpp_deallocate_SourceScopeInfo, __libcpp_deallocate_SourceScopeUse, __libcpp_deallocate_SpaceStatistics,
    __libcpp_deallocate_SpillSlotInfo, __libcpp_deallocate_StackEntry, __libcpp_deallocate_StackTraceDebugDetails,
    __libcpp_deallocate_StartupData, __libcpp_deallocate_StatsScope_ptr, __libcpp_deallocate_Stream,
    __libcpp_deallocate_String16, __libcpp_deallocate_SweepingState, __libcpp_deallocate_SweptPageState,
    __libcpp_deallocate_TaggedImpl_1_usize, __libcpp_deallocate_Tagged_Context, __libcpp_deallocate_Tagged_HeapObject,
    __libcpp_deallocate_Tagged_Map, __libcpp_deallocate_Tagged_Object, __libcpp_deallocate_Tagged_SharedFunctionInfo,
    __libcpp_deallocate_Tagged_String_, __libcpp_deallocate_Tagged_WeakArrayList, __libcpp_deallocate_TimeInterval,
    __libcpp_deallocate_TracedNodeBlock_ptr, __libcpp_deallocate_TranslatedFrame, __libcpp_deallocate_TranslatedValue,
    __libcpp_deallocate_TrustedPointerRegistryEntry, __libcpp_deallocate_TrustedPointerTableEntry_ptr,
    __libcpp_deallocate_TurbofanCompilationJob_ptr, __libcpp_deallocate_TurbofanCompilationJob_ptr_ptr,
    __libcpp_deallocate_TypeDefinition, __libcpp_deallocate_TypedSlot, __libcpp_deallocate_UnicodeString,
    __libcpp_deallocate_UniqueArray_i8, __libcpp_deallocate_UnpublishedWasmCode, __libcpp_deallocate_UntaggingKind,
    __libcpp_deallocate_UseCounterFeature, __libcpp_deallocate_V8StackFrame, __libcpp_deallocate_V8StackTraceId,
    __libcpp_deallocate_V8URLBreakpoint, __libcpp_deallocate_V_Any, __libcpp_deallocate_V_BigInt,
    __libcpp_deallocate_V_Boolean, __libcpp_deallocate_V_Float64, __libcpp_deallocate_V_HeapObject,
    __libcpp_deallocate_V_InternalizedString, __libcpp_deallocate_V_Map, __libcpp_deallocate_V_Number,
    __libcpp_deallocate_V_Object, __libcpp_deallocate_V_Smi, __libcpp_deallocate_V_String_,
    __libcpp_deallocate_V_Union_HeapNumber_Undefined, __libcpp_deallocate_V_Union_Smi_HeapNumber_Undefined,
    __libcpp_deallocate_V_WasmFuncRef, __libcpp_deallocate_V_Word32, __libcpp_deallocate_V_Word64,
    __libcpp_deallocate_ValueNode_ptr, __libcpp_deallocate_ValueToMaterialize, __libcpp_deallocate_ValueType,
    __libcpp_deallocate_Vector_const_i8, __libcpp_deallocate_Vector_const_u8, __libcpp_deallocate_VirtualMemory,
    __libcpp_deallocate_VirtualObject_ptr, __libcpp_deallocate_WasmCode_ptr, __libcpp_deallocate_WasmCompilationResult,
    __libcpp_deallocate_WasmCompilationUnit, __libcpp_deallocate_WasmDataSegment, __libcpp_deallocate_WasmElemSegment,
    __libcpp_deallocate_WasmExport, __libcpp_deallocate_WasmFunction, __libcpp_deallocate_WasmFunctionBuilder_ptr,
    __libcpp_deallocate_WasmGlobal, __libcpp_deallocate_WasmImport, __libcpp_deallocate_WasmInitExpr,
    __libcpp_deallocate_WasmMemory, __libcpp_deallocate_WasmStringRefLiteral, __libcpp_deallocate_WasmTable,
    __libcpp_deallocate_WasmTag, __libcpp_deallocate_WeakScriptHandle, __libcpp_deallocate_WellKnownImport,
    __libcpp_deallocate_WireBytesRef, __libcpp_deallocate_WorkerThread_ptr, __libcpp_deallocate_Zone_ptr,
    __libcpp_deallocate___hash_node_Builtin_void_ptr, __libcpp_deallocate___hash_node_Isolate_ptr_void_ptr,
    __libcpp_deallocate___hash_node_Node_ptr_void_ptr, __libcpp_deallocate___hash_node_String16_void_ptr,
    __libcpp_deallocate___hash_node_WeakPtr_ptr_void_ptr, __libcpp_deallocate___hash_node_i32_ptr_void_ptr,
    __libcpp_deallocate___hash_node_i32_void_ptr, __libcpp_deallocate___hash_node_u32_void_ptr,
    __libcpp_deallocate___hash_node_void_ptr_void_ptr, __libcpp_deallocate___list_node_Request_void_ptr,
    __libcpp_deallocate___state_i8, __libcpp_deallocate___state_i8_ptr,
    __libcpp_deallocate___tree_node_Builtin_void_ptr, __libcpp_deallocate___tree_node_Node_ptr_void_ptr,
    __libcpp_deallocate___tree_node_RpoNumber_void_ptr, __libcpp_deallocate___tree_node_String16_void_ptr,
    __libcpp_deallocate___tree_node_i32_void_ptr, __libcpp_deallocate___tree_node_string_view_void_ptr,
    __libcpp_deallocate___tree_node_string_void_ptr, __libcpp_deallocate___tree_node_u16_void_ptr,
    __libcpp_deallocate___tree_node_u32_void_ptr, __libcpp_deallocate___tree_node_usize_void_ptr,
    __libcpp_deallocate___tree_node_void_ptr_void_ptr, __libcpp_deallocate_a10f, __libcpp_deallocate_a1bc,
    __libcpp_deallocate_a20e, __libcpp_deallocate_a20f, __libcpp_deallocate_a2f2, __libcpp_deallocate_a320,
    __libcpp_deallocate_a4b1, __libcpp_deallocate_a6f0, __libcpp_deallocate_a766, __libcpp_deallocate_a7f0,
    __libcpp_deallocate_a7f7, __libcpp_deallocate_a7fd, __libcpp_deallocate_a811, __libcpp_deallocate_a884,
    __libcpp_deallocate_a942, __libcpp_deallocate_a9cb, __libcpp_deallocate_a9da, __libcpp_deallocate_a9f0,
    __libcpp_deallocate_ab6c, __libcpp_deallocate_ac02, __libcpp_deallocate_ac80, __libcpp_deallocate_ac89,
    __libcpp_deallocate_acf3, __libcpp_deallocate_ad17, __libcpp_deallocate_ad9b, __libcpp_deallocate_ae39,
    __libcpp_deallocate_af8f, __libcpp_deallocate_afc4, __libcpp_deallocate_b03f, __libcpp_deallocate_b0db,
    __libcpp_deallocate_b20f, __libcpp_deallocate_b210, __libcpp_deallocate_b23a, __libcpp_deallocate_b2a9,
    __libcpp_deallocate_b3b9, __libcpp_deallocate_b50b, __libcpp_deallocate_b50c, __libcpp_deallocate_b56b,
    __libcpp_deallocate_b5c9, __libcpp_deallocate_b606, __libcpp_deallocate_b60d, __libcpp_deallocate_b7a5,
    __libcpp_deallocate_b840, __libcpp_deallocate_b861, __libcpp_deallocate_b8c5, __libcpp_deallocate_b8d2,
    __libcpp_deallocate_b90b, __libcpp_deallocate_b938, __libcpp_deallocate_ba81, __libcpp_deallocate_bb93,
    __libcpp_deallocate_bc33, __libcpp_deallocate_bc67, __libcpp_deallocate_bcc4, __libcpp_deallocate_bd6d,
    __libcpp_deallocate_bdc4, __libcpp_deallocate_be4b, __libcpp_deallocate_be5e, __libcpp_deallocate_be6b,
    __libcpp_deallocate_bec6, __libcpp_deallocate_bf2c, __libcpp_deallocate_bool, __libcpp_deallocate_c0aa,
    __libcpp_deallocate_c0ca, __libcpp_deallocate_c10a, __libcpp_deallocate_c135, __libcpp_deallocate_c1b0,
    __libcpp_deallocate_c20f, __libcpp_deallocate_c27c, __libcpp_deallocate_c2d9, __libcpp_deallocate_c41e,
    __libcpp_deallocate_c50f, __libcpp_deallocate_c6d0, __libcpp_deallocate_c792, __libcpp_deallocate_c7a5,
    __libcpp_deallocate_c7e7, __libcpp_deallocate_c8fe, __libcpp_deallocate_c906, __libcpp_deallocate_c94a,
    __libcpp_deallocate_c9ac, __libcpp_deallocate_c9ef, __libcpp_deallocate_ca47, __libcpp_deallocate_ca5f,
    __libcpp_deallocate_ca90, __libcpp_deallocate_cab6, __libcpp_deallocate_cb11, __libcpp_deallocate_cb9d,
    __libcpp_deallocate_ccdb, __libcpp_deallocate_cd02, __libcpp_deallocate_cd1c, __libcpp_deallocate_ce1d,
    __libcpp_deallocate_ce71, __libcpp_deallocate_ce74, __libcpp_deallocate_cf77, __libcpp_deallocate_cfd9,
    __libcpp_deallocate_const_BasicBlock_ptr, __libcpp_deallocate_const_Block_ptr,
    __libcpp_deallocate_const_CompilationDependency_ptr, __libcpp_deallocate_const_CpuProfileNode_ptr,
    __libcpp_deallocate_const_FrameStateOp_ptr, __libcpp_deallocate_const_HeapObjectHeader_ptr,
    __libcpp_deallocate_const_NodeBase_ptr, __libcpp_deallocate_const_Operation_ptr,
    __libcpp_deallocate_const_ProfileNode_ptr, __libcpp_deallocate_const_VirtualObject_ptr,
    __libcpp_deallocate_const_i8_ptr, __libcpp_deallocate_csub_match, __libcpp_deallocate_d01c,
    __libcpp_deallocate_d088, __libcpp_deallocate_d0c7, __libcpp_deallocate_d10d, __libcpp_deallocate_d25b,
    __libcpp_deallocate_d288, __libcpp_deallocate_d2b7, __libcpp_deallocate_d2f6, __libcpp_deallocate_d30f,
    __libcpp_deallocate_d39f, __libcpp_deallocate_d5b8, __libcpp_deallocate_d5ee, __libcpp_deallocate_d60f,
    __libcpp_deallocate_d654, __libcpp_deallocate_d696, __libcpp_deallocate_d6d0, __libcpp_deallocate_d74a,
    __libcpp_deallocate_d7b8, __libcpp_deallocate_d7f4, __libcpp_deallocate_d822, __libcpp_deallocate_d87b,
    __libcpp_deallocate_d897, __libcpp_deallocate_d9a7, __libcpp_deallocate_dbd3, __libcpp_deallocate_dbe1,
    __libcpp_deallocate_dbef, __libcpp_deallocate_dd28, __libcpp_deallocate_de70, __libcpp_deallocate_de80,
    __libcpp_deallocate_dfdb, __libcpp_deallocate_e024, __libcpp_deallocate_e05f, __libcpp_deallocate_e115,
    __libcpp_deallocate_e31e, __libcpp_deallocate_e378, __libcpp_deallocate_e4f5, __libcpp_deallocate_e572,
    __libcpp_deallocate_e59f, __libcpp_deallocate_e7f1, __libcpp_deallocate_e821, __libcpp_deallocate_e8c5,
    __libcpp_deallocate_e992, __libcpp_deallocate_ea13, __libcpp_deallocate_eadf, __libcpp_deallocate_eb02,
    __libcpp_deallocate_eb51, __libcpp_deallocate_eb61, __libcpp_deallocate_eb7a, __libcpp_deallocate_eb8a,
    __libcpp_deallocate_ec24, __libcpp_deallocate_ed27, __libcpp_deallocate_ed7d, __libcpp_deallocate_ed81,
    __libcpp_deallocate_ed89, __libcpp_deallocate_ef02, __libcpp_deallocate_f048, __libcpp_deallocate_f0fb,
    __libcpp_deallocate_f199, __libcpp_deallocate_f1ac, __libcpp_deallocate_f204, __libcpp_deallocate_f269,
    __libcpp_deallocate_f26f, __libcpp_deallocate_f32, __libcpp_deallocate_f555, __libcpp_deallocate_f5a9,
    __libcpp_deallocate_f624, __libcpp_deallocate_f64, __libcpp_deallocate_f67a, __libcpp_deallocate_f6b9,
    __libcpp_deallocate_f7ea, __libcpp_deallocate_f997, __libcpp_deallocate_f9b8, __libcpp_deallocate_fabb,
    __libcpp_deallocate_fbf8, __libcpp_deallocate_fc76, __libcpp_deallocate_fcf8, __libcpp_deallocate_fd56,
    __libcpp_deallocate_fe60, __libcpp_deallocate_fe6b, __libcpp_deallocate_fe79, __libcpp_deallocate_feb0,
    __libcpp_deallocate_fee7, __libcpp_deallocate_ff50, __libcpp_deallocate_ff59, __libcpp_deallocate_fn,
    __libcpp_deallocate_i16, __libcpp_deallocate_i32, __libcpp_deallocate_i32_ptr, __libcpp_deallocate_i8,
    __libcpp_deallocate_i8_ptr, __libcpp_deallocate_isize, __libcpp_deallocate_isize_ptr, __libcpp_deallocate_iterator,
    __libcpp_deallocate_line_info_t, __libcpp_deallocate_pair_Global_Context_const_i8_ptr,
    __libcpp_deallocate_pair_Handle_Object_Handle_Object, __libcpp_deallocate_pair_InstanceType_MapRef,
    __libcpp_deallocate_pair_JSDispatchHandle_u16, __libcpp_deallocate_pair_Nestability_unique_ptr_Task,
    __libcpp_deallocate_pair_Tagged_String__i32, __libcpp_deallocate_pair_Tagged_String__i32_ptr,
    __libcpp_deallocate_pair_VariableProxy_ptr_i32, __libcpp_deallocate_pair_Variable_ptr_Variable_ptr,
    __libcpp_deallocate_pair_const_i8_ptr_i32, __libcpp_deallocate_pair_fn_void_ptr_ptr,
    __libcpp_deallocate_pair_i32_Label_ptr, __libcpp_deallocate_pair_i32_String16,
    __libcpp_deallocate_pair_i32_V8StackTraceId, __libcpp_deallocate_pair_i32_V8StackTraceId_ptr,
    __libcpp_deallocate_pair_i32_ValueNode_ptr, __libcpp_deallocate_pair_i32_i32, __libcpp_deallocate_pair_i32_usize,
    __libcpp_deallocate_pair_i8_i8, __libcpp_deallocate_pair_span_const_u8_span_const_u8,
    __libcpp_deallocate_pair_string_f64, __libcpp_deallocate_pair_string_string,
    __libcpp_deallocate_pair_u32_CallTargetVector, __libcpp_deallocate_pair_u32_WellKnownImport,
    __libcpp_deallocate_pair_u32_u32, __libcpp_deallocate_pair_u32_u8, __libcpp_deallocate_pair_usize_NormalPage_ptr,
    __libcpp_deallocate_pair_usize_const_i8_ptr, __libcpp_deallocate_pair_usize_u32,
    __libcpp_deallocate_pair_usize_usize, __libcpp_deallocate_pair_usize_usize_ptr,
    __libcpp_deallocate_shared_ptr_AsyncStackTrace, __libcpp_deallocate_shared_ptr_Global_Value,
    __libcpp_deallocate_shared_ptr_NativeModule, __libcpp_deallocate_shared_ptr_SectionBuffer,
    __libcpp_deallocate_shared_ptr_StackFrame, __libcpp_deallocate_shared_ptr_V8DebuggerScript,
    __libcpp_deallocate_span_const_i8, __libcpp_deallocate_ssub_match, __libcpp_deallocate_string,
    __libcpp_deallocate_string_view, __libcpp_deallocate_thread, __libcpp_deallocate_tuple_Flag_ptr_Flag_ptr,
    __libcpp_deallocate_tuple_u32_u32_u32, __libcpp_deallocate_u32, __libcpp_deallocate_u8,
    __libcpp_deallocate_unique_ptr_AsyncCompileJob, __libcpp_deallocate_unique_ptr_BaseSpace,
    __libcpp_deallocate_unique_ptr_BlockVector, __libcpp_deallocate_unique_ptr_BreakLocation,
    __libcpp_deallocate_unique_ptr_CallArgument, __libcpp_deallocate_unique_ptr_CoverageRange,
    __libcpp_deallocate_unique_ptr_CpuProfile, __libcpp_deallocate_unique_ptr_CustomSpaceBase,
    __libcpp_deallocate_unique_ptr_DebugSymbols, __libcpp_deallocate_unique_ptr_DelayedEventBase,
    __libcpp_deallocate_unique_ptr_DelayedEventBase_ptr, __libcpp_deallocate_unique_ptr_EntryPreview,
    __libcpp_deallocate_unique_ptr_Evacuator, __libcpp_deallocate_unique_ptr_FunctionCoverage,
    __libcpp_deallocate_unique_ptr_HeapSnapshot, __libcpp_deallocate_unique_ptr_IdleTask,
    __libcpp_deallocate_unique_ptr_IdleTask_ptr, __libcpp_deallocate_unique_ptr_Inspectable,
    __libcpp_deallocate_unique_ptr_Location, __libcpp_deallocate_unique_ptr_LocationRange,
    __libcpp_deallocate_unique_ptr_Node, __libcpp_deallocate_unique_ptr_ParallelItem,
    __libcpp_deallocate_unique_ptr_PositionTickInfo, __libcpp_deallocate_unique_ptr_ProfileNode,
    __libcpp_deallocate_unique_ptr_PropertyDescriptor, __libcpp_deallocate_unique_ptr_PropertyPreview,
    __libcpp_deallocate_unique_ptr_QueueImpl, __libcpp_deallocate_unique_ptr_RemoteObject,
    __libcpp_deallocate_unique_ptr_ResolvedBreakpoint, __libcpp_deallocate_unique_ptr_Scavenger,
    __libcpp_deallocate_unique_ptr_Scope, __libcpp_deallocate_unique_ptr_ScriptCoverage,
    __libcpp_deallocate_unique_ptr_ScriptPosition, __libcpp_deallocate_unique_ptr_StackMemory,
    __libcpp_deallocate_unique_ptr_Task, __libcpp_deallocate_unique_ptr_TaskState,
    __libcpp_deallocate_unique_ptr_Task_ptr, __libcpp_deallocate_unique_ptr_TraceBufferChunk,
    __libcpp_deallocate_unique_ptr_UpdatingItem, __libcpp_deallocate_unique_ptr_V8ConsoleMessage,
    __libcpp_deallocate_unique_ptr_V8ConsoleMessage_ptr, __libcpp_deallocate_unique_ptr_V8DebuggerScript,
    __libcpp_deallocate_unique_ptr_Value, __libcpp_deallocate_unique_ptr_WasmCode,
    __libcpp_deallocate_unique_ptr_WorkerThread, __libcpp_deallocate_unique_ptr_i8_array, __libcpp_deallocate_usize,
    __libcpp_deallocate_usize_ptr, __libcpp_deallocate_vector_DeserializationUnit,
    __libcpp_deallocate_vector_DeserializationUnit_ptr, __libcpp_deallocate_vector_Node_ptr,
    __libcpp_deallocate_vector_Part, __libcpp_deallocate_vector_ValueType, __libcpp_deallocate_vector_u16,
    __libcpp_deallocate_vector_u8, __libcpp_deallocate_void_ptr, __libcpp_deallocate_weak_ptr_NativeModule,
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
use crate::src::regexp::regexp_ast::CharacterRange;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_DecodedLocalEntry_92a36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_DecodedLocalEntry_4b28a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Entry_f5b9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Entry_e4865 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Entry_2fd08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LoopHeader {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ScriptData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_ptr_7c41a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_f7dd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StackTraceDebugDetails {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AlignedType_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FormatArgImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_u16_bd7c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i8_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_HeapObjectHeader_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_CpuProfileNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5010 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_AstRawString_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_ProfileNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_CompilationDependency_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_FrameStateOp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Operation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_PackNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_NodeBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_VirtualObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CustomSpaceIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectStatsEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PageStatistics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SpaceStatistics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SweptPageState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SweepingState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BasePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1ee2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapObjectHeader_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MoveListener_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_NormalPage_ptr_d561b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NormalPageSpace_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PageMemoryRegion_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AllocationObserver_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ab11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_IncrementalMarkingSchedule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Local {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BreakIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Collator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DateIntervalFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ListFormatter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Locale {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MeasureUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RelativeDateTimeFormatter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SimpleDateFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UnicodeString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalizedNumberFormatter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_isize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___empty_state_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4940 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_72a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ec19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0e29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1141 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_94f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8d95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fc6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_i32_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_i32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_feb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9c53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_df07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0d60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2778 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6139 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6b4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_86cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a8f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4edd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9dfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_afee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e174 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3772 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_edc7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0145 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3833 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5686 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fcaf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e5cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7685 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_602c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_276f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fb1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_85cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e54d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d2d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8a49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fe2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ab4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bcc8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_adf0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5c83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e3d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fe2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0066 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_845b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_be7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0202 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ea0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1217 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_83dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b4ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_12b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_91a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0a7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0c1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2b16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e1be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a98d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6d30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aa62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e8d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5025 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_22ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2436 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aca3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d967 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_de0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1ba2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8238 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_157f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2cc1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_43c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d85e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1e6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cb7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fc35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e164 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5d41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_929f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_68e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_723c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_328b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_714e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7281 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c8f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_167d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0c1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_560f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1a66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6c1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_03d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a617 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2980 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3b7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c3b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c69d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4ce0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8da9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d9d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a5a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_15da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4691 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0b64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_u32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5811 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b665 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_Builtin_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0606 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7f2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_Isolate_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3048 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b8a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_Node_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_780a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7c32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f04b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f69e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_WeakPtr_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_String16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_void_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bea0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c328 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_663f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8eb3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c5f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c657 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_76c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_38a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1a58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_66a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_04b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bbb6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_57be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_77cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a426 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2f17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7734 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e87c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a191 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dbcc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_19c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_caf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d45a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2afe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a3f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1a7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a54f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_00d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c6fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0ca1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2af8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ddb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4f1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_799b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2cc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ec74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c89b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_10ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_95b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_54d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e34e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6d38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_de47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fd7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7385 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3061 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9266 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1cec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3448 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8ed3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4a7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bd28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dc74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d3ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_29fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0a19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d8fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4c6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9670 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9433 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c057 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fba0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8ed4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b513 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e369 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e2df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bd44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bea4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7a66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b624 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b669 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d07f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ede4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5ea6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e568 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bc87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_72f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dfd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f6f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_45ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8136 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f84f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d586 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d15f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_35e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2bf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6d0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0fe3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ebf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d252 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fdee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_927e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d0de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c2a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e0e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dfca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fda1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3bd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cf3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e2d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7469 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_64b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_272b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_30ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_805f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f01d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9c61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dfdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d839 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9245 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a7e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_27c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d505 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_356a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d88c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2acd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7c94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fbc0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4864 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e44b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e4be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_39ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e5cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_442a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_daaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_949e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0473 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c752 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_Request_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8fdb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0fb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1fb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_50cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b354 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f154 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_44fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3f30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2e0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c614 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a978 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f76d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ef09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c63d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_997b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e998 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_843f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ec29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a7c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cfcd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_877d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c998 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_511a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_02c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e2d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7e11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6eef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_76a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d242 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_511b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5b0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c25c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5f48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_813b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d93c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9dd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3911 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e46d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3ea8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4de5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_89ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6789 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_001f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_938f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_458f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_80f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3e03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_acff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_260d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_72ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_52fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3977 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cd3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f3dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3511 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f19d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f2ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0f39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1af6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_218a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1299 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8e02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_80f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a000 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4172 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_13a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a0d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0c3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6145 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fe69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9e5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_679e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___state_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___state_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_u16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8d01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9dc1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_i32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_37d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dbf3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bc9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8101 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6e7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b8b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dba3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5c84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0574 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e916 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d91d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_13fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b817 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_147c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c2e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_55cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_954f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ecf5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_54da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_beea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c6d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f909 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_45f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6c41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_56ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5ca6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_01d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_db2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cae8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4deb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dbf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_91f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_306a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1124 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ef52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_78d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e2db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ec9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0694 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f4fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8ddb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e05c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4857 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cfb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4905 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_05a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_07bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6265 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a825 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_61fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c646 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5b81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aefc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b5f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c137 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_string_view_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_u32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_usize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_67ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Builtin_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b93c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator___tree_node_Segment_void_ptr_b2efe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator___tree_node_Segment_void_ptr_3c81a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator___tree_node_Segment_void_ptr_0acc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator___tree_node_Segment_void_ptr_d9026 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b5d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Node_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_RpoNumber_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_38c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_String16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_void_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_csub_match {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i8_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_i8_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8e21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1ef3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d3c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_i32_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_const_i32_GapMoveTargets_2589d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_const_i32_GapMoveTargets_3669b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_string_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_u32_SmallVector_u8_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_u32_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_u32_Snapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_u32_RegallocLoopInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_684c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5983 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_WasmCodePointer_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8dc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_NodeBase_ptr_NodeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1e21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_BasePage_ptr_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_Label_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_String16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_V8StackTraceId_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_i32_V8StackTraceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c62f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f648 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_span_const_u8_span_const_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_93ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_c6b1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_d22bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_5e32e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_652cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_342fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_span_const_u8_member_e9219 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_CallTargetVector {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_WellKnownImport {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_fn_void_ptr_ae888 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_NormalPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Global_Context_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_JSDispatchHandle_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a281 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3b7b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Handle_Object_Handle_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_70da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_49d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_InstanceType_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1d69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4abe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e81d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fdf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bcf2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9892 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Tagged_String__i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Tagged_String__i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Variable_ptr_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_VariableProxy_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_de5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Nestability_unique_ptr_Task {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_772a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_fn_void_ptr_c5b6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_fn_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_pair_fn_void_ptr_54781 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_BackingStore_65a1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_Global_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_BackingStore_47487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_NativeModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_SectionBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_AsyncStackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_StackFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_V8DebuggerScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_span_const_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ssub_match {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_thread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_47f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_u32_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_Flag_ptr_Flag_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7958 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_i8_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CustomSpaceBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_BaseSpace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8015 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Node {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_IdleTask_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_IdleTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Task_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Task {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ParallelItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_TaskState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CpuProfile {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Evacuator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_HeapSnapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Scavenger {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_BlockVector {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9a7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8103 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_UpdatingItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_DelayedEventBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_DelayedEventBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_QueueImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_AsyncCompileJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2dfd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_StackMemory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_WasmCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_WorkerThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_TraceBufferChunk {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_V8ConsoleMessage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_V8ConsoleMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_V8DebuggerScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Inspectable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_SearchMatch_33610 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_BreakLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_CallFrame_5d0d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_DebugSymbols {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_LocationRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ResolvedBreakpoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ScriptPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_SearchMatch_4d78a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3177 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1e5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9153 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CoverageRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_FunctionCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_PositionTickInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ScriptCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CallArgument {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_CallFrame_f9716 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_EntryPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c117 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f636 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_PropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_PropertyPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_RemoteObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_Domain_955a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_unique_ptr_Domain_d0fea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5d48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d52f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_vector_Chunk_e4b84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Part {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_vector_Chunk_bdeb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_vector_Chunk_e5662 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_vector_Chunk_e244d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_DeserializationUnit_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_DeserializationUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_ValueType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_weak_ptr_NativeModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Duration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Instant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PlainDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PlainDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PlainMonthDay {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PlainTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PlainYearMonth {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ZonedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_u16_52d2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Allocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Node_ptr_1afdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Node {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Sample {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CompiledWasmModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CpuProfileDeoptFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CpuProfileDeoptInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LineTick {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_ArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapStatsUpdate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UseCounterFeature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_line_info_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Local_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemoryRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_3b87f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StartupData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Resolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmStreaming {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AddressRegion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f53f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SmallVector_OpIndex_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JSDispatchHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UniqueArray_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UniqueArray_const_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Vector_const_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Vector_const_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VirtualAddressSpacePageAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_BreakLocation_33438 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DebugSymbols {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncCompilationResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c661 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeCacheForTesting {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CppgcPlatformAdapter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultInSandboxAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParallelItem_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Part {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PatternData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PatternItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PatternMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SharedFunctionInfoAndCount {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AllocationObserverCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AllocationTraceNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FunctionInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NewCompiledDataForCachedSfi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BackingStore {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_BreakLocation_c2df6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Builtin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BuiltinDensitySlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_8f89b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_35e99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Cluster_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeCommentEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeEntryAndPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CompilationStatistics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ReplacementPart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ContextWorklistPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ContinuationRecord {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Counters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Coverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CoverageBlock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CoverageFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CoverageScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SampleInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SampleInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ContextChainElement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeferredFinalizationJobData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeoptimizationLiteral {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ValueToMaterialize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_UnresolvedForwardRef_700a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_UnresolvedForwardRef_e51f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_20af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9d6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_BigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_788d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_92dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2eef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0d07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7b3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0743 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f3a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9194 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_69af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_JSPromise {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_JSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_146d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_JSAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_33a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e3ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DisplayNamesInternal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BuiltinLookupEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LayoutDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Edge_78ffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EntrySourceLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExternalPointerSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_49c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Flag_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FrameSummary {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FunctionLiteral_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FutexManagedObjectWaitList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_CallbackData_b32e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_CallbackData_92c6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GCRootsProvider_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Node_ptr_b265c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PendingPhantomCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_BytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_Code {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_JSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_JSTypedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_NativeContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_PrototypeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b6a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapGraphEdge_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapGraphEdge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapObjectAllocationTracker_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapObjectReferenceType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EntryInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TimeInterval {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ICInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_IcuBreakIteratorWithText {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_IsCompiledScope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_JsonContinuation_113fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_JsonContinuation_82d90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JsonProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JumpInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JumpTableInfoEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Label_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LargePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Job_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalHeap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Message {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LogEventListener_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MachineType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PooledVirtualMemory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MigrationObserver_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MutablePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_NormalPage_ptr_7e188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NumberFormatSpan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OperationsBarrier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InlinedFunctionHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Declaration_7de0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Declaration_6afc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PerClientSafepointData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PinnedObjectEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PluralRulesInternal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PooledPage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Position {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PrivateMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ProfileNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExternalPointerRegistryEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TrustedPointerRegistryEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ReadOnlyPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Segment_396e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Segment_030b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Segment_87a5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Segment_15938 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Stream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SerializeEmbedderFieldsCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BackrefLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SerializableContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SnapshotData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourcePositionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourcePositionTuple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourceScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourceScopeUse {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Block_ptr_d60c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ConcurrentMajorSweeper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ConcurrentMinorSweeper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9bdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TaggedImpl_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TracedNodeBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TranslatedFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TranslatedValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TrustedPointerTableEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TurbofanCompilationJob_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TurbofanCompilationJob_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypedSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_1ecb3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Variable_ptr_3c9eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VirtualMemory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmDispatchTableData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MarkingItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Zone_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BaselineCompilerTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_e8fa6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_BasicBlock_ptr_573b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CaseInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aa64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Edge_0b36a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InstructionOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ScheduleGraphNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JSHeapBroker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MoveOperands_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Node_ptr_7b282 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OsrHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Type_a33b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StatsScope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Block_ptr_8552e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Instr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GeneratorSplitEdge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemoryRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Snapshot_1e65d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Snapshot_f2109 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Case {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Type_cca13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_BigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Boolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_InternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1afe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Union_HeapNumber_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Union_Smi_HeapNumber_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Number {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_WasmFuncRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Any {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Float64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Word32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V_Word64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeinterleaveLoadCandidate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DotCandidate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NarrowShuffleCandidate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeinterleaveLoad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeinterleaveLoadShuffle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Move {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_BasicBlock_ptr_c2c1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ControlNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeferredCodeInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EagerDeoptInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StackEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_96a79 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_84df5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_6f966 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_03dd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_cf861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_b6405 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_fba1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_f9663 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_97afb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_db114 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_e4276 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_28a34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LazyDeoptInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LoopUsedNodes {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UntaggingKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MaglevVariableInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Node_ptr_44b5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NodeBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SpillSlotInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Variable_ptr_247c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VirtualObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Recorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BytecodeArgument {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BytecodeArgumentCheck {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BytecodeArgumentMapping {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CharacterRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BigUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NonblockingPriorityUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EntryBuilder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NativeModuleWireBytesStorage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_12880 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WeakScriptHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NameMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CallTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CanonicalTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_b2e8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CustomSectionOffset {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CachedDebuggingCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_dfcb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Entry_6c963 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeserializationUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FastApiData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GlobalTraceEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InliningTree_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LabelInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LiftoffRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Slot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LiftoffVarState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemoryTraceEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ModuleTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Line {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeSpaceData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NativeModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RecGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RefTypeKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SectionBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StreamingDecoder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeDefinition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UnpublishedWasmCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ValueType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmCode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmCompilationResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmCompilationUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmDataSegment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmElemSegment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmExport {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmFunctionBuilder_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmGlobal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmImport {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmInitExpr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmMemory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmModuleCoverageData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmStringRefLiteral {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmWrapperHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WellKnownImport {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WireBytesRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExportData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f089 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_27b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DelayedEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultForegroundTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultJobState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WorkerThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultWorkerThreadsTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Sampler_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Segment_d2fd7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EnvelopeEncoder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_ptr_7441a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_e6ba3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EntryMirror {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7d1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b6ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cf35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2f9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncStackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DisassemblyChunk {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InjectedScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InspectedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InternalPropertyMirror {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PrivatePropertyMirror {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PropertyMirror {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StackFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_String16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CachedScript_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CachedScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8DebuggerBarrier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8DebuggerScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncCallbacks {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HeapSnapshotTask_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CancelToken {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8InspectorSessionImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ProfileDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8StackFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8StackTraceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8StackTraceImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_V8URLBreakpoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ContainerState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DictionaryValue_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_void_ptr {
    pub _empty: u8,
}

impl allocator_AlignedType_4 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn new_pair_const_u32_SmallVector_u8_8(p1: allocator_pair_const_u32_SmallVector_u8_8) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_bool {
    #[inline]
    pub unsafe fn new_usize(p1: allocator_usize) -> Self { Self { _empty: 0 } }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn new_i32(p1: allocator_i32) -> Self { Self { _empty: 0 } }
}

impl allocator_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_const_PackNode_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_50cb {
    #[inline]
    pub unsafe fn new_bool(p1: allocator_bool) -> Self { Self { _empty: 0 } }
}

impl allocator_b354 {
    #[inline]
    pub unsafe fn new_RelativeDateTimeFormatter(p1: allocator_RelativeDateTimeFormatter) -> Self { Self { _empty: 0 } }
}

impl allocator_f154 {
    #[inline]
    pub unsafe fn new_LocalizedNumberFormatter(p1: allocator_LocalizedNumberFormatter) -> Self { Self { _empty: 0 } }
}

impl allocator_44fc {
    #[inline]
    pub unsafe fn new_string(p1: allocator_string) -> Self { Self { _empty: 0 } }
}

impl allocator_3f30 {
    #[inline]
    pub unsafe fn new_vector_u8(p1: allocator_vector_u8) -> Self { Self { _empty: 0 } }
}

impl allocator_2e0e {
    #[inline]
    pub unsafe fn new_vector_Chunk(p1: __Cr_allocator_vector_Chunk_e4b84) -> Self { Self { _empty: 0 } }
}

impl allocator_c614 {
    #[inline]
    pub unsafe fn new_vector_Chunk(p1: __Cr_allocator_vector_Chunk_bdeb4) -> Self { Self { _empty: 0 } }
}

impl allocator_a978 {
    #[inline]
    pub unsafe fn new_vector_Chunk(p1: __Cr_allocator_vector_Chunk_e5662) -> Self { Self { _empty: 0 } }
}

impl allocator_f76d {
    #[inline]
    pub unsafe fn new_vector_Chunk(p1: __Cr_allocator_vector_Chunk_e244d) -> Self { Self { _empty: 0 } }
}

impl allocator_ef09 {
    #[inline]
    pub unsafe fn new_Global_Value(p1: allocator_Global_Value) -> Self { Self { _empty: 0 } }
}

impl allocator_c63d {
    #[inline]
    pub unsafe fn new_Resolver(p1: allocator_Resolver) -> Self { Self { _empty: 0 } }
}

impl allocator_997b {
    #[inline]
    pub unsafe fn new_WasmStreaming(p1: allocator_WasmStreaming) -> Self { Self { _empty: 0 } }
}

impl allocator_e998 {
    #[inline]
    pub unsafe fn new_UniqueArray_const_u8(p1: allocator_UniqueArray_const_u8) -> Self { Self { _empty: 0 } }
}

impl allocator_843f {
    #[inline]
    pub unsafe fn new_AsyncCompilationResolver(p1: allocator_AsyncCompilationResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_ec29 {
    #[inline]
    pub unsafe fn new_f078(p1: allocator_c661) -> Self { Self { _empty: 0 } }
}

impl allocator_a7c2 {
    #[inline]
    pub unsafe fn new_CodeCacheForTesting(p1: allocator_CodeCacheForTesting) -> Self { Self { _empty: 0 } }
}

impl allocator_cfcd {
    #[inline]
    pub unsafe fn new_CppgcPlatformAdapter(p1: allocator_CppgcPlatformAdapter) -> Self { Self { _empty: 0 } }
}

impl allocator_877d {
    #[inline]
    pub unsafe fn new_DefaultInSandboxAllocator(p1: allocator_DefaultInSandboxAllocator) -> Self { Self { _empty: 0 } }
}

impl allocator_c998 {
    #[inline]
    pub unsafe fn new_Counters(p1: allocator_Counters) -> Self { Self { _empty: 0 } }
}

impl allocator_511a {
    #[inline]
    pub unsafe fn new_FutexManagedObjectWaitList(p1: allocator_FutexManagedObjectWaitList) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_02c1 {
    #[inline]
    pub unsafe fn new_IcuBreakIteratorWithText(p1: allocator_IcuBreakIteratorWithText) -> Self { Self { _empty: 0 } }
}

impl allocator_e2d2 {
    #[inline]
    pub unsafe fn new_OperationsBarrier(p1: allocator_OperationsBarrier) -> Self { Self { _empty: 0 } }
}

impl allocator_7e11 {
    #[inline]
    pub unsafe fn new_WasmDispatchTableData(p1: allocator_WasmDispatchTableData) -> Self { Self { _empty: 0 } }
}

impl allocator_6eef {
    #[inline]
    pub unsafe fn new_OsrHelper(p1: allocator_OsrHelper) -> Self { Self { _empty: 0 } }
}

impl allocator_76a3 {
    #[inline]
    pub unsafe fn new_Recorder(p1: allocator_Recorder) -> Self { Self { _empty: 0 } }
}

impl allocator_d242 {
    #[inline]
    pub unsafe fn new_NativeModuleWireBytesStorage(p1: allocator_NativeModuleWireBytesStorage) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_6724 {
    #[inline]
    pub unsafe fn new_SectionBuffer(p1: allocator_SectionBuffer) -> Self { Self { _empty: 0 } }
}

impl allocator_511b {
    #[inline]
    pub unsafe fn new_WasmModule(p1: allocator_WasmModule) -> Self { Self { _empty: 0 } }
}

impl allocator_f236 {
    #[inline]
    pub unsafe fn new_WasmModuleCoverageData(p1: allocator_WasmModuleCoverageData) -> Self { Self { _empty: 0 } }
}

impl allocator_5b0f {
    #[inline]
    pub unsafe fn new_WasmWrapperHandle(p1: allocator_WasmWrapperHandle) -> Self { Self { _empty: 0 } }
}

impl allocator_c25c {
    #[inline]
    pub unsafe fn new_DefaultForegroundTaskRunner(p1: allocator_DefaultForegroundTaskRunner) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_5f48 {
    #[inline]
    pub unsafe fn new_DefaultJobState(p1: allocator_DefaultJobState) -> Self { Self { _empty: 0 } }
}

impl allocator_813b {
    #[inline]
    pub unsafe fn new_DefaultWorkerThreadsTaskRunner(p1: allocator_DefaultWorkerThreadsTaskRunner) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_d93c {
    #[inline]
    pub unsafe fn new_InjectedScript(p1: allocator_InjectedScript) -> Self { Self { _empty: 0 } }
}

impl allocator_2c5c {
    #[inline]
    pub unsafe fn new_StackFrame(p1: allocator_StackFrame) -> Self { Self { _empty: 0 } }
}

impl allocator_9dd9 {
    #[inline]
    pub unsafe fn new_V8DebuggerBarrier(p1: allocator_V8DebuggerBarrier) -> Self { Self { _empty: 0 } }
}

impl allocator_3911 {
    #[inline]
    pub unsafe fn new_AsyncCallbacks(p1: allocator_AsyncCallbacks) -> Self { Self { _empty: 0 } }
}

impl allocator_e46d {
    #[inline]
    pub unsafe fn new_i8_array(p1: allocator_i8_array) -> Self { Self { _empty: 0 } }
}

impl allocator_3ea8 {
    #[inline]
    pub unsafe fn new_IncrementalMarkingSchedule(p1: allocator_IncrementalMarkingSchedule) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_4de5 {
    #[inline]
    pub unsafe fn new_BreakIterator(p1: allocator_BreakIterator) -> Self { Self { _empty: 0 } }
}

impl allocator_89ea {
    #[inline]
    pub unsafe fn new_Collator(p1: allocator_Collator) -> Self { Self { _empty: 0 } }
}

impl allocator_6789 {
    #[inline]
    pub unsafe fn new_DateIntervalFormat(p1: allocator_DateIntervalFormat) -> Self { Self { _empty: 0 } }
}

impl allocator_001f {
    #[inline]
    pub unsafe fn new_ListFormatter(p1: allocator_ListFormatter) -> Self { Self { _empty: 0 } }
}

impl allocator_938f {
    #[inline]
    pub unsafe fn new_Locale(p1: allocator_Locale) -> Self { Self { _empty: 0 } }
}

impl allocator_458f {
    #[inline]
    pub unsafe fn new_SimpleDateFormat(p1: allocator_SimpleDateFormat) -> Self { Self { _empty: 0 } }
}

impl allocator_80f3 {
    #[inline]
    pub unsafe fn new___empty_state_i8(p1: allocator___empty_state_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_3e03 {
    #[inline]
    pub unsafe fn new_vector_u8(p1: allocator_vector_u8) -> Self { Self { _empty: 0 } }
}

impl allocator_acff {
    #[inline]
    pub unsafe fn new_Duration(p1: allocator_Duration) -> Self { Self { _empty: 0 } }
}

impl allocator_260d {
    #[inline]
    pub unsafe fn new_Instant(p1: allocator_Instant) -> Self { Self { _empty: 0 } }
}

impl allocator_72ba {
    #[inline]
    pub unsafe fn new_PlainDate(p1: allocator_PlainDate) -> Self { Self { _empty: 0 } }
}

impl allocator_52fd {
    #[inline]
    pub unsafe fn new_PlainDateTime(p1: allocator_PlainDateTime) -> Self { Self { _empty: 0 } }
}

impl allocator_3977 {
    #[inline]
    pub unsafe fn new_PlainMonthDay(p1: allocator_PlainMonthDay) -> Self { Self { _empty: 0 } }
}

impl allocator_2d08 {
    #[inline]
    pub unsafe fn new_PlainTime(p1: allocator_PlainTime) -> Self { Self { _empty: 0 } }
}

impl allocator_cd3d {
    #[inline]
    pub unsafe fn new_PlainYearMonth(p1: allocator_PlainYearMonth) -> Self { Self { _empty: 0 } }
}

impl allocator_f3dd {
    #[inline]
    pub unsafe fn new_ZonedDateTime(p1: allocator_ZonedDateTime) -> Self { Self { _empty: 0 } }
}

impl allocator_3511 {
    #[inline]
    pub unsafe fn new_VirtualAddressSpacePageAllocator(p1: allocator_VirtualAddressSpacePageAllocator) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_f19d {
    #[inline]
    pub unsafe fn new_AsyncCompilationResolver(p1: allocator_AsyncCompilationResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_f2ee {
    #[inline]
    pub unsafe fn new_BackingStore(p1: allocator_BackingStore) -> Self { Self { _empty: 0 } }
}

impl allocator_7189 {
    #[inline]
    pub unsafe fn new_CompilationStatistics(p1: allocator_CompilationStatistics) -> Self { Self { _empty: 0 } }
}

impl allocator_0f39 {
    #[inline]
    pub unsafe fn new_Coverage(p1: allocator_Coverage) -> Self { Self { _empty: 0 } }
}

impl allocator_1af6 {
    #[inline]
    pub unsafe fn new_DisplayNamesInternal(p1: allocator_DisplayNamesInternal) -> Self { Self { _empty: 0 } }
}

impl allocator_218a {
    #[inline]
    pub unsafe fn new_PluralRulesInternal(p1: allocator_PluralRulesInternal) -> Self { Self { _empty: 0 } }
}

impl allocator_9f32 {
    #[inline]
    pub unsafe fn new_JSHeapBroker(p1: allocator_JSHeapBroker) -> Self { Self { _empty: 0 } }
}

impl allocator_1299 {
    #[inline]
    pub unsafe fn new_FastApiData(p1: allocator_FastApiData) -> Self { Self { _empty: 0 } }
}

impl allocator_8e02 {
    #[inline]
    pub unsafe fn new_NativeModule(p1: allocator_NativeModule) -> Self { Self { _empty: 0 } }
}

impl allocator_0a25 {
    #[inline]
    pub unsafe fn new_StreamingDecoder(p1: allocator_StreamingDecoder) -> Self { Self { _empty: 0 } }
}

impl allocator_80f8 {
    #[inline]
    pub unsafe fn new_ad3d(p1: allocator_7d1e) -> Self { Self { _empty: 0 } }
}

impl allocator_a000 {
    #[inline]
    pub unsafe fn new_7a36(p1: allocator_b6ea) -> Self { Self { _empty: 0 } }
}

impl allocator_4172 {
    #[inline]
    pub unsafe fn new_77c6(p1: allocator_cf35) -> Self { Self { _empty: 0 } }
}

impl allocator_13a6 {
    #[inline]
    pub unsafe fn new_a121(p1: allocator_2f9c) -> Self { Self { _empty: 0 } }
}

impl allocator_a0d3 {
    #[inline]
    pub unsafe fn new_AsyncStackTrace(p1: allocator_AsyncStackTrace) -> Self { Self { _empty: 0 } }
}

impl allocator_0c3e {
    #[inline]
    pub unsafe fn new_InspectedContext(p1: allocator_InspectedContext) -> Self { Self { _empty: 0 } }
}

impl allocator_6145 {
    #[inline]
    pub unsafe fn new_V8DebuggerScript(p1: allocator_V8DebuggerScript) -> Self { Self { _empty: 0 } }
}

impl allocator_fe69 {
    #[inline]
    pub unsafe fn new_CancelToken(p1: allocator_CancelToken) -> Self { Self { _empty: 0 } }
}

impl allocator_9e5e {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl(p1: allocator_V8InspectorSessionImpl) -> Self { Self { _empty: 0 } }
}

impl allocator_679e {
    #[inline]
    pub unsafe fn new_V8StackTraceImpl(p1: allocator_V8StackTraceImpl) -> Self { Self { _empty: 0 } }
}

impl allocator_8e21 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_1ef3 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_d3c4 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_i32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_pair_const_i32_GapMoveTargets_2589d {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_pair_const_i32_GapMoveTargets_3669b {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_u32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_u32_Snapshot {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_u32_RegallocLoopInfo {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_684c {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_5983 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_WasmCodePointer_u32 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_NodeBase_ptr_NodeInfo {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_1d69 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_4abe {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_bcf2 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_usize {
    #[inline]
    pub unsafe fn new_bool(p1: allocator_bool) -> Self { Self { _empty: 0 } }
}

impl allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_NormalPage_ptr_7e188 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_Segment_030b8 {
    #[inline]
    pub unsafe fn new___tree_node_Segment_void_ptr(p1: __Cr_allocator___tree_node_Segment_void_ptr_3c81a) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_Tagged_String_ {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_9bdd {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_VirtualObject_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_DecodedLocalEntry_92a36 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        if __n > __Cr_allocator_traits_allocator_DecodedLocalEntry_7bf02::max_size_allocator_DecodedLocalEntry_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_c183f(
            __n,
            align_of::<WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry>(),
        )
    }
}

impl __Cr_allocator_DecodedLocalEntry_4b28a {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        if __n > __Cr_allocator_traits_allocator_DecodedLocalEntry_843ac::max_size_allocator_DecodedLocalEntry_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_DecodedLocalEntry___element_count_usize_35_7ac6a(
            __n,
            align_of::<WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry>(),
        )
    }
}

impl __Cr_allocator_Entry_f5b9f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FastIterateArray_Entry {
        if __n > __Cr_allocator_traits_allocator_Entry_f4d54::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Entry___element_count_usize_35_6ade4(__n, align_of::<FastIterateArray_Entry>())
    }
}

impl __Cr_allocator_Entry_e4865 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SwissNameDictionary_Rehash_LocalIsolate_Entry {
        if __n > __Cr_allocator_traits_allocator_Entry_ccb62::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Entry___element_count_usize_35_a2729(
            __n,
            align_of::<SwissNameDictionary_Rehash_LocalIsolate_Entry>(),
        )
    }
}

impl __Cr_allocator_Entry_2fd08 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SwissNameDictionary_Rehash_Isolate_Entry {
        if __n > __Cr_allocator_traits_allocator_Entry_9f9c3::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Entry___element_count_usize_35_8a7c2(
            __n,
            align_of::<SwissNameDictionary_Rehash_Isolate_Entry>(),
        )
    }
}

impl allocator_LoopHeader {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RawMachineAssembler_MakeReschedulable_LoopHeader {
        if __n > allocator_traits_allocator_LoopHeader::max_size_allocator_LoopHeader_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LoopHeader(__n, align_of::<RawMachineAssembler_MakeReschedulable_LoopHeader>())
    }
}

impl allocator_ScriptData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
        if __n > allocator_traits_allocator_ScriptData::max_size_allocator_ScriptData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ScriptData(__n, align_of::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>())
    }
}

impl __Cr_allocator_State_ptr_7c41a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Formatter_State {
        if __n > __Cr_allocator_traits_allocator_State_ptr_08732::max_size_allocator_State_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_State_ptr___element_count_usize_35_8b509(__n, align_of::<*mut Formatter_State>())
    }
}

impl __Cr_allocator_State_f7dd1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Formatter_State {
        if __n > __Cr_allocator_traits_allocator_State_19e6e::max_size_allocator_State_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_State___element_count_usize_35_294b8(__n, align_of::<Formatter_State>())
    }
}

impl allocator_StackTraceDebugDetails {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StackTraceDebugDetails {
        if __n > allocator_traits_allocator_StackTraceDebugDetails::max_size_7fcd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StackTraceDebugDetails(__n, align_of::<StackTraceDebugDetails>())
    }
}

impl allocator_AlignedType_4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AlignedType_4 {
        if __n > allocator_traits_allocator_AlignedType_4::max_size_allocator_AlignedType_4_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AlignedType_4(__n, align_of::<AlignedType_4>())
    }
}

impl allocator_FormatArgImpl {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FormatArgImpl {
        if __n > allocator_traits_allocator_FormatArgImpl::max_size_allocator_FormatArgImpl_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FormatArgImpl(__n, align_of::<FormatArgImpl>())
    }
}

impl allocator_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut bool {
        if __n > allocator_traits_allocator_bool::max_size_allocator_bool_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bool(__n, align_of::<bool>())
    }
}

impl allocator_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut i8 {
        if __n > allocator_traits_allocator_i8_ptr::max_size_allocator_i8_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i8_ptr(__n, align_of::<*mut i8>())
    }
}

impl __Cr_allocator_u16_bd7c8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u16 {
        if __n > __Cr_allocator_traits_allocator_u16_64007::max_size_allocator_u16_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_u16___element_count_usize_35_8e338(__n, align_of::<u16>())
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_c8ef6(this: *mut Self, __n: usize) -> *mut i8 {
        if __n > allocator_traits_allocator_i8::__Cr_max_size_allocator_i8_0_allocator_i8_ref_385_3794b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i8(__n, align_of::<i8>())
    }
}

impl allocator_const_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const i8 {
        if __n > allocator_traits_allocator_const_i8_ptr::max_size_allocator_const_i8_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_i8_ptr(__n, align_of::<*const i8>())
    }
}

impl allocator_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const HeapObjectHeader {
        if __n > allocator_traits_bc0e::max_size_b78b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_HeapObjectHeader_ptr(__n, align_of::<*const HeapObjectHeader>())
    }
}

impl allocator_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const CpuProfileNode {
        if __n > allocator_traits_2343::max_size_12ea(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_CpuProfileNode_ptr(__n, align_of::<*const CpuProfileNode>())
    }
}

impl allocator_5010 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const TemplateHashMapEntry_d008 {
        if __n > allocator_traits_c519::max_size_21d0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7b1a(__n, align_of::<*const TemplateHashMapEntry_d008>())
    }
}

impl allocator_const_ProfileNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const ProfileNode {
        if __n > allocator_traits_allocator_const_ProfileNode_ptr::max_size_a24f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_ProfileNode_ptr(__n, align_of::<*const ProfileNode>())
    }
}

impl allocator_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const CompilationDependency {
        if __n > allocator_traits_ee6d::max_size_0368(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_CompilationDependency_ptr(__n, align_of::<*const CompilationDependency>())
    }
}

impl allocator_const_Block_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Block {
        if __n > allocator_traits_allocator_const_Block_ptr::max_size_allocator_const_Block_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Block_ptr(__n, align_of::<*const Block>())
    }
}

impl allocator_const_FrameStateOp_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const FrameStateOp {
        if __n > allocator_traits_allocator_const_FrameStateOp_ptr::max_size_4e9c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_FrameStateOp_ptr(__n, align_of::<*const FrameStateOp>())
    }
}

impl allocator_const_Operation_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Operation {
        if __n > allocator_traits_allocator_const_Operation_ptr::max_size_allocator_const_Operation_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Operation_ptr(__n, align_of::<*const Operation>())
    }
}

impl allocator_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const BasicBlock {
        if __n > allocator_traits_allocator_const_BasicBlock_ptr::max_size_allocator_const_BasicBlock_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_BasicBlock_ptr(__n, align_of::<*const BasicBlock>())
    }
}

impl allocator_const_NodeBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const NodeBase {
        if __n > allocator_traits_allocator_const_NodeBase_ptr::max_size_allocator_const_NodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_NodeBase_ptr(__n, align_of::<*const NodeBase>())
    }
}

impl allocator_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const VirtualObject {
        if __n > allocator_traits_8054::max_size_f3c8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_VirtualObject_ptr(__n, align_of::<*const VirtualObject>())
    }
}

impl allocator_ObjectStatsEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapStatistics_ObjectStatsEntry {
        if __n > allocator_traits_allocator_ObjectStatsEntry::max_size_allocator_ObjectStatsEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ObjectStatsEntry(__n, align_of::<HeapStatistics_ObjectStatsEntry>())
    }
}

impl allocator_PageStatistics {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapStatistics_PageStatistics {
        if __n > allocator_traits_allocator_PageStatistics::max_size_allocator_PageStatistics_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PageStatistics(__n, align_of::<HeapStatistics_PageStatistics>())
    }
}

impl allocator_SpaceStatistics {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapStatistics_SpaceStatistics {
        if __n > allocator_traits_allocator_SpaceStatistics::max_size_allocator_SpaceStatistics_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SpaceStatistics(__n, align_of::<HeapStatistics_SpaceStatistics>())
    }
}

impl allocator_SweptPageState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SweepingState_SweptPageState {
        if __n > allocator_traits_allocator_SweptPageState::max_size_allocator_SweptPageState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SweptPageState(__n, align_of::<SweepingState_SweptPageState>())
    }
}

impl allocator_SweepingState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SweepingState {
        if __n > allocator_traits_allocator_SweepingState::max_size_allocator_SweepingState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SweepingState(__n, align_of::<SweepingState>())
    }
}

impl allocator_BasePage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut BasePage {
        if __n > allocator_traits_allocator_BasePage_ptr::max_size_allocator_BasePage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BasePage_ptr(__n, align_of::<*mut BasePage>())
    }
}

impl allocator_1ee2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
        if __n > allocator_traits_b8eb::max_size_4565(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_eb15(__n, align_of::<BasicPersistent_MicrotaskQueue_1c92>())
    }
}

impl allocator_Block {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FreeList_Block {
        if __n > allocator_traits_allocator_Block::max_size_allocator_Block_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Block(__n, align_of::<FreeList_Block>())
    }
}

impl allocator_HeapBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut HeapBase {
        if __n > allocator_traits_allocator_HeapBase_ptr::max_size_allocator_HeapBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapBase_ptr(__n, align_of::<*mut HeapBase>())
    }
}

impl allocator_MoveListener_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut MoveListener {
        if __n > allocator_traits_allocator_MoveListener_ptr::max_size_allocator_MoveListener_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MoveListener_ptr(__n, align_of::<*mut MoveListener>())
    }
}

impl __Cr_allocator_NormalPage_ptr_d561b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut NormalPage {
        if __n > __Cr_allocator_traits_allocator_NormalPage_ptr_9072f::max_size_allocator_NormalPage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_7580c(__n, align_of::<*mut NormalPage>())
    }
}

impl allocator_NormalPageSpace_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut NormalPageSpace {
        if __n > allocator_traits_allocator_NormalPageSpace_ptr::max_size_allocator_NormalPageSpace_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NormalPageSpace_ptr(__n, align_of::<*mut NormalPageSpace>())
    }
}

impl allocator_PageMemoryRegion_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut PageMemoryRegion {
        if __n > allocator_traits_allocator_PageMemoryRegion_ptr::max_size_allocator_PageMemoryRegion_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PageMemoryRegion_ptr(__n, align_of::<*mut PageMemoryRegion>())
    }
}

impl allocator_PreFinalizer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PreFinalizer {
        if __n > allocator_traits_allocator_PreFinalizer::max_size_allocator_PreFinalizer_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PreFinalizer(__n, align_of::<PreFinalizer>())
    }
}

impl allocator_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut StatsCollector_AllocationObserver {
        if __n > allocator_traits_allocator_AllocationObserver_ptr::max_size_c57a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AllocationObserver_ptr(__n, align_of::<*mut StatsCollector_AllocationObserver>())
    }
}

impl allocator_ab11 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        if __n > allocator_traits_51d6::max_size_132c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a090(__n, align_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>())
    }
}

impl allocator_f64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut f64 {
        if __n > allocator_traits_allocator_f64::max_size_allocator_f64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f64(__n, align_of::<f64>())
    }
}

impl allocator_f32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut f32 {
        if __n > allocator_traits_allocator_f32::max_size_allocator_f32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f32(__n, align_of::<f32>())
    }
}

impl allocator_Local {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Worklist_Tagged_HeapObject_64_Local {
        if __n > allocator_traits_allocator_Local::max_size_allocator_Local_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Local(__n, align_of::<Worklist_Tagged_HeapObject_64_Local>())
    }
}

impl allocator_Locale {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Locale {
        if __n > allocator_traits_allocator_Locale::max_size_allocator_Locale_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Locale(__n, align_of::<Locale>())
    }
}

impl allocator_MeasureUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MeasureUnit {
        if __n > allocator_traits_allocator_MeasureUnit::max_size_allocator_MeasureUnit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MeasureUnit(__n, align_of::<MeasureUnit>())
    }
}

impl allocator_UnicodeString {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut UnicodeString {
        if __n > allocator_traits_allocator_UnicodeString::max_size_allocator_UnicodeString_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_UnicodeString(__n, align_of::<UnicodeString>())
    }
}

impl allocator_i32_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut i32 {
        if __n > allocator_traits_allocator_i32_ptr::max_size_allocator_i32_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i32_ptr(__n, align_of::<*mut i32>())
    }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i32 {
        if __n > allocator_traits_allocator_i32::max_size_allocator_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i32(__n, align_of::<i32>())
    }
}

impl allocator_isize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut isize {
        if __n > allocator_traits_allocator_isize::max_size_allocator_isize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_isize(__n, align_of::<isize>())
    }
}

impl allocator_i16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i16 {
        if __n > allocator_traits_allocator_i16::max_size_allocator_i16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i16(__n, align_of::<i16>())
    }
}

impl allocator_4940 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        if __n > allocator_traits_cb1f::max_size_914f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_36b1(__n, align_of::<__forward_list_node_const_AstRawString_ptr_void_ptr>())
    }
}

impl allocator_72a5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
        if __n > allocator_traits_8b37::max_size_594c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0b90(__n, align_of::<__forward_list_node_HeapNumberRequest_void_ptr>())
    }
}

impl allocator_ec19 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __forward_list_node_MessageDetails_void_ptr {
        if __n > allocator_traits_fe1d::max_size_7004(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5e4d(__n, align_of::<__forward_list_node_MessageDetails_void_ptr>())
    }
}

impl allocator_0e29 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_MemoryChunk_ptr_void_ptr {
        if __n > allocator_traits_f835::max_size_8b03(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_eef8(__n, align_of::<__hash_node_const_MemoryChunk_ptr_void_ptr>())
    }
}

impl allocator_1141 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_Zone_ptr_void_ptr {
        if __n > allocator_traits_7b50::max_size_63df(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9758(__n, align_of::<__hash_node_const_Zone_ptr_void_ptr>())
    }
}

impl allocator_94f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_BasicBlock_ptr_void_ptr {
        if __n > allocator_traits_7cdf::max_size_c8dc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_77f6(__n, align_of::<__hash_node_const_BasicBlock_ptr_void_ptr>())
    }
}

impl allocator_8d95 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_DeoptFrame_ptr_void_ptr {
        if __n > allocator_traits_16d2::max_size_cf3e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_25cf(__n, align_of::<__hash_node_const_DeoptFrame_ptr_void_ptr>())
    }
}

impl allocator_fc6c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_VirtualObject_ptr_void_ptr {
        if __n > allocator_traits_ff4e::max_size_9a99(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_86a6(__n, align_of::<__hash_node_const_VirtualObject_ptr_void_ptr>())
    }
}

impl allocator___hash_node_i32_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_i32_ptr_void_ptr {
        if __n > allocator_traits_8180::max_size_5f4f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_i32_ptr_void_ptr(__n, align_of::<__hash_node_i32_ptr_void_ptr>())
    }
}

impl allocator___hash_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_i32_void_ptr {
        if __n > allocator_traits_8be8::max_size_3797(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_i32_void_ptr(__n, align_of::<__hash_node_i32_void_ptr>())
    }
}

impl allocator_feb5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_a7e2 {
        if __n > allocator_traits_4db7::max_size_eba5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3fda(__n, align_of::<__hash_node_a7e2>())
    }
}

impl allocator_9c53 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_a67a {
        if __n > allocator_traits_d742::max_size_8933(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_437a(__n, align_of::<__hash_node_a67a>())
    }
}

impl allocator_df07 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_a7c8 {
        if __n > allocator_traits_1b0d::max_size_a8a8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_218d(__n, align_of::<__hash_node_a7c8>())
    }
}

impl allocator_0d60 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_639c {
        if __n > allocator_traits_a512::max_size_a18d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6735(__n, align_of::<__hash_node_639c>())
    }
}

impl allocator_ba72 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_ada3 {
        if __n > allocator_traits_d203::max_size_48e1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_839e(__n, align_of::<__hash_node_ada3>())
    }
}

impl allocator_2778 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_aab3 {
        if __n > allocator_traits_04e5::max_size_69a0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_85a7(__n, align_of::<__hash_node_aab3>())
    }
}

impl allocator_6139 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_a6ad {
        if __n > allocator_traits_907b::max_size_cd08(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a789(__n, align_of::<__hash_node_a6ad>())
    }
}

impl allocator_6b4e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b8cc {
        if __n > allocator_traits_8420::max_size_fb86(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f3a9(__n, align_of::<__hash_node_b8cc>())
    }
}

impl allocator_2236 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_c957 {
        if __n > allocator_traits_17b4::max_size_efae(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1d50(__n, align_of::<__hash_node_c957>())
    }
}

impl allocator_86cf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_9fbc {
        if __n > allocator_traits_46f9::max_size_932e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cce0(__n, align_of::<__hash_node_9fbc>())
    }
}

impl allocator_a8f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_9648 {
        if __n > allocator_traits_a51c::max_size_ccb2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_58dc(__n, align_of::<__hash_node_9648>())
    }
}

impl allocator_4edd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_df8d {
        if __n > allocator_traits_7eb1::max_size_12a2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8873(__n, align_of::<__hash_node_df8d>())
    }
}

impl allocator_9dfe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_54df {
        if __n > allocator_traits_12dc::max_size_b777(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_07a6(__n, align_of::<__hash_node_54df>())
    }
}

impl allocator_afee {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5227 {
        if __n > allocator_traits_fe94::max_size_7b08(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_279f(__n, align_of::<__hash_node_5227>())
    }
}

impl allocator_e174 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_bd3b {
        if __n > allocator_traits_8b60::max_size_4f00(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7d1e(__n, align_of::<__hash_node_bd3b>())
    }
}

impl allocator_3772 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e770 {
        if __n > allocator_traits_49f9::max_size_fd47(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0037(__n, align_of::<__hash_node_e770>())
    }
}

impl allocator_edc7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_f2c3 {
        if __n > allocator_traits_9e45::max_size_fc2a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c6ad(__n, align_of::<__hash_node_f2c3>())
    }
}

impl allocator_0145 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_a2cf {
        if __n > allocator_traits_f031::max_size_9191(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a586(__n, align_of::<__hash_node_a2cf>())
    }
}

impl allocator_3833 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_6f99 {
        if __n > allocator_traits_b7c2::max_size_e4ef(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6b8b(__n, align_of::<__hash_node_6f99>())
    }
}

impl allocator_5686 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2ed0 {
        if __n > allocator_traits_9c2d::max_size_2b12(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5e2e(__n, align_of::<__hash_node_2ed0>())
    }
}

impl allocator_fcaf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5bed {
        if __n > allocator_traits_c8f7::max_size_8439(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9214(__n, align_of::<__hash_node_5bed>())
    }
}

impl allocator_e5cd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e6e8 {
        if __n > allocator_traits_baf7::max_size_90bf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3315(__n, align_of::<__hash_node_e6e8>())
    }
}

impl allocator_7685 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e118 {
        if __n > allocator_traits_8d6b::max_size_0b84(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_981f(__n, align_of::<__hash_node_e118>())
    }
}

impl allocator_602c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_6196 {
        if __n > allocator_traits_ff3d::max_size_5558(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2730(__n, align_of::<__hash_node_6196>())
    }
}

impl allocator_ac9b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_cae0 {
        if __n > allocator_traits_193d::max_size_639f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a0a2(__n, align_of::<__hash_node_cae0>())
    }
}

impl allocator_276f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_3a4c {
        if __n > allocator_traits_0383::max_size_5d5b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8527(__n, align_of::<__hash_node_3a4c>())
    }
}

impl allocator_fb1f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b42f {
        if __n > allocator_traits_f349::max_size_beac(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_37fd(__n, align_of::<__hash_node_b42f>())
    }
}

impl allocator_85cf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_8ab7 {
        if __n > allocator_traits_803d::max_size_4b35(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d60f(__n, align_of::<__hash_node_8ab7>())
    }
}

impl allocator_e54d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0e35 {
        if __n > allocator_traits_0dea::max_size_9a75(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2797(__n, align_of::<__hash_node_0e35>())
    }
}

impl allocator_d2d2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d241 {
        if __n > allocator_traits_7b34::max_size_09af(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2329(__n, align_of::<__hash_node_d241>())
    }
}

impl allocator_8a49 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_82e0 {
        if __n > allocator_traits_2df5::max_size_47fd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6b1d(__n, align_of::<__hash_node_82e0>())
    }
}

impl allocator_fe2d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2d00 {
        if __n > allocator_traits_25f3::max_size_d904(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4cae(__n, align_of::<__hash_node_2d00>())
    }
}

impl allocator_ab4d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5591 {
        if __n > allocator_traits_e2ee::max_size_6419(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5b11(__n, align_of::<__hash_node_5591>())
    }
}

impl allocator_bcc8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4254 {
        if __n > allocator_traits_3310::max_size_cc70(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8f38(__n, align_of::<__hash_node_4254>())
    }
}

impl allocator_adf0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_62c5 {
        if __n > allocator_traits_d7c5::max_size_30f5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_75a8(__n, align_of::<__hash_node_62c5>())
    }
}

impl allocator_5c83 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7495 {
        if __n > allocator_traits_2462::max_size_2f43(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4004(__n, align_of::<__hash_node_7495>())
    }
}

impl allocator_e3d5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_203f {
        if __n > allocator_traits_95f8::max_size_b67b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1d2a(__n, align_of::<__hash_node_203f>())
    }
}

impl allocator_fe2e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5a41 {
        if __n > allocator_traits_401f::max_size_c9e5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c0e0(__n, align_of::<__hash_node_5a41>())
    }
}

impl allocator_0066 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2a22 {
        if __n > allocator_traits_f386::max_size_010b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_16a3(__n, align_of::<__hash_node_2a22>())
    }
}

impl allocator_845b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7615 {
        if __n > allocator_traits_59bc::max_size_482d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1cbb(__n, align_of::<__hash_node_7615>())
    }
}

impl allocator_be7e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_6bfd {
        if __n > allocator_traits_11bf::max_size_6323(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ad6e(__n, align_of::<__hash_node_6bfd>())
    }
}

impl allocator_0202 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4e92 {
        if __n > allocator_traits_3424::max_size_0a07(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ea27(__n, align_of::<__hash_node_4e92>())
    }
}

impl allocator_ea0c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_18d6 {
        if __n > allocator_traits_5f0f::max_size_afd7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d3ae(__n, align_of::<__hash_node_18d6>())
    }
}

impl allocator_1217 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_54bb {
        if __n > allocator_traits_fb7d::max_size_63fe(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_64c0(__n, align_of::<__hash_node_54bb>())
    }
}

impl allocator_83dd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d494 {
        if __n > allocator_traits_3d84::max_size_23da(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aaa3(__n, align_of::<__hash_node_d494>())
    }
}

impl allocator_b4ec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5cec {
        if __n > allocator_traits_3089::max_size_3ea1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef69(__n, align_of::<__hash_node_5cec>())
    }
}

impl allocator_12b3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d669 {
        if __n > allocator_traits_15a9::max_size_1334(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef11(__n, align_of::<__hash_node_d669>())
    }
}

impl allocator_91a6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_08ec {
        if __n > allocator_traits_bb09::max_size_248e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a4ce(__n, align_of::<__hash_node_08ec>())
    }
}

impl allocator_0a7c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7511 {
        if __n > allocator_traits_d652::max_size_7120(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_358e(__n, align_of::<__hash_node_7511>())
    }
}

impl allocator_2c80 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_c1bf {
        if __n > allocator_traits_5876::max_size_a546(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a63a(__n, align_of::<__hash_node_c1bf>())
    }
}

impl allocator_0c1d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_26d2 {
        if __n > allocator_traits_40d6::max_size_6b08(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_afe1(__n, align_of::<__hash_node_26d2>())
    }
}

impl allocator_2b16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_c0d8 {
        if __n > allocator_traits_da6c::max_size_1e95(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aea1(__n, align_of::<__hash_node_c0d8>())
    }
}

impl allocator_e1be {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_6213 {
        if __n > allocator_traits_fa8c::max_size_3f2c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_92b1(__n, align_of::<__hash_node_6213>())
    }
}

impl allocator_a98d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_98e3 {
        if __n > allocator_traits_6b3a::max_size_f8db(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fc97(__n, align_of::<__hash_node_98e3>())
    }
}

impl allocator_ce01 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2d30 {
        if __n > allocator_traits_db8d::max_size_1538(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8000(__n, align_of::<__hash_node_2d30>())
    }
}

impl allocator_6d30 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7fb2 {
        if __n > allocator_traits_a9d3::max_size_9a44(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ee97(__n, align_of::<__hash_node_7fb2>())
    }
}

impl allocator_aa62 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7c4a {
        if __n > allocator_traits_0b4c::max_size_6af1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_19b6(__n, align_of::<__hash_node_7c4a>())
    }
}

impl allocator_e8d3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_c54d {
        if __n > allocator_traits_e9f0::max_size_b047(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_35c3(__n, align_of::<__hash_node_c54d>())
    }
}

impl allocator_5025 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_eaaf {
        if __n > allocator_traits_1279::max_size_edc2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa28(__n, align_of::<__hash_node_eaaf>())
    }
}

impl allocator_22ad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_301c {
        if __n > allocator_traits_07a9::max_size_0108(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_39ac(__n, align_of::<__hash_node_301c>())
    }
}

impl allocator_2436 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_8afb {
        if __n > allocator_traits_ed4f::max_size_70cf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_766d(__n, align_of::<__hash_node_8afb>())
    }
}

impl allocator_aca3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2e31 {
        if __n > allocator_traits_adfb::max_size_3e21(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6115(__n, align_of::<__hash_node_2e31>())
    }
}

impl allocator_d967 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_9a32 {
        if __n > allocator_traits_73b9::max_size_c33f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fb1d(__n, align_of::<__hash_node_9a32>())
    }
}

impl allocator_de0f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_1b5b {
        if __n > allocator_traits_84ec::max_size_4a4a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2b73(__n, align_of::<__hash_node_1b5b>())
    }
}

impl allocator_1ba2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_55d5 {
        if __n > allocator_traits_84b5::max_size_3243(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa18(__n, align_of::<__hash_node_55d5>())
    }
}

impl allocator_8238 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d457 {
        if __n > allocator_traits_1057::max_size_fd38(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3ddc(__n, align_of::<__hash_node_d457>())
    }
}

impl allocator_b831 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_3fde {
        if __n > allocator_traits_6501::max_size_2173(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_02ac___element_count_usize_35_202ac(__n, align_of::<__hash_node_3fde>())
    }
}

impl allocator_157f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_63ff {
        if __n > allocator_traits_a320::max_size_3781(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d544(__n, align_of::<__hash_node_63ff>())
    }
}

impl allocator_2d4b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_ebb4 {
        if __n > allocator_traits_06af::max_size_8582(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fcf2(__n, align_of::<__hash_node_ebb4>())
    }
}

impl allocator_2cc1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_3bf9 {
        if __n > allocator_traits_6564::max_size_1f16(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8957(__n, align_of::<__hash_node_3bf9>())
    }
}

impl allocator_43c5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_013d {
        if __n > allocator_traits_7ec3::max_size_a033(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4a49(__n, align_of::<__hash_node_013d>())
    }
}

impl allocator_d85e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_6e32 {
        if __n > allocator_traits_6ee6::max_size_51e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3145(__n, align_of::<__hash_node_6e32>())
    }
}

impl allocator_1e6d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0605 {
        if __n > allocator_traits_082a::max_size_bbd2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6821(__n, align_of::<__hash_node_0605>())
    }
}

impl allocator_cb7a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4798 {
        if __n > allocator_traits_1717::max_size_ed3f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8108(__n, align_of::<__hash_node_4798>())
    }
}

impl allocator_fc35 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_1d02 {
        if __n > allocator_traits_e482::max_size_af8f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_639d(__n, align_of::<__hash_node_1d02>())
    }
}

impl allocator_e164 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_105c {
        if __n > allocator_traits_5732::max_size_7f6d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9018(__n, align_of::<__hash_node_105c>())
    }
}

impl allocator_5d41 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0ddd {
        if __n > allocator_traits_cf45::max_size_2de0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1608(__n, align_of::<__hash_node_0ddd>())
    }
}

impl allocator_929f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_de26 {
        if __n > allocator_traits_e4b3::max_size_30a7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8009(__n, align_of::<__hash_node_de26>())
    }
}

impl allocator_68e2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_be0e {
        if __n > allocator_traits_89ef::max_size_5c88(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9f02(__n, align_of::<__hash_node_be0e>())
    }
}

impl allocator_723c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_031a {
        if __n > allocator_traits_72a9::max_size_2b80(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_54c7(__n, align_of::<__hash_node_031a>())
    }
}

impl allocator_328b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_bd3e {
        if __n > allocator_traits_20fe::max_size_7b9d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8742(__n, align_of::<__hash_node_bd3e>())
    }
}

impl allocator_714e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_057e {
        if __n > allocator_traits_8e10::max_size_333c(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_02ac___element_count_usize_35_802ac(__n, align_of::<__hash_node_057e>())
    }
}

impl allocator_7281 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5af7 {
        if __n > allocator_traits_df27::max_size_78e2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c0b6(__n, align_of::<__hash_node_5af7>())
    }
}

impl allocator_c8f4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2387 {
        if __n > allocator_traits_296f::max_size_86bf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a9b1(__n, align_of::<__hash_node_2387>())
    }
}

impl allocator_c143 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_c5af {
        if __n > allocator_traits_5c90::max_size_7956(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba3f(__n, align_of::<__hash_node_c5af>())
    }
}

impl allocator_167d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_9a30 {
        if __n > allocator_traits_96a8::max_size_1d44(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bf77(__n, align_of::<__hash_node_9a30>())
    }
}

impl allocator_0c1e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_65cb {
        if __n > allocator_traits_aad2::max_size_8ee6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4368(__n, align_of::<__hash_node_65cb>())
    }
}

impl allocator_560f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_911d {
        if __n > allocator_traits_7a10::max_size_4b7b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1454(__n, align_of::<__hash_node_911d>())
    }
}

impl allocator_1a66 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4b0f {
        if __n > allocator_traits_02aa::max_size_dc66(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5a81(__n, align_of::<__hash_node_4b0f>())
    }
}

impl allocator_6c1c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_af08 {
        if __n > allocator_traits_142b::max_size_f3ce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6813(__n, align_of::<__hash_node_af08>())
    }
}

impl allocator_03d3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_1443 {
        if __n > allocator_traits_7dfd::max_size_5395(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9316(__n, align_of::<__hash_node_1443>())
    }
}

impl allocator_a617 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_f2e5 {
        if __n > allocator_traits_35e8::max_size_b26f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d37a(__n, align_of::<__hash_node_f2e5>())
    }
}

impl allocator_2980 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_67c9 {
        if __n > allocator_traits_0e09::max_size_c411(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b2bc(__n, align_of::<__hash_node_67c9>())
    }
}

impl allocator_3b7d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_9117 {
        if __n > allocator_traits_03df::max_size_e0da(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c644(__n, align_of::<__hash_node_9117>())
    }
}

impl allocator_9227 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_7c43 {
        if __n > allocator_traits_8018::max_size_520e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e5fb(__n, align_of::<__hash_node_7c43>())
    }
}

impl allocator_c3b5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4a94 {
        if __n > allocator_traits_5651::max_size_a701(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4447(__n, align_of::<__hash_node_4a94>())
    }
}

impl allocator_c69d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_f523 {
        if __n > allocator_traits_8f48::max_size_89a5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2c35(__n, align_of::<__hash_node_f523>())
    }
}

impl allocator_4ce0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_92b2 {
        if __n > allocator_traits_153a::max_size_f509(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f02c(__n, align_of::<__hash_node_92b2>())
    }
}

impl allocator_2c41 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d9d0 {
        if __n > allocator_traits_228a::max_size_b3af(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2d4c(__n, align_of::<__hash_node_d9d0>())
    }
}

impl allocator_8da9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_51ec {
        if __n > allocator_traits_9fda::max_size_1281(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0709(__n, align_of::<__hash_node_51ec>())
    }
}

impl allocator_d9d1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d24d {
        if __n > allocator_traits_bf44::max_size_5b3a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_17e0(__n, align_of::<__hash_node_d24d>())
    }
}

impl allocator_a5a4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b5c9 {
        if __n > allocator_traits_2120::max_size_7afe(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dcb7(__n, align_of::<__hash_node_b5c9>())
    }
}

impl allocator_15da {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_4213 {
        if __n > allocator_traits_c50b::max_size_e6bd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f9bb(__n, align_of::<__hash_node_4213>())
    }
}

impl allocator_4691 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_29fa {
        if __n > allocator_traits_2ae2::max_size_b243(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0c09(__n, align_of::<__hash_node_29fa>())
    }
}

impl allocator_0b64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_ab28 {
        if __n > allocator_traits_e3bc::max_size_af25(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d951(__n, align_of::<__hash_node_ab28>())
    }
}

impl allocator___hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_50c2d(this: *mut Self, __n: usize) -> *mut __hash_node_string_void_ptr {
        if __n > allocator_traits_5957::max_size_dcc1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_string_void_ptr(__n, align_of::<__hash_node_string_void_ptr>())
    }
}

impl allocator___hash_node_u32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_u32_void_ptr {
        if __n > allocator_traits_0b94::max_size_217a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_u32_void_ptr(__n, align_of::<__hash_node_u32_void_ptr>())
    }
}

impl allocator_5811 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_TraceStateObserver_ptr_void_ptr {
        if __n > allocator_traits_b850::max_size_74d1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a20e(__n, align_of::<__hash_node_TraceStateObserver_ptr_void_ptr>())
    }
}

impl allocator_b665 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_AllocationObserver_ptr_void_ptr {
        if __n > allocator_traits_816a::max_size_fd72(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_17ec(__n, align_of::<__hash_node_AllocationObserver_ptr_void_ptr>())
    }
}

impl allocator___hash_node_Builtin_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Builtin_void_ptr {
        if __n > allocator_traits_722c::max_size_417a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_Builtin_void_ptr(__n, align_of::<__hash_node_Builtin_void_ptr>())
    }
}

impl allocator_0606 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_CodeEntry_ptr_void_ptr {
        if __n > allocator_traits_19fc::max_size_d298(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b448(__n, align_of::<__hash_node_CodeEntry_ptr_void_ptr>())
    }
}

impl allocator_7f2f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Handle_HeapObject_void_ptr {
        if __n > allocator_traits_2272::max_size_06b6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4bbd(__n, align_of::<__hash_node_Handle_HeapObject_void_ptr>())
    }
}

impl allocator___hash_node_Isolate_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Isolate_ptr_void_ptr {
        if __n > allocator_traits_7af6::max_size_6404(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_Isolate_ptr_void_ptr(__n, align_of::<__hash_node_Isolate_ptr_void_ptr>())
    }
}

impl allocator_3048 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Tagged_HeapObject_void_ptr {
        if __n > allocator_traits_3065::max_size_c0e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0175(__n, align_of::<__hash_node_Tagged_HeapObject_void_ptr>())
    }
}

impl allocator_a487 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Tagged_Object_void_ptr {
        if __n > allocator_traits_f9e8::max_size_5f77(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fb7b(__n, align_of::<__hash_node_Tagged_Object_void_ptr>())
    }
}

impl allocator___hash_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Node_ptr_void_ptr {
        if __n > allocator_traits_3858::max_size_3b82(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_Node_ptr_void_ptr(__n, align_of::<__hash_node_Node_ptr_void_ptr>())
    }
}

impl allocator_780a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_NativeModule_ptr_void_ptr {
        if __n > allocator_traits_c86d::max_size_4421(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_61f5(__n, align_of::<__hash_node_NativeModule_ptr_void_ptr>())
    }
}

impl allocator_7c32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_CanonicalGroup_void_ptr {
        if __n > allocator_traits_10c1::max_size_abf0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8793(__n, align_of::<__hash_node_CanonicalGroup_void_ptr>())
    }
}

impl allocator_f04b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_CanonicalSingletonGroup_void_ptr {
        if __n > allocator_traits_7849::max_size_f8bd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7be6(__n, align_of::<__hash_node_CanonicalSingletonGroup_void_ptr>())
    }
}

impl allocator_f69e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_WasmCode_ptr_void_ptr {
        if __n > allocator_traits_1eda::max_size_2e21(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3ee0(__n, align_of::<__hash_node_WasmCode_ptr_void_ptr>())
    }
}

impl allocator___hash_node_WeakPtr_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_WeakPtr_ptr_void_ptr {
        if __n > allocator_traits_fd1c::max_size_9894(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_WeakPtr_ptr_void_ptr(__n, align_of::<__hash_node_WeakPtr_ptr_void_ptr>())
    }
}

impl allocator___hash_node_String16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_String16_void_ptr {
        if __n > allocator_traits_a41d::max_size_cd88(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_String16_void_ptr(__n, align_of::<__hash_node_String16_void_ptr>())
    }
}

impl allocator___hash_node_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_void_ptr_void_ptr {
        if __n > allocator_traits_849e::max_size_dad3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_void_ptr_void_ptr(__n, align_of::<__hash_node_void_ptr_void_ptr>())
    }
}

impl allocator_bea0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_3f41 {
        if __n > allocator_traits_9676::max_size_8d9c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f751(__n, align_of::<*mut __hash_node_base_3f41>())
    }
}

impl allocator_c328 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e0f6 {
        if __n > allocator_traits_28f3::max_size_07a5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bbe8(__n, align_of::<*mut __hash_node_base_e0f6>())
    }
}

impl allocator_663f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_949c {
        if __n > allocator_traits_b829::max_size_bcfb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f134(__n, align_of::<*mut __hash_node_base_949c>())
    }
}

impl allocator_8eb3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_86ab {
        if __n > allocator_traits_f7f2::max_size_8286(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_96d3(__n, align_of::<*mut __hash_node_base_86ab>())
    }
}

impl allocator_c5f2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ab82 {
        if __n > allocator_traits_8d0c::max_size_b953(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_28a1(__n, align_of::<*mut __hash_node_base_ab82>())
    }
}

impl allocator_c657 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr {
        if __n > allocator_traits_f89e::max_size_4f21(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4cf9(__n, align_of::<*mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr>())
    }
}

impl allocator_76c8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr {
        if __n > allocator_traits_353a::max_size_bcbf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5ad8(__n, align_of::<*mut __hash_node_base___hash_node_i32_void_ptr_ptr>())
    }
}

impl allocator_38a7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_72bd {
        if __n > allocator_traits_11ca::max_size_c1c8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a01d(__n, align_of::<*mut __hash_node_base_72bd>())
    }
}

impl allocator_1a58 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_afbc {
        if __n > allocator_traits_1d71::max_size_f42b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a3dd(__n, align_of::<*mut __hash_node_base_afbc>())
    }
}

impl allocator_66a3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_736b {
        if __n > allocator_traits_f0af::max_size_9b0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f5a9(__n, align_of::<*mut __hash_node_base_736b>())
    }
}

impl allocator_04b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_621a {
        if __n > allocator_traits_029d::max_size_2dd4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8974(__n, align_of::<*mut __hash_node_base_621a>())
    }
}

impl allocator_bbb6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4a4c {
        if __n > allocator_traits_1147::max_size_d826(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7d33(__n, align_of::<*mut __hash_node_base_4a4c>())
    }
}

impl allocator_57be {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_274b {
        if __n > allocator_traits_2e2a::max_size_3e76(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_46bb(__n, align_of::<*mut __hash_node_base_274b>())
    }
}

impl allocator_77cb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_2d7e {
        if __n > allocator_traits_8ac8::max_size_ba07(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_930d(__n, align_of::<*mut __hash_node_base_2d7e>())
    }
}

impl allocator_a426 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_347d {
        if __n > allocator_traits_c839::max_size_16e8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e1cd(__n, align_of::<*mut __hash_node_base_347d>())
    }
}

impl allocator_2f17 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ce3c {
        if __n > allocator_traits_41b3::max_size_c40d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0e87(__n, align_of::<*mut __hash_node_base_ce3c>())
    }
}

impl allocator_7734 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_39ca {
        if __n > allocator_traits_048b::max_size_cef4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_673c(__n, align_of::<*mut __hash_node_base_39ca>())
    }
}

impl allocator_e87c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d7aa {
        if __n > allocator_traits_0c17::max_size_2f2f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_87eb(__n, align_of::<*mut __hash_node_base_d7aa>())
    }
}

impl allocator_a191 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_49ad {
        if __n > allocator_traits_7c11::max_size_7659(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f063(__n, align_of::<*mut __hash_node_base_49ad>())
    }
}

impl allocator_dbcc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1f8b {
        if __n > allocator_traits_830d::max_size_68f1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8ef4(__n, align_of::<*mut __hash_node_base_1f8b>())
    }
}

impl allocator_19c1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c2fb {
        if __n > allocator_traits_b246::max_size_ccd1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4e62(__n, align_of::<*mut __hash_node_base_c2fb>())
    }
}

impl allocator_caf8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8a6b {
        if __n > allocator_traits_5d22::max_size_2fba(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_35d3(__n, align_of::<*mut __hash_node_base_8a6b>())
    }
}

impl allocator_d45a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4466 {
        if __n > allocator_traits_a01d::max_size_c1b0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_19e5(__n, align_of::<*mut __hash_node_base_4466>())
    }
}

impl allocator_2afe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_576a {
        if __n > allocator_traits_360d::max_size_b93e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a224(__n, align_of::<*mut __hash_node_base_576a>())
    }
}

impl allocator_a3f9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_edbe {
        if __n > allocator_traits_006f::max_size_fc5e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bb8d(__n, align_of::<*mut __hash_node_base_edbe>())
    }
}

impl allocator_1a7a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_3395 {
        if __n > allocator_traits_0c82::max_size_2f7f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_45e7(__n, align_of::<*mut __hash_node_base_3395>())
    }
}

impl allocator_a54f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e8f9 {
        if __n > allocator_traits_07dc::max_size_27e9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4823(__n, align_of::<*mut __hash_node_base_e8f9>())
    }
}

impl allocator_00d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4b55 {
        if __n > allocator_traits_9ff7::max_size_f40c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5773(__n, align_of::<*mut __hash_node_base_4b55>())
    }
}

impl allocator_c6fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8ca3 {
        if __n > allocator_traits_3e8a::max_size_2e4a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f30a(__n, align_of::<*mut __hash_node_base_8ca3>())
    }
}

impl allocator_0ca1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_197b {
        if __n > allocator_traits_6e4a::max_size_f1cc(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_700d___element_count_usize_35_2700d(__n, align_of::<*mut __hash_node_base_197b>())
    }
}

impl allocator_2af8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8610 {
        if __n > allocator_traits_d69b::max_size_3d74(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1c3e(__n, align_of::<*mut __hash_node_base_8610>())
    }
}

impl allocator_ddb2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7ca1 {
        if __n > allocator_traits_627d::max_size_1151(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b98e(__n, align_of::<*mut __hash_node_base_7ca1>())
    }
}

impl allocator_4f1f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a64b {
        if __n > allocator_traits_97c1::max_size_2c4b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fcca(__n, align_of::<*mut __hash_node_base_a64b>())
    }
}

impl allocator_799b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d668 {
        if __n > allocator_traits_b190::max_size_2b8f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4f9e(__n, align_of::<*mut __hash_node_base_d668>())
    }
}

impl allocator_2cc3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b968 {
        if __n > allocator_traits_2750::max_size_51ac(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2ef2(__n, align_of::<*mut __hash_node_base_b968>())
    }
}

impl allocator_ec74 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c47a {
        if __n > allocator_traits_237e::max_size_8863(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b9a8(__n, align_of::<*mut __hash_node_base_c47a>())
    }
}

impl allocator_c89b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_90ec {
        if __n > allocator_traits_692c::max_size_8e4b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5460(__n, align_of::<*mut __hash_node_base_90ec>())
    }
}

impl allocator_10ea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4850 {
        if __n > allocator_traits_0051::max_size_a9a9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_86e3(__n, align_of::<*mut __hash_node_base_4850>())
    }
}

impl allocator_95b2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7ba7 {
        if __n > allocator_traits_2c6f::max_size_3b0f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b149(__n, align_of::<*mut __hash_node_base_7ba7>())
    }
}

impl allocator_54d5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e959 {
        if __n > allocator_traits_7c23::max_size_03a1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_13ed(__n, align_of::<*mut __hash_node_base_e959>())
    }
}

impl allocator_e34e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d268 {
        if __n > allocator_traits_3936::max_size_1e07(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6872(__n, align_of::<*mut __hash_node_base_d268>())
    }
}

impl allocator_6d38 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7968 {
        if __n > allocator_traits_e60e::max_size_176f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_44bd(__n, align_of::<*mut __hash_node_base_7968>())
    }
}

impl allocator_de47 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_fafc {
        if __n > allocator_traits_18d5::max_size_ed2d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b8df(__n, align_of::<*mut __hash_node_base_fafc>())
    }
}

impl allocator_fd7d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_075a {
        if __n > allocator_traits_72c2::max_size_a6ff(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e2ad(__n, align_of::<*mut __hash_node_base_075a>())
    }
}

impl allocator_7385 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0a34 {
        if __n > allocator_traits_2f97::max_size_e45f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e284(__n, align_of::<*mut __hash_node_base_0a34>())
    }
}

impl allocator_3061 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ecac {
        if __n > allocator_traits_88a8::max_size_a8ce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6be8(__n, align_of::<*mut __hash_node_base_ecac>())
    }
}

impl allocator_9266 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c8c2 {
        if __n > allocator_traits_d9ae::max_size_30c5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dd0f(__n, align_of::<*mut __hash_node_base_c8c2>())
    }
}

impl allocator_1cec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_3bbe {
        if __n > allocator_traits_7029::max_size_417c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_77fb(__n, align_of::<*mut __hash_node_base_3bbe>())
    }
}

impl allocator_3448 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_fc49 {
        if __n > allocator_traits_d3fc::max_size_6849(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_345b(__n, align_of::<*mut __hash_node_base_fc49>())
    }
}

impl allocator_0f2b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9739 {
        if __n > allocator_traits_7a1d::max_size_210a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef60(__n, align_of::<*mut __hash_node_base_9739>())
    }
}

impl allocator_8ed3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1586 {
        if __n > allocator_traits_95ac::max_size_0057(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2eee(__n, align_of::<*mut __hash_node_base_1586>())
    }
}

impl allocator_4a7d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_6f96 {
        if __n > allocator_traits_0ffe::max_size_78a4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e09c(__n, align_of::<*mut __hash_node_base_6f96>())
    }
}

impl allocator_bd28 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0370 {
        if __n > allocator_traits_3d34::max_size_116c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a6db(__n, align_of::<*mut __hash_node_base_0370>())
    }
}

impl allocator_dc74 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_bd74 {
        if __n > allocator_traits_17e8::max_size_8782(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2630(__n, align_of::<*mut __hash_node_base_bd74>())
    }
}

impl allocator_2d11 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5e1b {
        if __n > allocator_traits_af2b::max_size_beb6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bba9(__n, align_of::<*mut __hash_node_base_5e1b>())
    }
}

impl allocator_d3ba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4bd9 {
        if __n > allocator_traits_e35b::max_size_571f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e6be(__n, align_of::<*mut __hash_node_base_4bd9>())
    }
}

impl allocator_29fc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e528 {
        if __n > allocator_traits_c29a::max_size_fb9e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_139d(__n, align_of::<*mut __hash_node_base_e528>())
    }
}

impl allocator_0a19 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8385 {
        if __n > allocator_traits_8d9a::max_size_964b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1261(__n, align_of::<*mut __hash_node_base_8385>())
    }
}

impl allocator_d8fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7b51 {
        if __n > allocator_traits_bf64::max_size_cac5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4c7b(__n, align_of::<*mut __hash_node_base_7b51>())
    }
}

impl allocator_4c6d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c782 {
        if __n > allocator_traits_f384::max_size_e558(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2b24(__n, align_of::<*mut __hash_node_base_c782>())
    }
}

impl allocator_9670 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0df2 {
        if __n > allocator_traits_b88e::max_size_a52a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8565(__n, align_of::<*mut __hash_node_base_0df2>())
    }
}

impl allocator_9433 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b21d {
        if __n > allocator_traits_ce49::max_size_f37b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b611(__n, align_of::<*mut __hash_node_base_b21d>())
    }
}

impl allocator_c057 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_3f67 {
        if __n > __Cr_allocator_traits_e5b3_4e5b3::max_size_3cc9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aeef(__n, align_of::<*mut __hash_node_base_3f67>())
    }
}

impl allocator_fba0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a917 {
        if __n > allocator_traits_958b::max_size_6d0c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fe3e(__n, align_of::<*mut __hash_node_base_a917>())
    }
}

impl allocator_8ed4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1928 {
        if __n > allocator_traits_7925::max_size_3a64(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3969(__n, align_of::<*mut __hash_node_base_1928>())
    }
}

impl allocator_b513 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_566a {
        if __n > allocator_traits_8cd6::max_size_c454(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ac7a(__n, align_of::<*mut __hash_node_base_566a>())
    }
}

impl allocator_e369 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_187c {
        if __n > allocator_traits_5927::max_size_2b0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_66f5(__n, align_of::<*mut __hash_node_base_187c>())
    }
}

impl allocator_ac6f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_cd1f {
        if __n > allocator_traits_ff63::max_size_83d6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7f2d(__n, align_of::<*mut __hash_node_base_cd1f>())
    }
}

impl allocator_e2df {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e199 {
        if __n > allocator_traits_2800::max_size_8717(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a465(__n, align_of::<*mut __hash_node_base_e199>())
    }
}

impl allocator_bd44 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9d25 {
        if __n > allocator_traits_9eba::max_size_2977(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_945b(__n, align_of::<*mut __hash_node_base_9d25>())
    }
}

impl allocator_bea4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_575d {
        if __n > allocator_traits_d556::max_size_7fe2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4153(__n, align_of::<*mut __hash_node_base_575d>())
    }
}

impl allocator_7a66 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_fade {
        if __n > allocator_traits_349a::max_size_bf32(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e5e6(__n, align_of::<*mut __hash_node_base_fade>())
    }
}

impl allocator_b624 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a3bc {
        if __n > allocator_traits_b84d::max_size_1667(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ec71(__n, align_of::<*mut __hash_node_base_a3bc>())
    }
}

impl allocator_b669 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4fd1 {
        if __n > allocator_traits_40d2::max_size_d9b9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_67a6(__n, align_of::<*mut __hash_node_base_4fd1>())
    }
}

impl allocator_d07f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9e93 {
        if __n > allocator_traits_bf50::max_size_d76c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cec6(__n, align_of::<*mut __hash_node_base_9e93>())
    }
}

impl allocator_ede4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e1ce {
        if __n > allocator_traits_0466::max_size_700f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_095a(__n, align_of::<*mut __hash_node_base_e1ce>())
    }
}

impl allocator_5ea6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8a54 {
        if __n > allocator_traits_fae4::max_size_c440(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1de9(__n, align_of::<*mut __hash_node_base_8a54>())
    }
}

impl allocator_e568 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_f02a {
        if __n > allocator_traits_1635::max_size_d9ad(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c4fd(__n, align_of::<*mut __hash_node_base_f02a>())
    }
}

impl allocator_bc87 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ef42 {
        if __n > allocator_traits_2c55::max_size_3a70(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_afef(__n, align_of::<*mut __hash_node_base_ef42>())
    }
}

impl allocator_72f5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b5af {
        if __n > allocator_traits_5bbc::max_size_0379(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5a3f(__n, align_of::<*mut __hash_node_base_b5af>())
    }
}

impl allocator_dfd2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_812e {
        if __n > allocator_traits_0c70::max_size_8a9e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f0e1(__n, align_of::<*mut __hash_node_base_812e>())
    }
}

impl allocator_f6f4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_751e {
        if __n > allocator_traits_4c57::max_size_9c5c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dfe5(__n, align_of::<*mut __hash_node_base_751e>())
    }
}

impl allocator_45ef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_12ee {
        if __n > allocator_traits_ab4f::max_size_1f76(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4fdb(__n, align_of::<*mut __hash_node_base_12ee>())
    }
}

impl allocator_8136 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9eba {
        if __n > allocator_traits_b950::max_size_e08c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_63ff(__n, align_of::<*mut __hash_node_base_9eba>())
    }
}

impl allocator_f84f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d106 {
        if __n > allocator_traits_0b44::max_size_0754(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a530(__n, align_of::<*mut __hash_node_base_d106>())
    }
}

impl allocator_d586 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9697 {
        if __n > allocator_traits_0077::max_size_492a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6d10(__n, align_of::<*mut __hash_node_base_9697>())
    }
}

impl allocator_d15f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ddde {
        if __n > allocator_traits_36dc::max_size_6549(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6b88(__n, align_of::<*mut __hash_node_base_ddde>())
    }
}

impl allocator_35e1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b089 {
        if __n > allocator_traits_6557::max_size_a71b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cef5(__n, align_of::<*mut __hash_node_base_b089>())
    }
}

impl allocator_2bf7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __Cr___hash_node_base_a514_5a514 {
        if __n > allocator_traits_4c2c::max_size_e0d1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_24e3(__n, align_of::<*mut __Cr___hash_node_base_a514_5a514>())
    }
}

impl allocator_6d0b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ed8e {
        if __n > allocator_traits_70d0::max_size_6de6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cb49(__n, align_of::<*mut __hash_node_base_ed8e>())
    }
}

impl allocator_0fe3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7111 {
        if __n > allocator_traits_3db0::max_size_72a2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ab41(__n, align_of::<*mut __hash_node_base_7111>())
    }
}

impl allocator_ebf8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_be2e {
        if __n > allocator_traits_2356::max_size_72d6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b5eb(__n, align_of::<*mut __hash_node_base_be2e>())
    }
}

impl allocator_d252 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d2f5 {
        if __n > allocator_traits_aab8::max_size_1807(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6c50(__n, align_of::<*mut __hash_node_base_d2f5>())
    }
}

impl allocator_fdee {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_215a {
        if __n > allocator_traits_962a::max_size_e6a1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_03ae(__n, align_of::<*mut __hash_node_base_215a>())
    }
}

impl allocator_927e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0443 {
        if __n > allocator_traits_6807::max_size_2816(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ed98(__n, align_of::<*mut __hash_node_base_0443>())
    }
}

impl allocator_d0de {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4fdb {
        if __n > allocator_traits_ab02::max_size_84e1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_750d(__n, align_of::<*mut __hash_node_base_4fdb>())
    }
}

impl allocator_c2a5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_eb0c {
        if __n > allocator_traits_2d21::max_size_f1d8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3307(__n, align_of::<*mut __hash_node_base_eb0c>())
    }
}

impl allocator_e0e1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ad8e {
        if __n > allocator_traits_fd16::max_size_8f88(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d9a7(__n, align_of::<*mut __hash_node_base_ad8e>())
    }
}

impl allocator_dfca {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_6428 {
        if __n > allocator_traits_e3b7::max_size_2042(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3224(__n, align_of::<*mut __hash_node_base_6428>())
    }
}

impl allocator_fda1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5c7a {
        if __n > allocator_traits_ecc2::max_size_d415(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3378(__n, align_of::<*mut __hash_node_base_5c7a>())
    }
}

impl allocator_3bd6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e612 {
        if __n > allocator_traits_902a::max_size_41b1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0e35(__n, align_of::<*mut __hash_node_base_e612>())
    }
}

impl allocator_cf3e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_44e6 {
        if __n > allocator_traits_fdad::max_size_c646(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c646(__n, align_of::<*mut __hash_node_base_44e6>())
    }
}

impl allocator_e2d1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_46a5 {
        if __n > allocator_traits_18a8::max_size_8bf6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2f76(__n, align_of::<*mut __hash_node_base_46a5>())
    }
}

impl allocator_7469 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e37f {
        if __n > allocator_traits_f1ef::max_size_14b0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ed77(__n, align_of::<*mut __hash_node_base_e37f>())
    }
}

impl allocator_64b0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_bc70 {
        if __n > allocator_traits_2088::max_size_a71e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_739b(__n, align_of::<*mut __hash_node_base_bc70>())
    }
}

impl allocator_272b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a2c4 {
        if __n > allocator_traits_d352::max_size_e498(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aea4(__n, align_of::<*mut __hash_node_base_a2c4>())
    }
}

impl allocator_30ad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_279e {
        if __n > allocator_traits_c4ae::max_size_ea32(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d8f3(__n, align_of::<*mut __hash_node_base_279e>())
    }
}

impl allocator_805f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_fb85 {
        if __n > allocator_traits_87c5::max_size_741b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_049a(__n, align_of::<*mut __hash_node_base_fb85>())
    }
}

impl allocator_f01d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __Cr___hash_node_base_a514_fa514 {
        if __n > allocator_traits_641b::max_size_8d1b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cf78(__n, align_of::<*mut __Cr___hash_node_base_a514_fa514>())
    }
}

impl allocator_9c61 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_03cf {
        if __n > allocator_traits_7b17::max_size_6d64(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_863c(__n, align_of::<*mut __hash_node_base_03cf>())
    }
}

impl allocator_0842 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a809 {
        if __n > allocator_traits_4e60::max_size_5153(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c68e(__n, align_of::<*mut __hash_node_base_a809>())
    }
}

impl allocator_dfdc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_de23 {
        if __n > allocator_traits_5d80::max_size_5495(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bf2c(__n, align_of::<*mut __hash_node_base_de23>())
    }
}

impl allocator_3095 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_a1bae(
        this: *mut Self,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        if __n > allocator_traits_3d58::max_size_1b41(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5d9e(__n, align_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>())
    }
}

impl allocator_d839 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr {
        if __n > allocator_traits_87ba::max_size_4f45(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b1e0(__n, align_of::<*mut __hash_node_base___hash_node_u32_void_ptr_ptr>())
    }
}

impl allocator_9245 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_f4a0 {
        if __n > allocator_traits_e93d::max_size_737e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_97c3(__n, align_of::<*mut __hash_node_base_f4a0>())
    }
}

impl allocator_a7e9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b790 {
        if __n > allocator_traits_3045::max_size_5561(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9f36(__n, align_of::<*mut __hash_node_base_b790>())
    }
}

impl allocator_27c8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
        if __n > allocator_traits_85b1::max_size_ce9f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b2ea(__n, align_of::<*mut __hash_node_base___hash_node_Builtin_void_ptr_ptr>())
    }
}

impl allocator_d505 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_336e {
        if __n > allocator_traits_81b4::max_size_c986(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f6bd(__n, align_of::<*mut __hash_node_base_336e>())
    }
}

impl allocator_356a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_28e0 {
        if __n > allocator_traits_e3b4::max_size_d56d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5f64(__n, align_of::<*mut __hash_node_base_28e0>())
    }
}

impl allocator_d88c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_bf86 {
        if __n > allocator_traits_b959::max_size_a1bd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_392c(__n, align_of::<*mut __hash_node_base_bf86>())
    }
}

impl allocator_2acd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4a58 {
        if __n > allocator_traits_b8d3::max_size_a317(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ff80(__n, align_of::<*mut __hash_node_base_4a58>())
    }
}

impl allocator_fbc0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_222c {
        if __n > allocator_traits_49ac::max_size_298f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_eb47(__n, align_of::<*mut __hash_node_base_222c>())
    }
}

impl allocator_4864 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4974 {
        if __n > allocator_traits_721e::max_size_bcd5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_518b(__n, align_of::<*mut __hash_node_base_4974>())
    }
}

impl allocator_e44b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_91b8 {
        if __n > allocator_traits_2e4a::max_size_15c4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba29(__n, align_of::<*mut __hash_node_base_91b8>())
    }
}

impl allocator_e4be {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_50f7 {
        if __n > allocator_traits_823f::max_size_2edb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a0c9(__n, align_of::<*mut __hash_node_base_50f7>())
    }
}

impl allocator_39ad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ce89 {
        if __n > allocator_traits_d596::max_size_62bb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_efe9(__n, align_of::<*mut __hash_node_base_ce89>())
    }
}

impl allocator_e5cf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c0bd {
        if __n > allocator_traits_c2c0::max_size_0eb9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_48ff(__n, align_of::<*mut __hash_node_base_c0bd>())
    }
}

impl allocator_442a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4589 {
        if __n > allocator_traits_e049::max_size_5037(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6148(__n, align_of::<*mut __hash_node_base_4589>())
    }
}

impl allocator_daaa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c07d {
        if __n > allocator_traits_87e1::max_size_4b59(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c520(__n, align_of::<*mut __hash_node_base_c07d>())
    }
}

impl allocator_949e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5dc5 {
        if __n > allocator_traits_4aa9::max_size_05cc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f56f(__n, align_of::<*mut __hash_node_base_5dc5>())
    }
}

impl allocator_0473 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_d1f4 {
        if __n > allocator_traits_ddb9::max_size_9070(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3334(__n, align_of::<__list_node_d1f4>())
    }
}

impl allocator_c752 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_2e71 {
        if __n > allocator_traits_5855::max_size_7c35(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef24(__n, align_of::<__list_node_2e71>())
    }
}

impl allocator___list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_Request_void_ptr {
        if __n > allocator_traits_b719::max_size_a04b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_Request_void_ptr(__n, align_of::<__list_node_Request_void_ptr>())
    }
}

impl allocator_8fdb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_EntryBuilder_void_ptr {
        if __n > allocator_traits_82b2::max_size_7d19(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5220(__n, align_of::<__list_node_EntryBuilder_void_ptr>())
    }
}

impl allocator_0fb7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __map_const_iterator_c9b9 {
        if __n > allocator_traits_c68e::max_size_5679(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d297(__n, align_of::<__map_const_iterator_c9b9>())
    }
}

impl allocator_1fb8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __map_const_iterator_2e1c {
        if __n > allocator_traits_3ba8::max_size_d8d4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1576(__n, align_of::<__map_const_iterator_2e1c>())
    }
}

impl allocator_50cb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_bool_allocator_bool {
        if __n > allocator_traits_cf01::max_size_7ab2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2b3a(__n, align_of::<__shared_ptr_emplace_bool_allocator_bool>())
    }
}

impl allocator_b354 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_dbc6 {
        if __n > allocator_traits_d608::max_size_ea31(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c594(__n, align_of::<__shared_ptr_emplace_dbc6>())
    }
}

impl allocator_f154 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_d581 {
        if __n > allocator_traits_d3bc::max_size_6620(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2c97(__n, align_of::<__shared_ptr_emplace_d581>())
    }
}

impl allocator_44fc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_string_allocator_string {
        if __n > allocator_traits_cdbc::max_size_305d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b959(__n, align_of::<__shared_ptr_emplace_string_allocator_string>())
    }
}

impl allocator_3f30 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
        if __n > allocator_traits_8bb7::max_size_659c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b87b(__n, align_of::<__shared_ptr_emplace_vector_u8_allocator_vector_u8>())
    }
}

impl allocator_2e0e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
        if __n > allocator_traits_9109::max_size_701f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bf44(__n, align_of::<__shared_ptr_emplace_vector_Chunk_ad4f>())
    }
}

impl allocator_c614 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
        if __n > allocator_traits_e944::max_size_810e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_92a0(__n, align_of::<__shared_ptr_emplace_vector_Chunk_26cb>())
    }
}

impl allocator_a978 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
        if __n > allocator_traits_1005::max_size_d538(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b20c(__n, align_of::<__shared_ptr_emplace_vector_Chunk_fc5d>())
    }
}

impl allocator_f76d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
        if __n > allocator_traits_6740::max_size_eec9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa5a(__n, align_of::<__shared_ptr_emplace_vector_Chunk_bdc7>())
    }
}

impl allocator_ef09 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Global_Value_b758 {
        if __n > allocator_traits_bf76::max_size_dc51(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c7c5(__n, align_of::<__shared_ptr_emplace_Global_Value_b758>())
    }
}

impl allocator_c63d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        if __n > allocator_traits_9ed7::max_size_fba8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dac9(__n, align_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>())
    }
}

impl allocator_997b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
        if __n > allocator_traits_bdbc::max_size_17eb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6ca2(__n, align_of::<__shared_ptr_emplace_WasmStreaming_68c6>())
    }
}

impl allocator_e998 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_19cc {
        if __n > allocator_traits_6ccd::max_size_59c8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0ed3(__n, align_of::<__shared_ptr_emplace_19cc>())
    }
}

impl allocator_843f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_8159 {
        if __n > allocator_traits_b142::max_size_3be2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5646(__n, align_of::<__shared_ptr_emplace_8159>())
    }
}

impl allocator_ec29 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_c0e1 {
        if __n > allocator_traits_4596::max_size_c6aa(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_07dc(__n, align_of::<__shared_ptr_emplace_c0e1>())
    }
}

impl allocator_a7c2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_35ca {
        if __n > allocator_traits_6f2e::max_size_1a52(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a205(__n, align_of::<__shared_ptr_emplace_35ca>())
    }
}

impl allocator_cfcd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_8f17 {
        if __n > __Cr_allocator_traits_c8ea_bc8ea::max_size_c1f4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2a26(__n, align_of::<__shared_ptr_emplace_8f17>())
    }
}

impl allocator_877d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_00d4 {
        if __n > allocator_traits_0e0c::max_size_8563(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ac91(__n, align_of::<__shared_ptr_emplace_00d4>())
    }
}

impl allocator_c998 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
        if __n > allocator_traits_24dc::max_size_96f8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9381(__n, align_of::<__shared_ptr_emplace_Counters_allocator_Counters>())
    }
}

impl allocator_511a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_05e3 {
        if __n > allocator_traits_d72f::max_size_45cf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7f4b(__n, align_of::<__shared_ptr_emplace_05e3>())
    }
}

impl allocator_02c1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_0df9 {
        if __n > allocator_traits_7124::max_size_eee8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_336d(__n, align_of::<__shared_ptr_emplace_0df9>())
    }
}

impl allocator_e2d2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_52b4 {
        if __n > allocator_traits_972e::max_size_b868(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_745e(__n, align_of::<__shared_ptr_emplace_52b4>())
    }
}

impl allocator_7e11 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_3dd8 {
        if __n > allocator_traits_6be6::max_size_cc42(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5b3d(__n, align_of::<__shared_ptr_emplace_3dd8>())
    }
}

impl allocator_6eef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
        if __n > allocator_traits_a05e::max_size_83a1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8db8(__n, align_of::<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper>())
    }
}

impl allocator_76a3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
        if __n > allocator_traits_3b84::max_size_0915(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0b30(__n, align_of::<__shared_ptr_emplace_Recorder_allocator_Recorder>())
    }
}

impl allocator_d242 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_3784 {
        if __n > allocator_traits_e62b::max_size_f22f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_58e5(__n, align_of::<__shared_ptr_emplace_3784>())
    }
}

impl allocator_6724 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
        if __n > allocator_traits_9c1e::max_size_23b2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7610(__n, align_of::<__shared_ptr_emplace_SectionBuffer_f433>())
    }
}

impl allocator_511b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
        if __n > allocator_traits_57b8::max_size_8898(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_14a3(__n, align_of::<__shared_ptr_emplace_WasmModule_allocator_WasmModule>())
    }
}

impl allocator_f236 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_65ea {
        if __n > allocator_traits_348f::max_size_f444(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b4bf(__n, align_of::<__shared_ptr_emplace_65ea>())
    }
}

impl allocator_5b0f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_9d0a {
        if __n > allocator_traits_8972::max_size_49e9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f916(__n, align_of::<__shared_ptr_emplace_9d0a>())
    }
}

impl allocator_c25c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_ecb4 {
        if __n > allocator_traits_9ed3::max_size_6bff(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c71f(__n, align_of::<__shared_ptr_emplace_ecb4>())
    }
}

impl allocator_5f48 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
        if __n > allocator_traits_8cba::max_size_fae9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4c3f(__n, align_of::<__shared_ptr_emplace_DefaultJobState_f6ca>())
    }
}

impl allocator_813b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_2614 {
        if __n > allocator_traits_5399::max_size_bb23(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7e56(__n, align_of::<__shared_ptr_emplace_2614>())
    }
}

impl allocator_d93c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_InjectedScript_02af {
        if __n > allocator_traits_76a6::max_size_6e78(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c31e(__n, align_of::<__shared_ptr_emplace_InjectedScript_02af>())
    }
}

impl allocator_2c5c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
        if __n > allocator_traits_cb75::max_size_cc8f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c0f3(__n, align_of::<__shared_ptr_emplace_StackFrame_allocator_StackFrame>())
    }
}

impl allocator_9dd9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_6989 {
        if __n > allocator_traits_4ed0::max_size_64d4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e61e(__n, align_of::<__shared_ptr_emplace_6989>())
    }
}

impl allocator_3911 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
        if __n > allocator_traits_a63a::max_size_00ae(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aef0(__n, align_of::<__shared_ptr_emplace_AsyncCallbacks_4194>())
    }
}

impl allocator___state_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __state_i8 {
        if __n > allocator_traits_allocator___state_i8_ptr::max_size_allocator___state_i8_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___state_i8_ptr(__n, align_of::<*mut __state_i8>())
    }
}

impl allocator___state_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __state_i8 {
        if __n > allocator_traits_allocator___state_i8::max_size_allocator___state_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___state_i8(__n, align_of::<__state_i8>())
    }
}

impl allocator___tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_u16_void_ptr {
        if __n > allocator_traits_2567::max_size_07d2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_u16_void_ptr(__n, align_of::<__tree_node_u16_void_ptr>())
    }
}

impl allocator_c189 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
        if __n > allocator_traits_675c::max_size_1435(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e85f(__n, align_of::<__tree_node_const_MemoryChunk_ptr_void_ptr>())
    }
}

impl allocator_8d01 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
        if __n > allocator_traits_f608::max_size_0fc4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c2c9(__n, align_of::<__tree_node_HeapObjectHeader_ptr_void_ptr>())
    }
}

impl allocator_9dc1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_WeakCallbackItem_void_ptr {
        if __n > allocator_traits_1a1b::max_size_7cbe(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5378(__n, align_of::<__tree_node_WeakCallbackItem_void_ptr>())
    }
}

impl allocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_i32_void_ptr {
        if __n > allocator_traits_0544::max_size_d3d1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_i32_void_ptr(__n, align_of::<__tree_node_i32_void_ptr>())
    }
}

impl allocator_37d1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1f21 {
        if __n > allocator_traits_7d86::max_size_5e28(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0328(__n, align_of::<__tree_node_1f21>())
    }
}

impl allocator_dbf3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8e2d {
        if __n > allocator_traits_ff86::max_size_2c82(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cde1(__n, align_of::<__tree_node_8e2d>())
    }
}

impl allocator_bc9b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b1f7 {
        if __n > allocator_traits_7c12::max_size_f86c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_51cf(__n, align_of::<__tree_node_b1f7>())
    }
}

impl allocator_8101 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_a66a {
        if __n > allocator_traits_022a::max_size_56b7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_664a(__n, align_of::<__tree_node_a66a>())
    }
}

impl allocator_6e7e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d3eb {
        if __n > allocator_traits_e7d2::max_size_2175(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f235(__n, align_of::<__tree_node_d3eb>())
    }
}

impl allocator_9b8b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_cc8f {
        if __n > allocator_traits_ff48::max_size_a3ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ca55(__n, align_of::<__tree_node_cc8f>())
    }
}

impl allocator_dba3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        if __n > allocator_traits_623f::max_size_0ab6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4d5e(__n, align_of::<__tree_node___value_type_i32_i32_void_ptr>())
    }
}

impl allocator_5c84 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_84b9 {
        if __n > allocator_traits_3e2e::max_size_c003(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3e5e(__n, align_of::<__tree_node_84b9>())
    }
}

impl allocator_0574 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_11e7 {
        if __n > allocator_traits_2102::max_size_6e56(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_99cb(__n, align_of::<__tree_node_11e7>())
    }
}

impl allocator_e916 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6134 {
        if __n > allocator_traits_e7d8::max_size_75e1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_261d(__n, align_of::<__tree_node_6134>())
    }
}

impl allocator_d91d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f713 {
        if __n > allocator_traits_7f37::max_size_a152(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0187(__n, align_of::<__tree_node_f713>())
    }
}

impl allocator_13fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1ad7 {
        if __n > allocator_traits_b22e::max_size_0af7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bbfa(__n, align_of::<__tree_node_1ad7>())
    }
}

impl allocator_b817 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_9c0f {
        if __n > allocator_traits_1d49::max_size_d6af(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6c68(__n, align_of::<__tree_node_9c0f>())
    }
}

impl allocator_147c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_05fb {
        if __n > allocator_traits_6c09::max_size_db0f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c341(__n, align_of::<__tree_node_05fb>())
    }
}

impl allocator_c2e5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b17c {
        if __n > allocator_traits_5cef::max_size_966d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2923(__n, align_of::<__tree_node_b17c>())
    }
}

impl allocator_55cf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_7b5e {
        if __n > allocator_traits_c875::max_size_edf3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d232(__n, align_of::<__tree_node_7b5e>())
    }
}

impl allocator_954f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8aee {
        if __n > allocator_traits_dd57::max_size_ff34(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6ade(__n, align_of::<__tree_node_8aee>())
    }
}

impl allocator_9b4d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3008 {
        if __n > allocator_traits_c112::max_size_490c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bc16(__n, align_of::<__tree_node_3008>())
    }
}

impl allocator_ce6d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b63b {
        if __n > allocator_traits_9b9b::max_size_eea3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d886(__n, align_of::<__tree_node_b63b>())
    }
}

impl allocator_3c13 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_a3b59(this: *mut Self, __n: usize) -> *mut __tree_node_7f6d {
        if __n > allocator_traits_eb5f::max_size_ca00(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_52eb(__n, align_of::<__tree_node_7f6d>())
    }
}

impl allocator_ecf5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_dafc {
        if __n > allocator_traits_3d37::max_size_2bf3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_698a(__n, align_of::<__tree_node_dafc>())
    }
}

impl allocator_54da {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_efc7 {
        if __n > allocator_traits_7eb7::max_size_d9bc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4f5d(__n, align_of::<__tree_node_efc7>())
    }
}

impl allocator_beea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8f77 {
        if __n > allocator_traits_5afc::max_size_0732(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0957(__n, align_of::<__tree_node_8f77>())
    }
}

impl allocator_28b7 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_d7759(this: *mut Self, __n: usize) -> *mut __tree_node_2ade {
        if __n > allocator_traits_a5a6::max_size_a06c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0cae(__n, align_of::<__tree_node_2ade>())
    }
}

impl allocator_c6d6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8b9f {
        if __n > allocator_traits_e2f6::max_size_4107(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4809(__n, align_of::<__tree_node_8b9f>())
    }
}

impl allocator_f909 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_a0cb {
        if __n > allocator_traits_b9e5::max_size_44db(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f72c(__n, align_of::<__tree_node_a0cb>())
    }
}

impl allocator_45f1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_u8_u8_void_ptr {
        if __n > allocator_traits_1a64::max_size_3759(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_070a(__n, align_of::<__tree_node___value_type_u8_u8_void_ptr>())
    }
}

impl allocator_6c41 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        if __n > allocator_traits_8989::max_size_e40f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e2ba(__n, align_of::<__tree_node___value_type_u32_i32_void_ptr>())
    }
}

impl allocator_56ca {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_u32_string_void_ptr {
        if __n > allocator_traits_ecda::max_size_b41c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e9b5(__n, align_of::<__tree_node___value_type_u32_string_void_ptr>())
    }
}

impl allocator_5ca6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0184 {
        if __n > allocator_traits_44ba::max_size_8998(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_de19(__n, align_of::<__tree_node_0184>())
    }
}

impl allocator_01d3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_9f1a {
        if __n > allocator_traits_1ae1::max_size_487b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_790a(__n, align_of::<__tree_node_9f1a>())
    }
}

impl allocator_db2c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0f1e {
        if __n > allocator_traits_6604::max_size_feea(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_76bf(__n, align_of::<__tree_node_0f1e>())
    }
}

impl allocator_cae8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        if __n > allocator_traits_6868::max_size_6efb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7352(__n, align_of::<__tree_node___value_type_u32_u32_void_ptr>())
    }
}

impl allocator_4deb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6a12 {
        if __n > allocator_traits_e6a1::max_size_3e67(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1822(__n, align_of::<__tree_node_6a12>())
    }
}

impl allocator_0769 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_fa79 {
        if __n > allocator_traits_d942::max_size_c5ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0467(__n, align_of::<__tree_node_fa79>())
    }
}

impl allocator_dbf7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e1ab {
        if __n > allocator_traits_2224::max_size_cc75(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_89c2(__n, align_of::<__tree_node_e1ab>())
    }
}

impl allocator_91f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_usize_i32_void_ptr {
        if __n > allocator_traits_d90f::max_size_910f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a58d(__n, align_of::<__tree_node___value_type_usize_i32_void_ptr>())
    }
}

impl allocator_ac0c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_9cf2 {
        if __n > allocator_traits_c440::max_size_3cb8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_53e3(__n, align_of::<__tree_node_9cf2>())
    }
}

impl allocator_306a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_43a7 {
        if __n > allocator_traits_6930::max_size_4d22(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9c72(__n, align_of::<__tree_node_43a7>())
    }
}

impl allocator_1124 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f73a {
        if __n > allocator_traits_0d66::max_size_a9be(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_058d(__n, align_of::<__tree_node_f73a>())
    }
}

impl allocator_ba2d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_usize_u32_void_ptr {
        if __n > allocator_traits_0510::max_size_8eb1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f596(__n, align_of::<__tree_node___value_type_usize_u32_void_ptr>())
    }
}

impl allocator_ef52 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_5714 {
        if __n > allocator_traits_1f4b::max_size_fc8b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e650(__n, align_of::<__tree_node_5714>())
    }
}

impl allocator_78d2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_66eb {
        if __n > allocator_traits_09f9::max_size_bcaf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_296d(__n, align_of::<__tree_node_66eb>())
    }
}

impl allocator_e2db {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b2bc {
        if __n > allocator_traits_e4cb::max_size_6780(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef4b(__n, align_of::<__tree_node_b2bc>())
    }
}

impl allocator_ec9d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_c255 {
        if __n > allocator_traits_bf3e::max_size_94fa(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4498(__n, align_of::<__tree_node_c255>())
    }
}

impl allocator_0694 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_77c2 {
        if __n > allocator_traits_09e2::max_size_f74d(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_90d6___element_count_usize_35_290d6(__n, align_of::<__tree_node_77c2>())
    }
}

impl allocator_f4fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_81d7 {
        if __n > allocator_traits_7e2f::max_size_a580(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_94f3(__n, align_of::<__tree_node_81d7>())
    }
}

impl allocator_8ddb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_adf4 {
        if __n > allocator_traits_0b79::max_size_c50c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e92b(__n, align_of::<__tree_node_adf4>())
    }
}

impl allocator_e05c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_eb0c {
        if __n > allocator_traits_a592::max_size_1acd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b8fd(__n, align_of::<__tree_node_eb0c>())
    }
}

impl allocator_4857 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_651f {
        if __n > allocator_traits_b1bd::max_size_a565(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bee7(__n, align_of::<__tree_node_651f>())
    }
}

impl allocator_cfb5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_73f1 {
        if __n > allocator_traits_fdf7::max_size_5965(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_700d___element_count_usize_35_5700d(__n, align_of::<__tree_node_73f1>())
    }
}

impl allocator_4905 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3428 {
        if __n > allocator_traits_60d5::max_size_5092(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_34d3(__n, align_of::<__tree_node_3428>())
    }
}

impl allocator_05a9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_bd7b {
        if __n > allocator_traits_b3e3::max_size_1571(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cf5c(__n, align_of::<__tree_node_bd7b>())
    }
}

impl allocator_07bc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_97bc {
        if __n > allocator_traits_8c30::max_size_4a64(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e3ea(__n, align_of::<__tree_node_97bc>())
    }
}

impl allocator_6265 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_bc6c {
        if __n > allocator_traits_9505::max_size_355c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_40a9(__n, align_of::<__tree_node_bc6c>())
    }
}

impl allocator_a825 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d314 {
        if __n > allocator_traits_9bf5::max_size_e520(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_882e(__n, align_of::<__tree_node_d314>())
    }
}

impl allocator_61fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e851 {
        if __n > allocator_traits_ab9f::max_size_2cf6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4081(__n, align_of::<__tree_node_e851>())
    }
}

impl allocator_c646 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b6a4 {
        if __n > allocator_traits_a8e2::max_size_a020(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b48d(__n, align_of::<__tree_node_b6a4>())
    }
}

impl allocator_5b81 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_2b94 {
        if __n > allocator_traits_2cec::max_size_947e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7a8f(__n, align_of::<__tree_node_2b94>())
    }
}

impl allocator_aefc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3e1f {
        if __n > allocator_traits_6593::max_size_c1a8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3e5d(__n, align_of::<__tree_node_3e1f>())
    }
}

impl allocator_b5f8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_020e {
        if __n > allocator_traits_6184::max_size_52a8(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_90d6___element_count_usize_35_390d6(__n, align_of::<__tree_node_020e>())
    }
}

impl allocator_c137 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
        if __n > allocator_traits_ac48::max_size_bf97(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1ae9(__n, align_of::<__tree_node_shared_ptr_NativeModule_void_ptr>())
    }
}

impl allocator___tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_f552d(this: *mut Self, __n: usize) -> *mut __tree_node_string_void_ptr {
        if __n > allocator_traits_5304::max_size_cd05(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_string_void_ptr(__n, align_of::<__tree_node_string_void_ptr>())
    }
}

impl allocator___tree_node_string_view_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_string_view_void_ptr {
        if __n > allocator_traits_33cc::max_size_c18f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_string_view_void_ptr(__n, align_of::<__tree_node_string_view_void_ptr>())
    }
}

impl allocator___tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_u32_void_ptr {
        if __n > allocator_traits_f64e::max_size_dc01(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_u32_void_ptr(__n, align_of::<__tree_node_u32_void_ptr>())
    }
}

impl allocator___tree_node_usize_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_usize_void_ptr {
        if __n > allocator_traits_7d7f::max_size_7895(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_usize_void_ptr(__n, align_of::<__tree_node_usize_void_ptr>())
    }
}

impl allocator_67ed {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_AddressRegion_void_ptr {
        if __n > allocator_traits_8375::max_size_33a6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e96a(__n, align_of::<__tree_node_AddressRegion_void_ptr>())
    }
}

impl allocator___tree_node_Builtin_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Builtin_void_ptr {
        if __n > allocator_traits_3aa3::max_size_aa11(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Builtin_void_ptr(__n, align_of::<__tree_node_Builtin_void_ptr>())
    }
}

impl allocator_b93c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_ElementsKind_void_ptr {
        if __n > allocator_traits_cdbe::max_size_af66(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_31f9(__n, align_of::<__tree_node_ElementsKind_void_ptr>())
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_b2efe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
        if __n > allocator_traits_5464::max_size_8392(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_3604d(
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_06d8a>(),
        )
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_3c81a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
        if __n > allocator_traits_68b4::max_size_7520(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_8f748(
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_b157e>(),
        )
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_0acc6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
        if __n > allocator_traits_5520::max_size_b0a0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_0e9cc(
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_9b7e3>(),
        )
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_d9026 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
        if __n > allocator_traits_41df::max_size_f830(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate___tree_node_Segment_void_ptr___element_count_usize_35_71511(
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_0e26b>(),
        )
    }
}

impl allocator_ac82 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
        if __n > allocator_traits_b367::max_size_4fdb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b496(__n, align_of::<__tree_node_Tagged_AccessorPair_void_ptr>())
    }
}

impl allocator_b5d0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Variable_ptr_void_ptr {
        if __n > allocator_traits_392c::max_size_d5c1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6c23(__n, align_of::<__tree_node_Variable_ptr_void_ptr>())
    }
}

impl allocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Node_ptr_void_ptr {
        if __n > allocator_traits_2277::max_size_4174(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Node_ptr_void_ptr(__n, align_of::<__tree_node_Node_ptr_void_ptr>())
    }
}

impl allocator___tree_node_RpoNumber_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_RpoNumber_void_ptr {
        if __n > allocator_traits_bf1a::max_size_67b9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_RpoNumber_void_ptr(__n, align_of::<__tree_node_RpoNumber_void_ptr>())
    }
}

impl allocator_38c6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
        if __n > allocator_traits_a0ef::max_size_9d59(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b60c(__n, align_of::<__tree_node_BasicBlock_ptr_void_ptr>())
    }
}

impl allocator___tree_node_String16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_String16_void_ptr {
        if __n > allocator_traits_9ad1::max_size_0b57(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_String16_void_ptr(__n, align_of::<__tree_node_String16_void_ptr>())
    }
}

impl allocator___tree_node_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_void_ptr_void_ptr {
        if __n > allocator_traits_d040::max_size_a26e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_void_ptr_void_ptr(__n, align_of::<__tree_node_void_ptr_void_ptr>())
    }
}

impl allocator_csub_match {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut csub_match {
        if __n > allocator_traits_allocator_csub_match::max_size_allocator_csub_match_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_csub_match(__n, align_of::<csub_match>())
    }
}

impl allocator_pair_i8_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i8_i8 {
        if __n > allocator_traits_allocator_pair_i8_i8::max_size_allocator_pair_i8_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i8_i8(__n, align_of::<pair_i8_i8>())
    }
}

impl allocator_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_const_i8_ptr_i32 {
        if __n > allocator_traits_allocator_pair_const_i8_ptr_i32::max_size_eeae(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_const_i8_ptr_i32(__n, align_of::<pair_const_i8_ptr_i32>())
    }
}

impl allocator_8dc3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
        if __n > allocator_traits_1f99::max_size_55b5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_40ed(__n, align_of::<pair_const_PhiOp_ptr_const_OpIndex>())
    }
}

impl allocator_1e21 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_const_void_ptr_const_void_ptr {
        if __n > allocator_traits_cd04::max_size_1726(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f505(__n, align_of::<pair_const_void_ptr_const_void_ptr>())
    }
}

impl allocator_pair_i32_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_i32 {
        if __n > allocator_traits_allocator_pair_i32_i32::max_size_allocator_pair_i32_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_i32(__n, align_of::<pair_i32_i32>())
    }
}

impl allocator_pair_i32_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_usize {
        if __n > allocator_traits_allocator_pair_i32_usize::max_size_allocator_pair_i32_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_usize(__n, align_of::<pair_i32_usize>())
    }
}

impl allocator_pair_i32_Label_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_Label_ptr {
        if __n > allocator_traits_allocator_pair_i32_Label_ptr::max_size_allocator_pair_i32_Label_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_Label_ptr(__n, align_of::<pair_i32_Label_ptr>())
    }
}

impl allocator_pair_i32_ValueNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_ValueNode_ptr {
        if __n > allocator_traits_allocator_pair_i32_ValueNode_ptr::max_size_5d0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_ValueNode_ptr(__n, align_of::<pair_i32_ValueNode_ptr>())
    }
}

impl allocator_pair_i32_String16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_String16 {
        if __n > allocator_traits_allocator_pair_i32_String16::max_size_allocator_pair_i32_String16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_String16(__n, align_of::<pair_i32_String16>())
    }
}

impl allocator_pair_i32_V8StackTraceId_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut pair_i32_V8StackTraceId {
        if __n > allocator_traits_fd08::max_size_250a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_V8StackTraceId_ptr(__n, align_of::<*mut pair_i32_V8StackTraceId>())
    }
}

impl allocator_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_i32_V8StackTraceId {
        if __n > allocator_traits_4206::max_size_5429(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_i32_V8StackTraceId(__n, align_of::<pair_i32_V8StackTraceId>())
    }
}

impl allocator_c62f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_9527 {
        if __n > allocator_traits_bf96::max_size_50f6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_42db(__n, align_of::<pair_9527>())
    }
}

impl allocator_f648 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_shared_ptr_NativeModule_bool {
        if __n > allocator_traits_b535::max_size_04ef(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9bad(__n, align_of::<pair_shared_ptr_NativeModule_bool>())
    }
}

impl allocator_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_span_const_u8_span_const_u8 {
        if __n > allocator_traits_2b02::max_size_da7f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_span_const_u8_span_const_u8(__n, align_of::<pair_span_const_u8_span_const_u8>())
    }
}

impl allocator_93ac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_span_const_u8_f2cd {
        if __n > allocator_traits_9706::max_size_3fba(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_da59(__n, align_of::<pair_span_const_u8_f2cd>())
    }
}

impl __Cr_allocator_pair_span_const_u8_member_c6b1d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_5423f {
        if __n > allocator_traits_d554::max_size_9fd2(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_7652d(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_5423f>(),
        )
    }
}

impl __Cr_allocator_pair_span_const_u8_member_d22bc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_1a949 {
        if __n > allocator_traits_6658::max_size_121e(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_68788(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_1a949>(),
        )
    }
}

impl __Cr_allocator_pair_span_const_u8_member_5e32e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_f376f {
        if __n > allocator_traits_dddd::max_size_38cf(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_1c6c1(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_f376f>(),
        )
    }
}

impl __Cr_allocator_pair_span_const_u8_member_652cf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_220ec {
        if __n > allocator_traits_e89c::max_size_10b2(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_2b233(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_220ec>(),
        )
    }
}

impl __Cr_allocator_pair_span_const_u8_member_342fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
        if __n > allocator_traits_d8cd::max_size_b241(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_de8fb(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_1bc98>(),
        )
    }
}

impl __Cr_allocator_pair_span_const_u8_member_e9219 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_span_const_u8_member_022b3 {
        if __n > allocator_traits_2752::max_size_48be(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_span_const_u8_member___element_count_usize_35_23e9a(
            __n,
            align_of::<__Cr_pair_span_const_u8_member_022b3>(),
        )
    }
}

impl allocator_pair_string_f64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_f64 {
        if __n > allocator_traits_allocator_pair_string_f64::max_size_allocator_pair_string_f64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_f64(__n, align_of::<pair_string_f64>())
    }
}

impl allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_58b26(this: *mut Self, __n: usize) -> *mut pair_string_string {
        if __n > allocator_traits_allocator_pair_string_string::__Cr_max_size_allocator_pair_string_string_0_allocator_pair_string_string_ref_385_a46e5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_string(__n, align_of::<pair_string_string>())
    }
}

impl allocator_pair_u32_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_u8 {
        if __n > allocator_traits_allocator_pair_u32_u8::max_size_allocator_pair_u32_u8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_u8(__n, align_of::<pair_u32_u8>())
    }
}

impl allocator_pair_u32_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_u32 {
        if __n > allocator_traits_allocator_pair_u32_u32::max_size_allocator_pair_u32_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_u32(__n, align_of::<pair_u32_u32>())
    }
}

impl allocator_pair_u32_CallTargetVector {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_CallTargetVector {
        if __n > allocator_traits_df62::max_size_7ad2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_CallTargetVector(__n, align_of::<pair_u32_CallTargetVector>())
    }
}

impl __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_u32_UnresolvedForwardRef_55b09 {
        if __n > allocator_traits_eb4c::max_size_cbed(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_23d7c(
            __n,
            align_of::<__Cr_pair_u32_UnresolvedForwardRef_55b09>(),
        )
    }
}

impl __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_u32_UnresolvedForwardRef_a616e {
        if __n > allocator_traits_b0d5::max_size_db0d(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_u32_UnresolvedForwardRef___element_count_usize_35_51aeb(
            __n,
            align_of::<__Cr_pair_u32_UnresolvedForwardRef_a616e>(),
        )
    }
}

impl allocator_pair_u32_WellKnownImport {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_WellKnownImport {
        if __n > allocator_traits_ce09::max_size_f223(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_WellKnownImport(__n, align_of::<pair_u32_WellKnownImport>())
    }
}

impl __Cr_allocator_pair_fn_void_ptr_ae888 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_fn_void_ptr_0232b {
        if __n > __Cr_allocator_traits_allocator_pair_fn_void_ptr_ae773::max_size_allocator_pair_fn_void_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_491a8(
            __n,
            align_of::<__Cr_pair_fn_void_ptr_0232b>(),
        )
    }
}

impl allocator_pair_usize_const_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_usize_const_i8_ptr {
        if __n > allocator_traits_f46d::max_size_7b4c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_const_i8_ptr(__n, align_of::<pair_usize_const_i8_ptr>())
    }
}

impl allocator_pair_usize_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_usize_u32 {
        if __n > allocator_traits_allocator_pair_usize_u32::max_size_allocator_pair_usize_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_u32(__n, align_of::<pair_usize_u32>())
    }
}

impl allocator_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut pair_usize_usize {
        if __n > allocator_traits_allocator_pair_usize_usize_ptr::max_size_allocator_pair_usize_usize_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_usize_ptr(__n, align_of::<*mut pair_usize_usize>())
    }
}

impl allocator_pair_usize_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_usize_usize {
        if __n > allocator_traits_allocator_pair_usize_usize::max_size_allocator_pair_usize_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_usize(__n, align_of::<pair_usize_usize>())
    }
}

impl allocator_pair_usize_NormalPage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_usize_NormalPage_ptr {
        if __n > allocator_traits_1487::max_size_d7b0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_NormalPage_ptr(__n, align_of::<pair_usize_NormalPage_ptr>())
    }
}

impl allocator_pair_Global_Context_const_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Global_Context_const_i8_ptr {
        if __n > allocator_traits_19f4::max_size_e3a9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Global_Context_const_i8_ptr(__n, align_of::<pair_Global_Context_const_i8_ptr>())
    }
}

impl allocator_pair_JSDispatchHandle_u16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_JSDispatchHandle_u16 {
        if __n > allocator_traits_8041::max_size_72f7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_JSDispatchHandle_u16(__n, align_of::<pair_JSDispatchHandle_u16>())
    }
}

impl allocator_a281 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Node_ptr_PendingPhantomCallback {
        if __n > allocator_traits_feb7::max_size_46a9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6761(__n, align_of::<pair_Node_ptr_PendingPhantomCallback>())
    }
}

impl allocator_3b7b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_41d9 {
        if __n > allocator_traits_21e2::max_size_f751(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3c70(__n, align_of::<pair_41d9>())
    }
}

impl allocator_pair_Handle_Object_Handle_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Handle_Object_Handle_Object {
        if __n > allocator_traits_d907::max_size_7d37(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Handle_Object_Handle_Object(__n, align_of::<pair_Handle_Object_Handle_Object>())
    }
}

impl allocator_70da {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_a11d {
        if __n > allocator_traits_861e::max_size_3d10(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba9d(__n, align_of::<pair_a11d>())
    }
}

impl allocator_49d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Handle_String__Handle_Object {
        if __n > allocator_traits_ece8::max_size_3d5c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a8d7(__n, align_of::<pair_Handle_String__Handle_Object>())
    }
}

impl allocator_pair_InstanceType_MapRef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_InstanceType_MapRef {
        if __n > allocator_traits_7b45::max_size_387a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_InstanceType_MapRef(__n, align_of::<pair_InstanceType_MapRef>())
    }
}

impl allocator_e81d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Literal_ptr_f5fa {
        if __n > allocator_traits_993d::max_size_9bbb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f07e(__n, align_of::<pair_Literal_ptr_f5fa>())
    }
}

impl allocator_fdf7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Literal_ptr_7e99 {
        if __n > allocator_traits_f374::max_size_b563(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_631a(__n, align_of::<pair_Literal_ptr_7e99>())
    }
}

impl allocator_9892 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_ParallelWorkItem_MutablePage_ptr {
        if __n > __Cr_allocator_traits_ec32_bec32::max_size_6938(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_23b0(__n, align_of::<pair_ParallelWorkItem_MutablePage_ptr>())
    }
}

impl allocator_pair_Tagged_String__i32_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut pair_Tagged_String__i32 {
        if __n > allocator_traits_e4d5::max_size_3f6a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Tagged_String__i32_ptr(__n, align_of::<*mut pair_Tagged_String__i32>())
    }
}

impl allocator_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Tagged_String__i32 {
        if __n > allocator_traits_3d40::max_size_d763(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Tagged_String__i32(__n, align_of::<pair_Tagged_String__i32>())
    }
}

impl allocator_pair_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Variable_ptr_Variable_ptr {
        if __n > allocator_traits_ea10::max_size_a860(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Variable_ptr_Variable_ptr(__n, align_of::<pair_Variable_ptr_Variable_ptr>())
    }
}

impl allocator_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_VariableProxy_ptr_i32 {
        if __n > allocator_traits_4d43::max_size_ecee(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_VariableProxy_ptr_i32(__n, align_of::<pair_VariableProxy_ptr_i32>())
    }
}

impl allocator_de5c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut pair_Nestability_unique_ptr_Task {
        if __n > allocator_traits_9a4b::max_size_7c1d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_744b(__n, align_of::<*mut pair_Nestability_unique_ptr_Task>())
    }
}

impl allocator_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Nestability_unique_ptr_Task {
        if __n > allocator_traits_ca48::max_size_c9d9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Nestability_unique_ptr_Task(__n, align_of::<pair_Nestability_unique_ptr_Task>())
    }
}

impl allocator_772a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_String16_5977 {
        if __n > allocator_traits_1d0a::max_size_e838(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fe15(__n, align_of::<pair_String16_5977>())
    }
}

impl __Cr_allocator_pair_fn_void_ptr_c5b6e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        if __n > __Cr_allocator_traits_allocator_pair_fn_void_ptr_4a339::max_size_allocator_pair_fn_void_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_7de94(
            __n,
            align_of::<__Cr_pair_fn_void_ptr_b2c61>(),
        )
    }
}

impl allocator_pair_fn_void_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
        if __n > allocator_traits_allocator_pair_fn_void_ptr_ptr::max_size_allocator_pair_fn_void_ptr_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_fn_void_ptr_ptr(__n, align_of::<*mut __Cr_pair_fn_void_ptr_77475>())
    }
}

impl __Cr_allocator_pair_fn_void_ptr_54781 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_pair_fn_void_ptr_77475 {
        if __n > __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::max_size_allocator_pair_fn_void_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_pair_fn_void_ptr___element_count_usize_35_85b00(
            __n,
            align_of::<__Cr_pair_fn_void_ptr_77475>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_BackingStore_65a1d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
        if __n > allocator_traits_3ff8::max_size_7f35(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_07912(
            __n,
            align_of::<__Cr_shared_ptr_BackingStore_e6e27>(),
        )
    }
}

impl allocator_shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_Global_Value {
        if __n > allocator_traits_dc40::max_size_e0d3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_Global_Value(__n, align_of::<shared_ptr_Global_Value>())
    }
}

impl __Cr_allocator_shared_ptr_BackingStore_47487 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        if __n > allocator_traits_be88::max_size_1d32(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_BackingStore___element_count_usize_35_d6e8d(
            __n,
            align_of::<__Cr_shared_ptr_BackingStore_908c5>(),
        )
    }
}

impl allocator_shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_NativeModule {
        if __n > allocator_traits_beb0::max_size_a2f1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_NativeModule(__n, align_of::<shared_ptr_NativeModule>())
    }
}

impl allocator_shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_SectionBuffer {
        if __n > allocator_traits_600f::max_size_2c28(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_SectionBuffer(__n, align_of::<shared_ptr_SectionBuffer>())
    }
}

impl allocator_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_AsyncStackTrace {
        if __n > allocator_traits_4793::max_size_61b3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_AsyncStackTrace(__n, align_of::<shared_ptr_AsyncStackTrace>())
    }
}

impl allocator_shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_StackFrame {
        if __n > allocator_traits_allocator_shared_ptr_StackFrame::max_size_ecde(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_StackFrame(__n, align_of::<shared_ptr_StackFrame>())
    }
}

impl allocator_shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_V8DebuggerScript {
        if __n > allocator_traits_30b0::max_size_aead(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_V8DebuggerScript(__n, align_of::<shared_ptr_V8DebuggerScript>())
    }
}

impl allocator_span_const_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut span_const_i8 {
        if __n > allocator_traits_allocator_span_const_i8::max_size_allocator_span_const_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_span_const_i8(__n, align_of::<span_const_i8>())
    }
}

impl allocator_ssub_match {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ssub_match {
        if __n > allocator_traits_allocator_ssub_match::max_size_allocator_ssub_match_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ssub_match(__n, align_of::<ssub_match>())
    }
}

impl allocator_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_b2246(this: *mut Self, __n: usize) -> *mut string {
        if __n
            > allocator_traits_allocator_string::__Cr_max_size_allocator_string_0_allocator_string_ref_385_9752b(*this)
        {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_string(__n, align_of::<string>())
    }
}

impl allocator_string_view {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut string_view {
        if __n > allocator_traits_allocator_string_view::max_size_allocator_string_view_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_string_view(__n, align_of::<string_view>())
    }
}

impl allocator_thread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut thread {
        if __n > allocator_traits_allocator_thread::max_size_allocator_thread_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_thread(__n, align_of::<thread>())
    }
}

impl allocator_9b49 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_const_i8_ptr_601b {
        if __n > allocator_traits_e46d::max_size_ef68(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a391(__n, align_of::<tuple_const_i8_ptr_601b>())
    }
}

impl allocator_47f1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_const_i8_ptr_0dbc {
        if __n > allocator_traits_2ca2::max_size_2a2a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_801e(__n, align_of::<tuple_const_i8_ptr_0dbc>())
    }
}

impl allocator_tuple_u32_u32_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_u32_u32_u32 {
        if __n > allocator_traits_allocator_tuple_u32_u32_u32::max_size_allocator_tuple_u32_u32_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_u32_u32_u32(__n, align_of::<tuple_u32_u32_u32>())
    }
}

impl allocator_tuple_Flag_ptr_Flag_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_Flag_ptr_Flag_ptr {
        if __n > allocator_traits_6073::max_size_2b32(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_Flag_ptr_Flag_ptr(__n, align_of::<tuple_Flag_ptr_Flag_ptr>())
    }
}

impl allocator_7958 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
        if __n > allocator_traits_34d6::max_size_d813(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fe65(__n, align_of::<tuple_Tagged_HeapObject_SlotType_usize>())
    }
}

impl allocator_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_i8_array {
        if __n > allocator_traits_allocator_unique_ptr_i8_array::max_size_allocator_unique_ptr_i8_array_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_i8_array(__n, align_of::<unique_ptr_i8_array>())
    }
}

impl allocator_unique_ptr_BaseSpace {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_BaseSpace {
        if __n > allocator_traits_allocator_unique_ptr_BaseSpace::max_size_allocator_unique_ptr_BaseSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_BaseSpace(__n, align_of::<unique_ptr_BaseSpace>())
    }
}

impl allocator_8015 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_array_PersistentNode_256 {
        if __n > allocator_traits_6e2e::max_size_61a4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a6f8(__n, align_of::<unique_ptr_array_PersistentNode_256>())
    }
}

impl allocator_unique_ptr_Node {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Node {
        if __n > allocator_traits_allocator_unique_ptr_Node::max_size_allocator_unique_ptr_Node_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Node(__n, align_of::<unique_ptr_Node>())
    }
}

impl allocator_unique_ptr_IdleTask_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut unique_ptr_IdleTask {
        if __n > allocator_traits_8e7b::max_size_112d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_IdleTask_ptr(__n, align_of::<*mut unique_ptr_IdleTask>())
    }
}

impl allocator_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_IdleTask {
        if __n > allocator_traits_allocator_unique_ptr_IdleTask::max_size_allocator_unique_ptr_IdleTask_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_IdleTask(__n, align_of::<unique_ptr_IdleTask>())
    }
}

impl allocator_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
        if __n > allocator_traits_allocator_unique_ptr_Task_ptr::max_size_allocator_unique_ptr_Task_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Task_ptr(__n, align_of::<*mut __Cr_unique_ptr_Task_abff1>())
    }
}

impl allocator_unique_ptr_Task {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_Task_abff1 {
        if __n > allocator_traits_allocator_unique_ptr_Task::max_size_allocator_unique_ptr_Task_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Task(__n, align_of::<__Cr_unique_ptr_Task_abff1>())
    }
}

impl allocator_unique_ptr_ParallelItem {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ParallelItem {
        if __n > __Cr_allocator_traits_c78f_ac78f::max_size_1cc4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ParallelItem(__n, align_of::<unique_ptr_ParallelItem>())
    }
}

impl allocator_unique_ptr_TaskState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_TaskState {
        if __n > allocator_traits_allocator_unique_ptr_TaskState::max_size_allocator_unique_ptr_TaskState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_TaskState(__n, align_of::<unique_ptr_TaskState>())
    }
}

impl allocator_unique_ptr_CpuProfile {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CpuProfile {
        if __n > allocator_traits_allocator_unique_ptr_CpuProfile::max_size_b0eb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CpuProfile(__n, align_of::<unique_ptr_CpuProfile>())
    }
}

impl allocator_unique_ptr_Evacuator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Evacuator {
        if __n > allocator_traits_allocator_unique_ptr_Evacuator::max_size_allocator_unique_ptr_Evacuator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Evacuator(__n, align_of::<unique_ptr_Evacuator>())
    }
}

impl allocator_unique_ptr_HeapSnapshot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_HeapSnapshot {
        if __n > allocator_traits_cca8::max_size_6c65(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_HeapSnapshot(__n, align_of::<unique_ptr_HeapSnapshot>())
    }
}

impl allocator_unique_ptr_Scavenger {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Scavenger {
        if __n > allocator_traits_allocator_unique_ptr_Scavenger::max_size_allocator_unique_ptr_Scavenger_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Scavenger(__n, align_of::<unique_ptr_Scavenger>())
    }
}

impl allocator_unique_ptr_BlockVector {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_BlockVector {
        if __n > allocator_traits_allocator_unique_ptr_BlockVector::max_size_0f75(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_BlockVector(__n, align_of::<unique_ptr_BlockVector>())
    }
}

impl allocator_9a7d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut unique_ptr_TurbofanCompilationJob {
        if __n > allocator_traits_c448::max_size_7441(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3b0e(__n, align_of::<*mut unique_ptr_TurbofanCompilationJob>())
    }
}

impl allocator_8103 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_TurbofanCompilationJob {
        if __n > allocator_traits_c11d::max_size_c18e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4975(__n, align_of::<unique_ptr_TurbofanCompilationJob>())
    }
}

impl allocator_unique_ptr_UpdatingItem {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_UpdatingItem {
        if __n > allocator_traits_4e31::max_size_2c66(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_UpdatingItem(__n, align_of::<unique_ptr_UpdatingItem>())
    }
}

impl allocator_unique_ptr_DelayedEventBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut unique_ptr_DelayedEventBase {
        if __n > allocator_traits_2712::max_size_360d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_DelayedEventBase_ptr(__n, align_of::<*mut unique_ptr_DelayedEventBase>())
    }
}

impl allocator_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_DelayedEventBase {
        if __n > allocator_traits_2b48::max_size_3375(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_DelayedEventBase(__n, align_of::<unique_ptr_DelayedEventBase>())
    }
}

impl allocator_unique_ptr_QueueImpl {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_QueueImpl {
        if __n > allocator_traits_allocator_unique_ptr_QueueImpl::max_size_allocator_unique_ptr_QueueImpl_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_QueueImpl(__n, align_of::<unique_ptr_QueueImpl>())
    }
}

impl allocator_unique_ptr_AsyncCompileJob {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_AsyncCompileJob {
        if __n > allocator_traits_0757::max_size_34fc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_AsyncCompileJob(__n, align_of::<unique_ptr_AsyncCompileJob>())
    }
}

impl allocator_2dfd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CompilationEventCallback {
        if __n > allocator_traits_e4de::max_size_6d40(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa04(__n, align_of::<unique_ptr_CompilationEventCallback>())
    }
}

impl allocator_unique_ptr_StackMemory {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_StackMemory {
        if __n > allocator_traits_allocator_unique_ptr_StackMemory::max_size_5e11(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_StackMemory(__n, align_of::<unique_ptr_StackMemory>())
    }
}

impl allocator_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_WasmCode {
        if __n > allocator_traits_allocator_unique_ptr_WasmCode::max_size_allocator_unique_ptr_WasmCode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_WasmCode(__n, align_of::<unique_ptr_WasmCode>())
    }
}

impl allocator_unique_ptr_WorkerThread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_WorkerThread {
        if __n > allocator_traits_c364::max_size_da5e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_WorkerThread(__n, align_of::<unique_ptr_WorkerThread>())
    }
}

impl allocator_unique_ptr_TraceBufferChunk {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_TraceBufferChunk {
        if __n > allocator_traits_ad46::max_size_5e16(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_TraceBufferChunk(__n, align_of::<unique_ptr_TraceBufferChunk>())
    }
}

impl allocator_unique_ptr_V8ConsoleMessage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut unique_ptr_V8ConsoleMessage {
        if __n > allocator_traits_8b44::max_size_2101(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_V8ConsoleMessage_ptr(__n, align_of::<*mut unique_ptr_V8ConsoleMessage>())
    }
}

impl allocator_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_V8ConsoleMessage {
        if __n > allocator_traits_319e::max_size_0342(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_V8ConsoleMessage(__n, align_of::<unique_ptr_V8ConsoleMessage>())
    }
}

impl allocator_unique_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_V8DebuggerScript {
        if __n > allocator_traits_2b1f::max_size_03c1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_V8DebuggerScript(__n, align_of::<unique_ptr_V8DebuggerScript>())
    }
}

impl allocator_unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Inspectable {
        if __n > allocator_traits_allocator_unique_ptr_Inspectable::max_size_2f67(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Inspectable(__n, align_of::<unique_ptr_Inspectable>())
    }
}

impl __Cr_allocator_unique_ptr_SearchMatch_33610 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_SearchMatch_25ae3 {
        if __n > __Cr_allocator_traits_allocator_unique_ptr_SearchMatch_4f913::max_size_fe89(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_75ed4(
            __n,
            align_of::<__Cr_unique_ptr_SearchMatch_25ae3>(),
        )
    }
}

impl allocator_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_BreakLocation {
        if __n > allocator_traits_a225::max_size_e954(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_BreakLocation(__n, align_of::<unique_ptr_BreakLocation>())
    }
}

impl __Cr_allocator_unique_ptr_CallFrame_5d0d1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_CallFrame_bd9ae {
        if __n
            > __Cr_allocator_traits_allocator_unique_ptr_CallFrame_f42fb::max_size_allocator_unique_ptr_CallFrame_0(
                *this,
            )
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_e4880(
            __n,
            align_of::<__Cr_unique_ptr_CallFrame_bd9ae>(),
        )
    }
}

impl allocator_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_DebugSymbols {
        if __n > allocator_traits_9137::max_size_49c6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_DebugSymbols(__n, align_of::<unique_ptr_DebugSymbols>())
    }
}

impl allocator_unique_ptr_Location {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Location {
        if __n > allocator_traits_allocator_unique_ptr_Location::max_size_allocator_unique_ptr_Location_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Location(__n, align_of::<unique_ptr_Location>())
    }
}

impl allocator_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_LocationRange {
        if __n > allocator_traits_78da::max_size_396f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_LocationRange(__n, align_of::<unique_ptr_LocationRange>())
    }
}

impl allocator_unique_ptr_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ResolvedBreakpoint {
        if __n > __Cr_allocator_traits_8788_b8788::max_size_37e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ResolvedBreakpoint(__n, align_of::<unique_ptr_ResolvedBreakpoint>())
    }
}

impl allocator_unique_ptr_Scope {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Scope {
        if __n > allocator_traits_allocator_unique_ptr_Scope::max_size_allocator_unique_ptr_Scope_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Scope(__n, align_of::<unique_ptr_Scope>())
    }
}

impl allocator_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ScriptPosition {
        if __n > allocator_traits_87d5::max_size_cf41(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ScriptPosition(__n, align_of::<unique_ptr_ScriptPosition>())
    }
}

impl __Cr_allocator_unique_ptr_SearchMatch_4d78a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_SearchMatch_f5056 {
        if __n > __Cr_allocator_traits_allocator_unique_ptr_SearchMatch_3ddfe::max_size_e2a2(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_SearchMatch___element_count_usize_35_0c0f8(
            __n,
            align_of::<__Cr_unique_ptr_SearchMatch_f5056>(),
        )
    }
}

impl allocator_3177 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CollectGarbageCallback {
        if __n > allocator_traits_fd0a::max_size_e21c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba1e(__n, align_of::<unique_ptr_CollectGarbageCallback>())
    }
}

impl allocator_1e5e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SamplingHeapProfileNode {
        if __n > allocator_traits_f3a8::max_size_a6c9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ab9e(__n, align_of::<unique_ptr_SamplingHeapProfileNode>())
    }
}

impl allocator_9153 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SamplingHeapProfileSample {
        if __n > allocator_traits_2a7e::max_size_58e2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b11a(__n, align_of::<unique_ptr_SamplingHeapProfileSample>())
    }
}

impl allocator_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CoverageRange {
        if __n > allocator_traits_fcfb::max_size_4bca(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CoverageRange(__n, align_of::<unique_ptr_CoverageRange>())
    }
}

impl allocator_unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_FunctionCoverage {
        if __n > allocator_traits_0a3e::max_size_58d6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_FunctionCoverage(__n, align_of::<unique_ptr_FunctionCoverage>())
    }
}

impl allocator_unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_PositionTickInfo {
        if __n > allocator_traits_ecef::max_size_119d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_PositionTickInfo(__n, align_of::<unique_ptr_PositionTickInfo>())
    }
}

impl allocator_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ProfileNode {
        if __n > allocator_traits_allocator_unique_ptr_ProfileNode::max_size_063f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ProfileNode(__n, align_of::<unique_ptr_ProfileNode>())
    }
}

impl allocator_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ScriptCoverage {
        if __n > allocator_traits_df6a::max_size_7494(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ScriptCoverage(__n, align_of::<unique_ptr_ScriptCoverage>())
    }
}

impl allocator_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CallArgument {
        if __n > allocator_traits_f70e::max_size_62a4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CallArgument(__n, align_of::<unique_ptr_CallArgument>())
    }
}

impl __Cr_allocator_unique_ptr_CallFrame_f9716 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_CallFrame_2b440 {
        if __n
            > __Cr_allocator_traits_allocator_unique_ptr_CallFrame_9f275::max_size_allocator_unique_ptr_CallFrame_0(
                *this,
            )
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_CallFrame___element_count_usize_35_74951(
            __n,
            align_of::<__Cr_unique_ptr_CallFrame_2b440>(),
        )
    }
}

impl allocator_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_EntryPreview {
        if __n > allocator_traits_5d1d::max_size_f31d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_EntryPreview(__n, align_of::<unique_ptr_EntryPreview>())
    }
}

impl allocator_c117 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_InternalPropertyDescriptor {
        if __n > allocator_traits_9904::max_size_2418(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cb7e(__n, align_of::<unique_ptr_InternalPropertyDescriptor>())
    }
}

impl allocator_f636 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_PrivatePropertyDescriptor {
        if __n > allocator_traits_972c::max_size_7576(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_329d(__n, align_of::<unique_ptr_PrivatePropertyDescriptor>())
    }
}

impl allocator_unique_ptr_PropertyDescriptor {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_PropertyDescriptor_dfb65 {
        if __n > allocator_traits_1b02::max_size_1b26(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_PropertyDescriptor(__n, align_of::<__Cr_unique_ptr_PropertyDescriptor_dfb65>())
    }
}

impl allocator_unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_PropertyPreview {
        if __n > allocator_traits_8c08::max_size_f4b2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_PropertyPreview(__n, align_of::<unique_ptr_PropertyPreview>())
    }
}

impl allocator_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_RemoteObject_46b3c {
        if __n > allocator_traits_7b07::max_size_7a36(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_RemoteObject(__n, align_of::<__Cr_unique_ptr_RemoteObject_46b3c>())
    }
}

impl __Cr_allocator_unique_ptr_Domain_955a0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_Domain_c2cac {
        if __n > __Cr_allocator_traits_allocator_unique_ptr_Domain_b1431::max_size_allocator_unique_ptr_Domain_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_79449(
            __n,
            align_of::<__Cr_unique_ptr_Domain_c2cac>(),
        )
    }
}

impl __Cr_allocator_unique_ptr_Domain_d0fea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_unique_ptr_Domain_886c1 {
        if __n > __Cr_allocator_traits_allocator_unique_ptr_Domain_d413a::max_size_allocator_unique_ptr_Domain_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_unique_ptr_Domain___element_count_usize_35_57c55(
            __n,
            align_of::<__Cr_unique_ptr_Domain_886c1>(),
        )
    }
}

impl allocator_unique_ptr_Value {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Value {
        if __n > allocator_traits_allocator_unique_ptr_Value::max_size_allocator_unique_ptr_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Value(__n, align_of::<unique_ptr_Value>())
    }
}

impl allocator_5d48 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unordered_map_9342 {
        if __n > allocator_traits_07ac::max_size_b8d2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dc44(__n, align_of::<unordered_map_9342>())
    }
}

impl allocator_d52f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_HistogramUpdate_4b84 {
        if __n > allocator_traits_9e15::max_size_ba55(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aaef(__n, align_of::<variant_HistogramUpdate_4b84>())
    }
}

impl allocator_vector_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_u8 {
        if __n > allocator_traits_allocator_vector_u8::max_size_allocator_vector_u8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_u8(__n, align_of::<vector_u8>())
    }
}

impl allocator_vector_u16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_vector_u16_afb8d {
        if __n > allocator_traits_allocator_vector_u16::max_size_allocator_vector_u16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_u16(__n, align_of::<__Cr_vector_u16_afb8d>())
    }
}

impl allocator_vector_Part {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_Part {
        if __n > allocator_traits_allocator_vector_Part::max_size_allocator_vector_Part_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Part(__n, align_of::<vector_Part>())
    }
}

impl allocator_vector_Node_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_vector_Node_ptr_6063a {
        if __n > allocator_traits_allocator_vector_Node_ptr::max_size_allocator_vector_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Node_ptr(__n, align_of::<__Cr_vector_Node_ptr_6063a>())
    }
}

impl allocator_vector_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut vector_DeserializationUnit {
        if __n > allocator_traits_658b::max_size_7647(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_DeserializationUnit_ptr(__n, align_of::<*mut vector_DeserializationUnit>())
    }
}

impl allocator_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_DeserializationUnit {
        if __n > allocator_traits_a53d::max_size_79e8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_DeserializationUnit(__n, align_of::<vector_DeserializationUnit>())
    }
}

impl allocator_vector_ValueType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_ValueType {
        if __n > allocator_traits_allocator_vector_ValueType::max_size_allocator_vector_ValueType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_ValueType(__n, align_of::<vector_ValueType>())
    }
}

impl allocator_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut weak_ptr_NativeModule {
        if __n > allocator_traits_allocator_weak_ptr_NativeModule::max_size_ff98(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_weak_ptr_NativeModule(__n, align_of::<weak_ptr_NativeModule>())
    }
}

impl allocator_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u8 {
        if __n > allocator_traits_allocator_u8::max_size_allocator_u8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_u8(__n, align_of::<u8>())
    }
}

impl allocator_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u32 {
        if __n > allocator_traits_allocator_u32::max_size_allocator_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_u32(__n, align_of::<u32>())
    }
}

impl allocator_usize_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut usize {
        if __n > allocator_traits_allocator_usize_ptr::max_size_allocator_usize_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_usize_ptr(__n, align_of::<*mut usize>())
    }
}

impl __Cr_allocator_u16_52d2b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u16 {
        if __n > __Cr_allocator_traits_allocator_u16_78224::max_size_allocator_u16_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_u16___element_count_usize_35_9e94e(__n, align_of::<u16>())
    }
}

impl allocator_Allocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AllocationProfile_Allocation {
        if __n > allocator_traits_allocator_Allocation::max_size_allocator_Allocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Allocation(__n, align_of::<AllocationProfile_Allocation>())
    }
}

impl __Cr_allocator_Node_ptr_1afdd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut AllocationProfile_Node {
        if __n > __Cr_allocator_traits_allocator_Node_ptr_39c0b::max_size_allocator_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_b96f5(__n, align_of::<*mut AllocationProfile_Node>())
    }
}

impl allocator_Node {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AllocationProfile_Node {
        if __n > allocator_traits_allocator_Node::max_size_allocator_Node_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Node(__n, align_of::<AllocationProfile_Node>())
    }
}

impl allocator_Sample {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AllocationProfile_Sample {
        if __n > allocator_traits_allocator_Sample::max_size_allocator_Sample_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Sample(__n, align_of::<AllocationProfile_Sample>())
    }
}

impl allocator_CompiledWasmModule {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CompiledWasmModule {
        if __n > allocator_traits_allocator_CompiledWasmModule::max_size_allocator_CompiledWasmModule_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CompiledWasmModule(__n, align_of::<CompiledWasmModule>())
    }
}

impl allocator_CpuProfileDeoptFrame {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CpuProfileDeoptFrame {
        if __n > allocator_traits_allocator_CpuProfileDeoptFrame::max_size_allocator_CpuProfileDeoptFrame_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CpuProfileDeoptFrame(__n, align_of::<CpuProfileDeoptFrame>())
    }
}

impl allocator_CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CpuProfileDeoptInfo {
        if __n > allocator_traits_allocator_CpuProfileDeoptInfo::max_size_allocator_CpuProfileDeoptInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CpuProfileDeoptInfo(__n, align_of::<CpuProfileDeoptInfo>())
    }
}

impl allocator_LineTick {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CpuProfileNode_LineTick {
        if __n > allocator_traits_allocator_LineTick::max_size_allocator_LineTick_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LineTick(__n, align_of::<CpuProfileNode_LineTick>())
    }
}

impl allocator_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_ArrayBuffer {
        if __n > allocator_traits_allocator_Global_ArrayBuffer::max_size_allocator_Global_ArrayBuffer_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_ArrayBuffer(__n, align_of::<Global_ArrayBuffer>())
    }
}

impl allocator_Global_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_Object {
        if __n > allocator_traits_allocator_Global_Object::max_size_allocator_Global_Object_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_Object(__n, align_of::<Global_Object>())
    }
}

impl allocator_Global_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_String_ {
        if __n > allocator_traits_allocator_Global_String_::max_size_allocator_Global_String__0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_String_(__n, align_of::<Global_String_>())
    }
}

impl allocator_Global_Script {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut v8_Global_Script_12db9 {
        if __n > allocator_traits_allocator_Global_Script::max_size_allocator_Global_Script_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_Script(__n, align_of::<v8_Global_Script_12db9>())
    }
}

impl allocator_HeapStatsUpdate {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapStatsUpdate {
        if __n > allocator_traits_allocator_HeapStatsUpdate::max_size_allocator_HeapStatsUpdate_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapStatsUpdate(__n, align_of::<HeapStatsUpdate>())
    }
}

impl allocator_UseCounterFeature {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Isolate_UseCounterFeature {
        if __n > allocator_traits_allocator_UseCounterFeature::max_size_allocator_UseCounterFeature_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_UseCounterFeature(__n, align_of::<Isolate_UseCounterFeature>())
    }
}

impl allocator_line_info_t {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JitCodeEvent_line_info_t {
        if __n > allocator_traits_allocator_line_info_t::max_size_allocator_line_info_t_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_line_info_t(__n, align_of::<JitCodeEvent_line_info_t>())
    }
}

impl allocator_Local_Value {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Local_Value {
        if __n > allocator_traits_allocator_Local_Value::max_size_allocator_Local_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Local_Value(__n, align_of::<Local_Value>())
    }
}

impl allocator_MemoryRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryRange {
        if __n > allocator_traits_allocator_MemoryRange::max_size_allocator_MemoryRange_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemoryRange(__n, align_of::<MemoryRange>())
    }
}

impl __Cr_allocator_Chunk_3b87f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_96d65::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_58d7a(
            __n,
            align_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>(),
        )
    }
}

impl allocator_StartupData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StartupData {
        if __n > allocator_traits_allocator_StartupData::max_size_allocator_StartupData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StartupData(__n, align_of::<StartupData>())
    }
}

impl allocator_AddressRegion {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AddressRegion {
        if __n > allocator_traits_allocator_AddressRegion::max_size_allocator_AddressRegion_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AddressRegion(__n, align_of::<AddressRegion>())
    }
}

impl allocator_f53f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DiscriminatedUnion_f0d8 {
        if __n > allocator_traits_996a::max_size_4dec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dcf9(__n, align_of::<DiscriminatedUnion_f0d8>())
    }
}

impl allocator_SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SmallVector_OpIndex_2 {
        if __n > allocator_traits_allocator_SmallVector_OpIndex_2::max_size_922b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SmallVector_OpIndex_2(__n, align_of::<SmallVector_OpIndex_2>())
    }
}

impl allocator_JSDispatchHandle {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JSDispatchHandle {
        if __n > allocator_traits_allocator_JSDispatchHandle::max_size_allocator_JSDispatchHandle_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JSDispatchHandle(__n, align_of::<JSDispatchHandle>())
    }
}

impl allocator_UniqueArray_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut UniqueArray_i8 {
        if __n > allocator_traits_allocator_UniqueArray_i8::max_size_allocator_UniqueArray_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_UniqueArray_i8(__n, align_of::<UniqueArray_i8>())
    }
}

impl allocator_Vector_const_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Vector_const_i8 {
        if __n > allocator_traits_allocator_Vector_const_i8::max_size_allocator_Vector_const_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Vector_const_i8(__n, align_of::<Vector_const_i8>())
    }
}

impl allocator_Vector_const_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Vector_const_u8 {
        if __n > allocator_traits_allocator_Vector_const_u8::max_size_allocator_Vector_const_u8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Vector_const_u8(__n, align_of::<Vector_const_u8>())
    }
}

impl __Cr_allocator_BreakLocation_33438 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BreakLocation {
        if __n > __Cr_allocator_traits_allocator_BreakLocation_667f8::max_size_allocator_BreakLocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_7423d(__n, align_of::<BreakLocation>())
    }
}

impl allocator_DebugSymbols {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmScript_DebugSymbols {
        if __n > allocator_traits_allocator_DebugSymbols::max_size_allocator_DebugSymbols_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DebugSymbols(__n, align_of::<WasmScript_DebugSymbols>())
    }
}

impl allocator_ParallelItem_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ParallelItem {
        if __n > allocator_traits_allocator_ParallelItem_ptr::max_size_allocator_ParallelItem_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ParallelItem_ptr(__n, align_of::<*mut ParallelItem>())
    }
}

impl allocator_Part {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Part {
        if __n > allocator_traits_allocator_Part::max_size_allocator_Part_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Part(__n, align_of::<Part>())
    }
}

impl allocator_PatternData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PatternData {
        if __n > allocator_traits_allocator_PatternData::max_size_allocator_PatternData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PatternData(__n, align_of::<PatternData>())
    }
}

impl allocator_PatternItem {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PatternItem {
        if __n > allocator_traits_allocator_PatternItem::max_size_allocator_PatternItem_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PatternItem(__n, align_of::<PatternItem>())
    }
}

impl allocator_PatternMap {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PatternMap {
        if __n > allocator_traits_allocator_PatternMap::max_size_allocator_PatternMap_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PatternMap(__n, align_of::<PatternMap>())
    }
}

impl allocator_SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SharedFunctionInfoAndCount {
        if __n > allocator_traits_c7ff::max_size_09b1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SharedFunctionInfoAndCount(__n, align_of::<SharedFunctionInfoAndCount>())
    }
}

impl allocator_AllocationObserverCounter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AllocationCounter_AllocationObserverCounter {
        if __n > allocator_traits_95a7::max_size_a053(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AllocationObserverCounter(__n, align_of::<AllocationCounter_AllocationObserverCounter>())
    }
}

impl allocator_AllocationTraceNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut AllocationTraceNode {
        if __n > allocator_traits_b07f::max_size_cde6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AllocationTraceNode_ptr(__n, align_of::<*mut AllocationTraceNode>())
    }
}

impl allocator_FunctionInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut AllocationTracker_FunctionInfo {
        if __n > allocator_traits_allocator_FunctionInfo_ptr::max_size_allocator_FunctionInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FunctionInfo_ptr(__n, align_of::<*mut AllocationTracker_FunctionInfo>())
    }
}

impl allocator_NewCompiledDataForCachedSfi {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
        if __n > allocator_traits_755b::max_size_7694(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NewCompiledDataForCachedSfi(
            __n,
            align_of::<BackgroundMergeTask_NewCompiledDataForCachedSfi>(),
        )
    }
}

impl __Cr_allocator_BreakLocation_c2df6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut crate::src::debug::debug::BreakLocation {
        if __n > __Cr_allocator_traits_allocator_BreakLocation_10015::max_size_allocator_BreakLocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_BreakLocation___element_count_usize_35_4a49c(
            __n,
            align_of::<crate::src::debug::debug::BreakLocation>(),
        )
    }
}

impl allocator_Builtin {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Builtin {
        if __n > allocator_traits_allocator_Builtin::max_size_allocator_Builtin_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Builtin(__n, align_of::<Builtin>())
    }
}

impl allocator_BuiltinDensitySlot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        if __n > allocator_traits_allocator_BuiltinDensitySlot::max_size_allocator_BuiltinDensitySlot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BuiltinDensitySlot(__n, align_of::<BuiltinsSorter_BuiltinDensitySlot>())
    }
}

impl __Cr_allocator_Chunk_8f89b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ChunkedStream_u8_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_d3b97::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_f5a49(__n, align_of::<ChunkedStream_u8_Chunk>())
    }
}

impl __Cr_allocator_Chunk_35e99 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ChunkedStream_u16_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_a11ac::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_9c471(__n, align_of::<ChunkedStream_u16_Chunk>())
    }
}

impl allocator_Cluster_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Cluster {
        if __n > allocator_traits_allocator_Cluster_ptr::max_size_allocator_Cluster_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Cluster_ptr(__n, align_of::<*mut Cluster>())
    }
}

impl allocator_CodeCommentEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CodeCommentEntry {
        if __n > allocator_traits_allocator_CodeCommentEntry::max_size_allocator_CodeCommentEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CodeCommentEntry(__n, align_of::<CodeCommentEntry>())
    }
}

impl allocator_CodeEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut CodeEntry {
        if __n > allocator_traits_allocator_CodeEntry_ptr::max_size_allocator_CodeEntry_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CodeEntry_ptr(__n, align_of::<*mut CodeEntry>())
    }
}

impl allocator_CodeEntryAndPosition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CodeEntryAndPosition {
        if __n > allocator_traits_allocator_CodeEntryAndPosition::max_size_allocator_CodeEntryAndPosition_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CodeEntryAndPosition(__n, align_of::<CodeEntryAndPosition>())
    }
}

impl allocator_ReplacementPart {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CompiledReplacement_ReplacementPart {
        if __n > allocator_traits_allocator_ReplacementPart::max_size_allocator_ReplacementPart_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ReplacementPart(__n, align_of::<CompiledReplacement_ReplacementPart>())
    }
}

impl allocator_ContextWorklistPair {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ContextWorklistPair {
        if __n > allocator_traits_allocator_ContextWorklistPair::max_size_allocator_ContextWorklistPair_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ContextWorklistPair(__n, align_of::<ContextWorklistPair>())
    }
}

impl allocator_ContinuationRecord {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ContinuationRecord {
        if __n > allocator_traits_allocator_ContinuationRecord::max_size_allocator_ContinuationRecord_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ContinuationRecord(__n, align_of::<ContinuationRecord>())
    }
}

impl allocator_CoverageBlock {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CoverageBlock {
        if __n > allocator_traits_allocator_CoverageBlock::max_size_allocator_CoverageBlock_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CoverageBlock(__n, align_of::<CoverageBlock>())
    }
}

impl allocator_CoverageFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CoverageFunction {
        if __n > allocator_traits_allocator_CoverageFunction::max_size_allocator_CoverageFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CoverageFunction(__n, align_of::<CoverageFunction>())
    }
}

impl allocator_CoverageScript {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CoverageScript {
        if __n > allocator_traits_allocator_CoverageScript::max_size_allocator_CoverageScript_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CoverageScript(__n, align_of::<CoverageScript>())
    }
}

impl allocator_SampleInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut CpuProfile_SampleInfo {
        if __n > allocator_traits_allocator_SampleInfo_ptr::max_size_allocator_SampleInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SampleInfo_ptr(__n, align_of::<*mut CpuProfile_SampleInfo>())
    }
}

impl allocator_SampleInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CpuProfile_SampleInfo {
        if __n > allocator_traits_allocator_SampleInfo::max_size_allocator_SampleInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SampleInfo(__n, align_of::<CpuProfile_SampleInfo>())
    }
}

impl allocator_ContextChainElement {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
        if __n > allocator_traits_allocator_ContextChainElement::max_size_allocator_ContextChainElement_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ContextChainElement(__n, align_of::<DebugEvaluate_ContextBuilder_ContextChainElement>())
    }
}

impl allocator_DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DeferredFinalizationJobData {
        if __n > allocator_traits_b77f::max_size_359b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DeferredFinalizationJobData(__n, align_of::<DeferredFinalizationJobData>())
    }
}

impl allocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DeoptimizationLiteral {
        if __n > allocator_traits_allocator_DeoptimizationLiteral::max_size_b2ac(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DeoptimizationLiteral(__n, align_of::<DeoptimizationLiteral>())
    }
}

impl allocator_ValueToMaterialize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Deoptimizer_ValueToMaterialize {
        if __n > allocator_traits_allocator_ValueToMaterialize::max_size_allocator_ValueToMaterialize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ValueToMaterialize(__n, align_of::<Deoptimizer_ValueToMaterialize>())
    }
}

impl __Cr_allocator_UnresolvedForwardRef_700a2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Deserializer_Isolate_UnresolvedForwardRef {
        if __n
            > __Cr_allocator_traits_allocator_UnresolvedForwardRef_9199d::max_size_allocator_UnresolvedForwardRef_0(
                *this,
            )
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_d9d35(
            __n,
            align_of::<Deserializer_Isolate_UnresolvedForwardRef>(),
        )
    }
}

impl __Cr_allocator_UnresolvedForwardRef_e51f5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Deserializer_LocalIsolate_UnresolvedForwardRef {
        if __n
            > __Cr_allocator_traits_allocator_UnresolvedForwardRef_1b332::max_size_allocator_UnresolvedForwardRef_0(
                *this,
            )
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_UnresolvedForwardRef___element_count_usize_35_66a27(
            __n,
            align_of::<Deserializer_LocalIsolate_UnresolvedForwardRef>(),
        )
    }
}

impl allocator_20af {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_AccessorInfo {
        if __n > allocator_traits_1f35::max_size_5db4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b89c(__n, align_of::<DirectHandleUnchecked_AccessorInfo>())
    }
}

impl allocator_9d6e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_AccessorPair {
        if __n > allocator_traits_9442::max_size_d9e5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_95e4(__n, align_of::<DirectHandleUnchecked_AccessorPair>())
    }
}

impl allocator_DirectHandleUnchecked_BigInt {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_BigInt {
        if __n > allocator_traits_b9f4::max_size_6b1a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_BigInt(__n, align_of::<DirectHandleUnchecked_BigInt>())
    }
}

impl allocator_788d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_ExposedTrustedObject {
        if __n > allocator_traits_9597::max_size_aebc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_af39(__n, align_of::<DirectHandleUnchecked_ExposedTrustedObject>())
    }
}

impl allocator_92dc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_FeedbackCell {
        if __n > allocator_traits_71cb::max_size_7b4e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef0d(__n, align_of::<DirectHandleUnchecked_FeedbackCell>())
    }
}

impl allocator_2eef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_FeedbackVector {
        if __n > allocator_traits_efeb::max_size_75a2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a704(__n, align_of::<DirectHandleUnchecked_FeedbackVector>())
    }
}

impl allocator_0d07 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_FunctionTemplateInfo {
        if __n > allocator_traits_e95c::max_size_cd19(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_59f9(__n, align_of::<DirectHandleUnchecked_FunctionTemplateInfo>())
    }
}

impl allocator_DirectHandleUnchecked_HeapObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_HeapObject {
        if __n > allocator_traits_7e53::max_size_99c4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_HeapObject(__n, align_of::<DirectHandleUnchecked_HeapObject>())
    }
}

impl allocator_7b3a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_InstructionStream {
        if __n > allocator_traits_c7a4::max_size_bf95(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c301(__n, align_of::<DirectHandleUnchecked_InstructionStream>())
    }
}

impl allocator_0743 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_InterceptorInfo {
        if __n > allocator_traits_516f::max_size_a31c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6467(__n, align_of::<DirectHandleUnchecked_InterceptorInfo>())
    }
}

impl allocator_f3a6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_InternalizedString {
        if __n > allocator_traits_f880::max_size_2210(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5808(__n, align_of::<DirectHandleUnchecked_InternalizedString>())
    }
}

impl allocator_9194 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSGeneratorObject {
        if __n > allocator_traits_4127::max_size_1bd3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dc5d(__n, align_of::<DirectHandleUnchecked_JSGeneratorObject>())
    }
}

impl allocator_69af {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSMessageObject {
        if __n > allocator_traits_3a95::max_size_53ea(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1986(__n, align_of::<DirectHandleUnchecked_JSMessageObject>())
    }
}

impl allocator_DirectHandleUnchecked_JSPromise {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSPromise {
        if __n > allocator_traits_a3a6::max_size_e679(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_JSPromise(__n, align_of::<DirectHandleUnchecked_JSPromise>())
    }
}

impl allocator_DirectHandleUnchecked_JSReceiver {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSReceiver {
        if __n > allocator_traits_1de4::max_size_510d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_JSReceiver(__n, align_of::<DirectHandleUnchecked_JSReceiver>())
    }
}

impl allocator_DirectHandleUnchecked_Map {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_Map {
        if __n > allocator_traits_c712::max_size_d4e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_Map(__n, align_of::<DirectHandleUnchecked_Map>())
    }
}

impl allocator_DirectHandleUnchecked_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_Object {
        if __n > allocator_traits_86eb::max_size_a4e9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_Object(__n, align_of::<DirectHandleUnchecked_Object>())
    }
}

impl allocator_DirectHandleUnchecked_Script {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_Script {
        if __n > allocator_traits_4d59::max_size_8ac2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_Script(__n, align_of::<DirectHandleUnchecked_Script>())
    }
}

impl allocator_146d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_SourceTextModule {
        if __n > allocator_traits_e5ed::max_size_a565(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8538(__n, align_of::<DirectHandleUnchecked_SourceTextModule>())
    }
}

impl allocator_DirectHandleUnchecked_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_String_ {
        if __n > allocator_traits_c793::max_size_698a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_String_(__n, align_of::<DirectHandleUnchecked_String_>())
    }
}

impl allocator_DirectHandleUnchecked_JSAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSAny {
        if __n > allocator_traits_bf36::max_size_e25f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_JSAny(__n, align_of::<DirectHandleUnchecked_JSAny>())
    }
}

impl allocator_33a1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_WasmModuleObject {
        if __n > allocator_traits_c90a::max_size_232c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_10a5(__n, align_of::<DirectHandleUnchecked_WasmModuleObject>())
    }
}

impl allocator_e3ab {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_WasmTagObject {
        if __n > allocator_traits_a657::max_size_63a6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d782(__n, align_of::<DirectHandleUnchecked_WasmTagObject>())
    }
}

impl allocator_ElementsKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ElementsKind {
        if __n > allocator_traits_allocator_ElementsKind::max_size_allocator_ElementsKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ElementsKind(__n, align_of::<ElementsKind>())
    }
}

impl allocator_BuiltinLookupEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EmbeddedData_BuiltinLookupEntry {
        if __n > allocator_traits_allocator_BuiltinLookupEntry::max_size_allocator_BuiltinLookupEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BuiltinLookupEntry(__n, align_of::<EmbeddedData_BuiltinLookupEntry>())
    }
}

impl allocator_LayoutDescription {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EmbeddedData_LayoutDescription {
        if __n > allocator_traits_allocator_LayoutDescription::max_size_allocator_LayoutDescription_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LayoutDescription(__n, align_of::<EmbeddedData_LayoutDescription>())
    }
}

impl __Cr_allocator_Edge_78ffc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EmbedderGraphImpl_Edge {
        if __n > __Cr_allocator_traits_allocator_Edge_6b67f::max_size_allocator_Edge_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Edge___element_count_usize_35_a0bf0(__n, align_of::<EmbedderGraphImpl_Edge>())
    }
}

impl allocator_EntrySourceLocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EntrySourceLocation {
        if __n > allocator_traits_allocator_EntrySourceLocation::max_size_allocator_EntrySourceLocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EntrySourceLocation(__n, align_of::<EntrySourceLocation>())
    }
}

impl allocator_ExternalPointerSlot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExternalPointerSlot {
        if __n > allocator_traits_allocator_ExternalPointerSlot::max_size_allocator_ExternalPointerSlot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExternalPointerSlot(__n, align_of::<ExternalPointerSlot>())
    }
}

impl allocator_49c8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FinalizeUnoptimizedCompilationData {
        if __n > allocator_traits_34d0::max_size_2e85(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e2b7(__n, align_of::<FinalizeUnoptimizedCompilationData>())
    }
}

impl allocator_Flag_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Flag {
        if __n > allocator_traits_allocator_Flag_ptr::max_size_allocator_Flag_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Flag_ptr(__n, align_of::<*mut Flag>())
    }
}

impl allocator_Flag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Flag {
        if __n > allocator_traits_allocator_Flag::max_size_allocator_Flag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Flag(__n, align_of::<Flag>())
    }
}

impl allocator_FrameSummary {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FrameSummary {
        if __n > allocator_traits_allocator_FrameSummary::max_size_allocator_FrameSummary_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FrameSummary(__n, align_of::<FrameSummary>())
    }
}

impl allocator_Name {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FuncNameInferrer_Name {
        if __n > allocator_traits_allocator_Name::max_size_allocator_Name_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Name(__n, align_of::<FuncNameInferrer_Name>())
    }
}

impl allocator_FunctionLiteral_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut FunctionLiteral {
        if __n > allocator_traits_allocator_FunctionLiteral_ptr::max_size_allocator_FunctionLiteral_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FunctionLiteral_ptr(__n, align_of::<*mut FunctionLiteral>())
    }
}

impl __Cr_allocator_CallbackData_b32e3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GCCallbacks_CallbackData {
        if __n > __Cr_allocator_traits_allocator_CallbackData_7ad5d::max_size_allocator_CallbackData_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_CallbackData___element_count_usize_35_c8ae0(__n, align_of::<GCCallbacks_CallbackData>())
    }
}

impl __Cr_allocator_CallbackData_92c6a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GCCallbacksInSafepoint_CallbackData {
        if __n > __Cr_allocator_traits_allocator_CallbackData_3384d::max_size_allocator_CallbackData_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_CallbackData___element_count_usize_35_382f4(
            __n,
            align_of::<GCCallbacksInSafepoint_CallbackData>(),
        )
    }
}

impl allocator_GCRootsProvider_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut GCRootsProvider {
        if __n > allocator_traits_allocator_GCRootsProvider_ptr::max_size_allocator_GCRootsProvider_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GCRootsProvider_ptr(__n, align_of::<*mut GCRootsProvider>())
    }
}

impl __Cr_allocator_Node_ptr_b265c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut GlobalHandles_Node {
        if __n > __Cr_allocator_traits_allocator_Node_ptr_08781::max_size_allocator_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_c9b4f(__n, align_of::<*mut GlobalHandles_Node>())
    }
}

impl allocator_PendingPhantomCallback {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GlobalHandles_PendingPhantomCallback {
        if __n > allocator_traits_allocator_PendingPhantomCallback::max_size_7695(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PendingPhantomCallback(__n, align_of::<GlobalHandles_PendingPhantomCallback>())
    }
}

impl allocator_Handle_BytecodeArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_BytecodeArray {
        if __n > allocator_traits_allocator_Handle_BytecodeArray::max_size_allocator_Handle_BytecodeArray_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_BytecodeArray(__n, align_of::<Handle_BytecodeArray>())
    }
}

impl allocator_Handle_Code {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_Code {
        if __n > allocator_traits_allocator_Handle_Code::max_size_allocator_Handle_Code_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_Code(__n, align_of::<Handle_Code>())
    }
}

impl allocator_Handle_HeapObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_HeapObject {
        if __n > allocator_traits_allocator_Handle_HeapObject::max_size_allocator_Handle_HeapObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_HeapObject(__n, align_of::<Handle_HeapObject>())
    }
}

impl allocator_Handle_JSFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_JSFunction {
        if __n > allocator_traits_allocator_Handle_JSFunction::max_size_allocator_Handle_JSFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_JSFunction(__n, align_of::<Handle_JSFunction>())
    }
}

impl allocator_Handle_JSObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_JSObject {
        if __n > allocator_traits_allocator_Handle_JSObject::max_size_allocator_Handle_JSObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_JSObject(__n, align_of::<Handle_JSObject>())
    }
}

impl allocator_Handle_JSTypedArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_JSTypedArray {
        if __n > allocator_traits_allocator_Handle_JSTypedArray::max_size_allocator_Handle_JSTypedArray_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_JSTypedArray(__n, align_of::<Handle_JSTypedArray>())
    }
}

impl allocator_Handle_Map {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_Map {
        if __n > allocator_traits_allocator_Handle_Map::max_size_allocator_Handle_Map_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_Map(__n, align_of::<Handle_Map>())
    }
}

impl allocator_Handle_NativeContext {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_NativeContext {
        if __n > allocator_traits_allocator_Handle_NativeContext::max_size_allocator_Handle_NativeContext_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_NativeContext(__n, align_of::<Handle_NativeContext>())
    }
}

impl allocator_Handle_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_Object {
        if __n > allocator_traits_allocator_Handle_Object::max_size_allocator_Handle_Object_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_Object(__n, align_of::<Handle_Object>())
    }
}

impl allocator_Handle_PrototypeInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_PrototypeInfo {
        if __n > allocator_traits_allocator_Handle_PrototypeInfo::max_size_allocator_Handle_PrototypeInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_PrototypeInfo(__n, align_of::<Handle_PrototypeInfo>())
    }
}

impl allocator_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_ScopeInfo {
        if __n > allocator_traits_allocator_Handle_ScopeInfo::max_size_allocator_Handle_ScopeInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_ScopeInfo(__n, align_of::<Handle_ScopeInfo>())
    }
}

impl allocator_Handle_Script {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_Script {
        if __n > allocator_traits_allocator_Handle_Script::max_size_allocator_Handle_Script_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_Script(__n, align_of::<Handle_Script>())
    }
}

impl allocator_Handle_SharedFunctionInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_SharedFunctionInfo {
        if __n > allocator_traits_753a::max_size_9034(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_SharedFunctionInfo(__n, align_of::<Handle_SharedFunctionInfo>())
    }
}

impl allocator_b6a8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_3ca6 {
        if __n > allocator_traits_4a17::max_size_2b40(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a0da(__n, align_of::<Handle_3ca6>())
    }
}

impl allocator_HeapEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut HeapEntry {
        if __n > allocator_traits_allocator_HeapEntry_ptr::max_size_allocator_HeapEntry_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapEntry_ptr(__n, align_of::<*mut HeapEntry>())
    }
}

impl allocator_HeapEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapEntry {
        if __n > allocator_traits_allocator_HeapEntry::max_size_allocator_HeapEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapEntry(__n, align_of::<HeapEntry>())
    }
}

impl allocator_HeapGraphEdge_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut HeapGraphEdge {
        if __n > allocator_traits_allocator_HeapGraphEdge_ptr::max_size_allocator_HeapGraphEdge_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapGraphEdge_ptr(__n, align_of::<*mut HeapGraphEdge>())
    }
}

impl allocator_HeapGraphEdge {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapGraphEdge {
        if __n > allocator_traits_allocator_HeapGraphEdge::max_size_allocator_HeapGraphEdge_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapGraphEdge(__n, align_of::<HeapGraphEdge>())
    }
}

impl allocator_HeapObjectAllocationTracker_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut HeapObjectAllocationTracker {
        if __n > allocator_traits_3221::max_size_298d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapObjectAllocationTracker_ptr(__n, align_of::<*mut HeapObjectAllocationTracker>())
    }
}

impl allocator_HeapObjectReferenceType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapObjectReferenceType {
        if __n > allocator_traits_f24a::max_size_e1e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapObjectReferenceType(__n, align_of::<HeapObjectReferenceType>())
    }
}

impl allocator_EntryInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapObjectsMap_EntryInfo {
        if __n > allocator_traits_allocator_EntryInfo::max_size_allocator_EntryInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EntryInfo(__n, align_of::<HeapObjectsMap_EntryInfo>())
    }
}

impl allocator_TimeInterval {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HeapObjectsMap_TimeInterval {
        if __n > allocator_traits_allocator_TimeInterval::max_size_allocator_TimeInterval_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TimeInterval(__n, align_of::<HeapObjectsMap_TimeInterval>())
    }
}

impl allocator_ICInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ICInfo {
        if __n > allocator_traits_allocator_ICInfo::max_size_allocator_ICInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ICInfo(__n, align_of::<ICInfo>())
    }
}

impl allocator_IsCompiledScope {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut IsCompiledScope {
        if __n > allocator_traits_allocator_IsCompiledScope::max_size_allocator_IsCompiledScope_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_IsCompiledScope(__n, align_of::<IsCompiledScope>())
    }
}

impl allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Isolate {
        if __n > allocator_traits_allocator_Isolate_ptr::max_size_allocator_Isolate_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Isolate_ptr(__n, align_of::<*mut Isolate>())
    }
}

impl __Cr_allocator_JsonContinuation_113fc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonParser_u8_JsonContinuation {
        if __n > __Cr_allocator_traits_allocator_JsonContinuation_29ba2::max_size_allocator_JsonContinuation_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_23289(
            __n,
            align_of::<JsonParser_u8_JsonContinuation>(),
        )
    }
}

impl __Cr_allocator_JsonContinuation_82d90 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonParser_u16_JsonContinuation {
        if __n > __Cr_allocator_traits_allocator_JsonContinuation_050f1::max_size_allocator_JsonContinuation_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_JsonContinuation___element_count_usize_35_9ff1e(
            __n,
            align_of::<JsonParser_u16_JsonContinuation>(),
        )
    }
}

impl allocator_JsonProperty {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonProperty {
        if __n > allocator_traits_allocator_JsonProperty::max_size_allocator_JsonProperty_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JsonProperty(__n, align_of::<JsonProperty>())
    }
}

impl allocator_JumpInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JumpOptimizationInfo_JumpInfo {
        if __n > allocator_traits_allocator_JumpInfo::max_size_allocator_JumpInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JumpInfo(__n, align_of::<JumpOptimizationInfo_JumpInfo>())
    }
}

impl allocator_JumpTableInfoEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JumpTableInfoEntry {
        if __n > allocator_traits_allocator_JumpTableInfoEntry::max_size_allocator_JumpTableInfoEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JumpTableInfoEntry(__n, align_of::<JumpTableInfoEntry>())
    }
}

impl allocator_Label_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Label {
        if __n > allocator_traits_allocator_Label_ptr::max_size_allocator_Label_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Label_ptr(__n, align_of::<*mut Label>())
    }
}

impl allocator_LargePage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut LargePage {
        if __n > allocator_traits_allocator_LargePage_ptr::max_size_allocator_LargePage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LargePage_ptr(__n, align_of::<*mut LargePage>())
    }
}

impl allocator_Job_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut LazyCompileDispatcher_Job {
        if __n > allocator_traits_allocator_Job_ptr::max_size_allocator_Job_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Job_ptr(__n, align_of::<*mut LazyCompileDispatcher_Job>())
    }
}

impl allocator_LocalHeap_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut LocalHeap {
        if __n > allocator_traits_allocator_LocalHeap_ptr::max_size_allocator_LocalHeap_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalHeap_ptr(__n, align_of::<*mut LocalHeap>())
    }
}

impl allocator_LocalUnchecked_Array {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Array {
        if __n > allocator_traits_allocator_LocalUnchecked_Array::max_size_allocator_LocalUnchecked_Array_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Array(__n, align_of::<LocalUnchecked_Array>())
    }
}

impl allocator_LocalUnchecked_Context {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Context {
        if __n > allocator_traits_allocator_LocalUnchecked_Context::max_size_86bd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Context(__n, align_of::<LocalUnchecked_Context>())
    }
}

impl allocator_LocalUnchecked_Message {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Message {
        if __n > allocator_traits_allocator_LocalUnchecked_Message::max_size_6661(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Message(__n, align_of::<LocalUnchecked_Message>())
    }
}

impl allocator_LocalUnchecked_Module {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Module {
        if __n > allocator_traits_allocator_LocalUnchecked_Module::max_size_ca89(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Module(__n, align_of::<LocalUnchecked_Module>())
    }
}

impl allocator_LocalUnchecked_Name {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Name {
        if __n > allocator_traits_allocator_LocalUnchecked_Name::max_size_allocator_LocalUnchecked_Name_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Name(__n, align_of::<LocalUnchecked_Name>())
    }
}

impl allocator_LocalUnchecked_Value {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Value {
        if __n > allocator_traits_allocator_LocalUnchecked_Value::max_size_allocator_LocalUnchecked_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Value(__n, align_of::<LocalUnchecked_Value>())
    }
}

impl allocator_LogEventListener_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut LogEventListener {
        if __n > allocator_traits_allocator_LogEventListener_ptr::max_size_allocator_LogEventListener_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LogEventListener_ptr(__n, align_of::<*mut LogEventListener>())
    }
}

impl allocator_MachineRepresentation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MachineRepresentation {
        if __n > allocator_traits_allocator_MachineRepresentation::max_size_9573(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MachineRepresentation(__n, align_of::<MachineRepresentation>())
    }
}

impl allocator_MachineType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MachineType {
        if __n > allocator_traits_allocator_MachineType::max_size_allocator_MachineType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MachineType(__n, align_of::<MachineType>())
    }
}

impl allocator_PooledVirtualMemory {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryPool_PooledVirtualMemory {
        if __n > allocator_traits_allocator_PooledVirtualMemory::max_size_allocator_PooledVirtualMemory_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PooledVirtualMemory(__n, align_of::<MemoryPool_PooledVirtualMemory>())
    }
}

impl allocator_MigrationObserver_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut MigrationObserver {
        if __n > allocator_traits_allocator_MigrationObserver_ptr::max_size_ae16(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MigrationObserver_ptr(__n, align_of::<*mut MigrationObserver>())
    }
}

impl allocator_MutablePage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut MutablePage {
        if __n > allocator_traits_allocator_MutablePage_ptr::max_size_allocator_MutablePage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MutablePage_ptr(__n, align_of::<*mut MutablePage>())
    }
}

impl __Cr_allocator_NormalPage_ptr_7e188 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut crate::src::heap::normal_page::NormalPage {
        if __n > __Cr_allocator_traits_allocator_NormalPage_ptr_449aa::max_size_allocator_NormalPage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_NormalPage_ptr___element_count_usize_35_df2fb(
            __n,
            align_of::<*mut crate::src::heap::normal_page::NormalPage>(),
        )
    }
}

impl allocator_NumberFormatSpan {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NumberFormatSpan {
        if __n > allocator_traits_allocator_NumberFormatSpan::max_size_allocator_NumberFormatSpan_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NumberFormatSpan(__n, align_of::<NumberFormatSpan>())
    }
}

impl allocator_ObjectData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ObjectStats_ObjectData {
        if __n > allocator_traits_allocator_ObjectData::max_size_allocator_ObjectData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ObjectData(__n, align_of::<ObjectStats_ObjectData>())
    }
}

impl allocator_InlinedFunctionHolder {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OptimizedCompilationInfo_InlinedFunctionHolder {
        if __n > allocator_traits_allocator_InlinedFunctionHolder::max_size_1b72(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InlinedFunctionHolder(__n, align_of::<OptimizedCompilationInfo_InlinedFunctionHolder>())
    }
}

impl __Cr_allocator_Declaration_7de0e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParserBase_Parser_DeclarationParsingResult_Declaration {
        if __n > __Cr_allocator_traits_allocator_Declaration_eb981::max_size_allocator_Declaration_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Declaration___element_count_usize_35_e253b(
            __n,
            align_of::<ParserBase_Parser_DeclarationParsingResult_Declaration>(),
        )
    }
}

impl __Cr_allocator_Declaration_6afc9 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParserBase_PreParser_DeclarationParsingResult_Declaration {
        if __n > __Cr_allocator_traits_allocator_Declaration_f482b::max_size_allocator_Declaration_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Declaration___element_count_usize_35_73ec9(
            __n,
            align_of::<ParserBase_PreParser_DeclarationParsingResult_Declaration>(),
        )
    }
}

impl allocator_PerClientSafepointData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PerClientSafepointData {
        if __n > allocator_traits_allocator_PerClientSafepointData::max_size_0d38(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PerClientSafepointData(__n, align_of::<PerClientSafepointData>())
    }
}

impl allocator_PinnedObjectEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PinnedObjectEntry {
        if __n > allocator_traits_allocator_PinnedObjectEntry::max_size_allocator_PinnedObjectEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PinnedObjectEntry(__n, align_of::<PinnedObjectEntry>())
    }
}

impl allocator_PooledPage {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PooledPage {
        if __n > allocator_traits_allocator_PooledPage::max_size_allocator_PooledPage_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PooledPage(__n, align_of::<PooledPage>())
    }
}

impl allocator_Position {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Position {
        if __n > allocator_traits_allocator_Position::max_size_allocator_Position_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Position(__n, align_of::<Position>())
    }
}

impl allocator_PrivateMember {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PrivateMember {
        if __n > allocator_traits_allocator_PrivateMember::max_size_allocator_PrivateMember_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PrivateMember(__n, align_of::<PrivateMember>())
    }
}

impl allocator_ProfileNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ProfileNode {
        if __n > allocator_traits_allocator_ProfileNode_ptr::max_size_allocator_ProfileNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ProfileNode_ptr(__n, align_of::<*mut ProfileNode>())
    }
}

impl allocator_PropertyDescriptor {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PropertyDescriptor {
        if __n > allocator_traits_allocator_PropertyDescriptor::max_size_allocator_PropertyDescriptor_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PropertyDescriptor(__n, align_of::<PropertyDescriptor>())
    }
}

impl allocator_ExternalPointerRegistryEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
        if __n > allocator_traits_e1a0::max_size_aae9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExternalPointerRegistryEntry(
            __n,
            align_of::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>(),
        )
    }
}

impl allocator_TrustedPointerRegistryEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
        if __n > __Cr_allocator_traits_c8ea_7c8ea::max_size_6eed(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TrustedPointerRegistryEntry(__n, align_of::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>())
    }
}

impl allocator_ReadOnlyPage_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ReadOnlyPage {
        if __n > allocator_traits_allocator_ReadOnlyPage_ptr::max_size_allocator_ReadOnlyPage_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ReadOnlyPage_ptr(__n, align_of::<*mut ReadOnlyPage>())
    }
}

impl allocator_Scope_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Scope {
        if __n > allocator_traits_allocator_Scope_ptr::max_size_allocator_Scope_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Scope_ptr(__n, align_of::<*mut Scope>())
    }
}

impl __Cr_allocator_Segment_396e8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTable_f810_Segment {
        if __n > __Cr_allocator_traits_allocator_Segment_f6e00::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Segment___element_count_usize_35_30c18(__n, align_of::<SegmentedTable_f810_Segment>())
    }
}

impl __Cr_allocator_Segment_030b8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTable_63dc_Segment {
        if __n > __Cr_allocator_traits_allocator_Segment_35dd3::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Segment___element_count_usize_35_300b1(__n, align_of::<SegmentedTable_63dc_Segment>())
    }
}

impl __Cr_allocator_Segment_87a5c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTable_JSDispatchEntry_536870912_Segment {
        if __n > __Cr_allocator_traits_allocator_Segment_4c916::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Segment___element_count_usize_35_0de79(
            __n,
            align_of::<SegmentedTable_JSDispatchEntry_536870912_Segment>(),
        )
    }
}

impl __Cr_allocator_Segment_15938 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTable_6649_Segment {
        if __n > __Cr_allocator_traits_allocator_Segment_c31ef::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Segment___element_count_usize_35_1e8f2(__n, align_of::<SegmentedTable_6649_Segment>())
    }
}

impl allocator_Stream {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
        if __n > allocator_traits_allocator_Stream::max_size_allocator_Stream_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Stream(__n, align_of::<SegmentsIterator_Segment_CompactionResult_Stream>())
    }
}

impl allocator_SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SerializeEmbedderFieldsCallback {
        if __n > allocator_traits_1dd8::max_size_8627(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SerializeEmbedderFieldsCallback(__n, align_of::<SerializeEmbedderFieldsCallback>())
    }
}

impl allocator_BackrefLocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Serializer_BackrefLocation {
        if __n > allocator_traits_allocator_BackrefLocation::max_size_allocator_BackrefLocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BackrefLocation(__n, align_of::<Serializer_BackrefLocation>())
    }
}

impl allocator_SerializableContext {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SnapshotCreatorImpl_SerializableContext {
        if __n > allocator_traits_allocator_SerializableContext::max_size_allocator_SerializableContext_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SerializableContext(__n, align_of::<SnapshotCreatorImpl_SerializableContext>())
    }
}

impl allocator_SnapshotData_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut SnapshotData {
        if __n > allocator_traits_allocator_SnapshotData_ptr::max_size_allocator_SnapshotData_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SnapshotData_ptr(__n, align_of::<*mut SnapshotData>())
    }
}

impl allocator_SourcePositionInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourcePositionInfo {
        if __n > allocator_traits_allocator_SourcePositionInfo::max_size_allocator_SourcePositionInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourcePositionInfo(__n, align_of::<SourcePositionInfo>())
    }
}

impl allocator_SourcePositionTuple {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourcePositionTable_SourcePositionTuple {
        if __n > allocator_traits_allocator_SourcePositionTuple::max_size_allocator_SourcePositionTuple_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourcePositionTuple(__n, align_of::<SourcePositionTable_SourcePositionTuple>())
    }
}

impl allocator_SourceScopeInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourceScopeInfo {
        if __n > allocator_traits_allocator_SourceScopeInfo::max_size_allocator_SourceScopeInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourceScopeInfo(__n, align_of::<SourceScopeInfo>())
    }
}

impl allocator_SourceScopeUse {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourceScopeUse {
        if __n > allocator_traits_allocator_SourceScopeUse::max_size_allocator_SourceScopeUse_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourceScopeUse(__n, align_of::<SourceScopeUse>())
    }
}

impl __Cr_allocator_Block_ptr_d60c0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut StringForwardingTable_Block {
        if __n > __Cr_allocator_traits_allocator_Block_ptr_47507::max_size_allocator_Block_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_d094e(
            __n,
            align_of::<*mut StringForwardingTable_Block>(),
        )
    }
}

impl allocator_ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Sweeper_ConcurrentMajorSweeper {
        if __n > allocator_traits_allocator_ConcurrentMajorSweeper::max_size_9469(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ConcurrentMajorSweeper(__n, align_of::<Sweeper_ConcurrentMajorSweeper>())
    }
}

impl allocator_ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Sweeper_ConcurrentMinorSweeper {
        if __n > allocator_traits_allocator_ConcurrentMinorSweeper::max_size_cc63(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ConcurrentMinorSweeper(__n, align_of::<Sweeper_ConcurrentMinorSweeper>())
    }
}

impl allocator_Tagged_Context {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_Context {
        if __n > allocator_traits_allocator_Tagged_Context::max_size_allocator_Tagged_Context_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_Context(__n, align_of::<Tagged_Context>())
    }
}

impl allocator_Tagged_HeapObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_HeapObject {
        if __n > allocator_traits_allocator_Tagged_HeapObject::max_size_allocator_Tagged_HeapObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_HeapObject(__n, align_of::<Tagged_HeapObject>())
    }
}

impl allocator_Tagged_Map {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_Map {
        if __n > allocator_traits_allocator_Tagged_Map::max_size_allocator_Tagged_Map_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_Map(__n, align_of::<Tagged_Map>())
    }
}

impl allocator_Tagged_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_Object {
        if __n > allocator_traits_allocator_Tagged_Object::max_size_allocator_Tagged_Object_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_Object(__n, align_of::<Tagged_Object>())
    }
}

impl allocator_Tagged_SharedFunctionInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_SharedFunctionInfo {
        if __n > allocator_traits_d78c::max_size_12a6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_SharedFunctionInfo(__n, align_of::<Tagged_SharedFunctionInfo>())
    }
}

impl allocator_Tagged_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_String_ {
        if __n > allocator_traits_allocator_Tagged_String_::max_size_allocator_Tagged_String__0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_String_(__n, align_of::<Tagged_String_>())
    }
}

impl allocator_Tagged_WeakArrayList {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_WeakArrayList {
        if __n > allocator_traits_allocator_Tagged_WeakArrayList::max_size_allocator_Tagged_WeakArrayList_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_WeakArrayList(__n, align_of::<Tagged_WeakArrayList>())
    }
}

impl allocator_TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TaggedImpl_1_usize {
        if __n > allocator_traits_allocator_TaggedImpl_1_usize::max_size_allocator_TaggedImpl_1_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TaggedImpl_1_usize(__n, align_of::<TaggedImpl_1_usize>())
    }
}

impl allocator_TracedNodeBlock_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TracedNodeBlock {
        if __n > allocator_traits_allocator_TracedNodeBlock_ptr::max_size_allocator_TracedNodeBlock_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TracedNodeBlock_ptr(__n, align_of::<*mut TracedNodeBlock>())
    }
}

impl allocator_iterator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TranslatedFrame_iterator {
        if __n > allocator_traits_allocator_iterator::max_size_allocator_iterator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_iterator(__n, align_of::<TranslatedFrame_iterator>())
    }
}

impl allocator_TranslatedFrame {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TranslatedFrame {
        if __n > allocator_traits_allocator_TranslatedFrame::max_size_allocator_TranslatedFrame_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TranslatedFrame(__n, align_of::<TranslatedFrame>())
    }
}

impl allocator_ObjectPosition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TranslatedState_ObjectPosition {
        if __n > allocator_traits_allocator_ObjectPosition::max_size_allocator_ObjectPosition_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ObjectPosition(__n, align_of::<TranslatedState_ObjectPosition>())
    }
}

impl allocator_TranslatedValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TranslatedValue {
        if __n > allocator_traits_allocator_TranslatedValue::max_size_allocator_TranslatedValue_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TranslatedValue(__n, align_of::<TranslatedValue>())
    }
}

impl allocator_TrustedPointerTableEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TrustedPointerTableEntry {
        if __n > allocator_traits_6d92::max_size_729e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TrustedPointerTableEntry_ptr(__n, align_of::<*mut TrustedPointerTableEntry>())
    }
}

impl allocator_TurbofanCompilationJob_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut TurbofanCompilationJob {
        if __n > allocator_traits_8a09::max_size_9072(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TurbofanCompilationJob_ptr_ptr(__n, align_of::<*mut *mut TurbofanCompilationJob>())
    }
}

impl allocator_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TurbofanCompilationJob {
        if __n > allocator_traits_cd8a::max_size_a715(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TurbofanCompilationJob_ptr(__n, align_of::<*mut TurbofanCompilationJob>())
    }
}

impl allocator_TypedSlot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypedSlots_TypedSlot {
        if __n > allocator_traits_allocator_TypedSlot::max_size_allocator_TypedSlot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TypedSlot(__n, align_of::<TypedSlots_TypedSlot>())
    }
}

impl __Cr_allocator_Chunk_1ecb3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Utf8ExternalStreamingStream_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_8fea3::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_cfcf3(
            __n,
            align_of::<Utf8ExternalStreamingStream_Chunk>(),
        )
    }
}

impl __Cr_allocator_Variable_ptr_3c9eb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Variable {
        if __n > __Cr_allocator_traits_allocator_Variable_ptr_d80cb::max_size_allocator_Variable_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_d69fa(__n, align_of::<*mut Variable>())
    }
}

impl allocator_VirtualMemory {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut VirtualMemory {
        if __n > allocator_traits_allocator_VirtualMemory::max_size_allocator_VirtualMemory_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_VirtualMemory(__n, align_of::<VirtualMemory>())
    }
}

impl allocator_MarkingItem {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        if __n > allocator_traits_allocator_MarkingItem::max_size_allocator_MarkingItem_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MarkingItem(__n, align_of::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>())
    }
}

impl allocator_Zone_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Zone {
        if __n > allocator_traits_allocator_Zone_ptr::max_size_allocator_Zone_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Zone_ptr(__n, align_of::<*mut Zone>())
    }
}

impl allocator_BaselineCompilerTask {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BaselineCompilerTask {
        if __n > allocator_traits_allocator_BaselineCompilerTask::max_size_allocator_BaselineCompilerTask_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BaselineCompilerTask(__n, align_of::<BaselineCompilerTask>())
    }
}

impl __Cr_allocator_Value_e8fa6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmIntoJSInlinerImpl_Value {
        if __n > __Cr_allocator_traits_allocator_Value_498e4::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_fc06f(__n, align_of::<WasmIntoJSInlinerImpl_Value>())
    }
}

impl __Cr_allocator_BasicBlock_ptr_573b6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut crate::src::compiler::schedule::BasicBlock {
        if __n > __Cr_allocator_traits_allocator_BasicBlock_ptr_ca15d::max_size_allocator_BasicBlock_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_28a59(
            __n,
            align_of::<*mut crate::src::compiler::schedule::BasicBlock>(),
        )
    }
}

impl allocator_CaseInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CaseInfo {
        if __n > allocator_traits_allocator_CaseInfo::max_size_allocator_CaseInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CaseInfo(__n, align_of::<CaseInfo>())
    }
}

impl allocator_aa64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut CodeAssemblerExceptionHandlerLabel {
        if __n > allocator_traits_8765::max_size_34a5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e4b4(__n, align_of::<*mut CodeAssemblerExceptionHandlerLabel>())
    }
}

impl __Cr_allocator_Edge_0b36a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Edge {
        if __n > __Cr_allocator_traits_allocator_Edge_751f9::max_size_allocator_Edge_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Edge___element_count_usize_35_48146(__n, align_of::<Edge>())
    }
}

impl allocator_InstructionOperand {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstructionOperand {
        if __n > allocator_traits_allocator_InstructionOperand::max_size_allocator_InstructionOperand_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InstructionOperand(__n, align_of::<InstructionOperand>())
    }
}

impl allocator_ScheduleGraphNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        if __n > allocator_traits_allocator_ScheduleGraphNode_ptr::max_size_3025(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ScheduleGraphNode_ptr(__n, align_of::<*mut InstructionScheduler_ScheduleGraphNode>())
    }
}

impl allocator_MapRef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MapRef {
        if __n > allocator_traits_allocator_MapRef::max_size_allocator_MapRef_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MapRef(__n, align_of::<MapRef>())
    }
}

impl allocator_MoveOperands_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut MoveOperands {
        if __n > allocator_traits_allocator_MoveOperands_ptr::max_size_allocator_MoveOperands_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MoveOperands_ptr(__n, align_of::<*mut MoveOperands>())
    }
}

impl allocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut Node {
        if __n > allocator_traits_allocator_Node_ptr_ptr::max_size_allocator_Node_ptr_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Node_ptr_ptr(__n, align_of::<*mut *mut Node>())
    }
}

impl __Cr_allocator_Node_ptr_7b282 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Node {
        if __n > __Cr_allocator_traits_allocator_Node_ptr_8c314::max_size_allocator_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_1a9dc(__n, align_of::<*mut Node>())
    }
}

impl __Cr_allocator_Type_a33b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Type {
        if __n > __Cr_allocator_traits_allocator_Type_f2c7b::max_size_allocator_Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Type___element_count_usize_35_bf0f7(__n, align_of::<Type>())
    }
}

impl allocator_StatsScope_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ZoneStats_StatsScope {
        if __n > allocator_traits_allocator_StatsScope_ptr::max_size_allocator_StatsScope_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StatsScope_ptr(__n, align_of::<*mut ZoneStats_StatsScope>())
    }
}

impl __Cr_allocator_Block_ptr_8552e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Block {
        if __n > __Cr_allocator_traits_allocator_Block_ptr_aba34::max_size_allocator_Block_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Block_ptr___element_count_usize_35_9610f(__n, align_of::<*mut Block>())
    }
}

impl allocator_Instr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FrameStateData_Instr {
        if __n > allocator_traits_allocator_Instr::max_size_allocator_Instr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Instr(__n, align_of::<FrameStateData_Instr>())
    }
}

impl allocator_GeneratorSplitEdge {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GraphBuildingNodeProcessor_GeneratorSplitEdge {
        if __n > allocator_traits_allocator_GeneratorSplitEdge::max_size_allocator_GeneratorSplitEdge_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GeneratorSplitEdge(__n, align_of::<GraphBuildingNodeProcessor_GeneratorSplitEdge>())
    }
}

impl allocator_MemoryRepresentation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryRepresentation {
        if __n > allocator_traits_allocator_MemoryRepresentation::max_size_allocator_MemoryRepresentation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemoryRepresentation(__n, align_of::<MemoryRepresentation>())
    }
}

impl allocator_OpIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OpIndex {
        if __n > allocator_traits_allocator_OpIndex::max_size_allocator_OpIndex_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OpIndex(__n, align_of::<OpIndex>())
    }
}

impl allocator_RegisterRepresentation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegisterRepresentation {
        if __n > allocator_traits_allocator_RegisterRepresentation::max_size_ccbc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RegisterRepresentation(__n, align_of::<RegisterRepresentation>())
    }
}

impl __Cr_allocator_Snapshot_1e65d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FieldValuesTable_Snapshot {
        if __n > __Cr_allocator_traits_allocator_Snapshot_133c3::max_size_allocator_Snapshot_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Snapshot___element_count_usize_35_a6697(__n, align_of::<FieldValuesTable_Snapshot>())
    }
}

impl __Cr_allocator_Snapshot_f2109 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SnapshotTable_ValueType_Snapshot {
        if __n > __Cr_allocator_traits_allocator_Snapshot_dd9ff::max_size_allocator_Snapshot_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Snapshot___element_count_usize_35_2ce3b(
            __n,
            align_of::<SnapshotTable_ValueType_Snapshot>(),
        )
    }
}

impl allocator_Case {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SwitchOp_Case {
        if __n > allocator_traits_allocator_Case::max_size_allocator_Case_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Case(__n, align_of::<SwitchOp_Case>())
    }
}

impl __Cr_allocator_Type_cca13 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut crate::src::compiler::turboshaft::types::Type {
        if __n > __Cr_allocator_traits_allocator_Type_38b21::max_size_allocator_Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Type___element_count_usize_35_7e0af(
            __n,
            align_of::<crate::src::compiler::turboshaft::types::Type>(),
        )
    }
}

impl allocator_V_BigInt {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_BigInt {
        if __n > allocator_traits_allocator_V_BigInt::max_size_allocator_V_BigInt_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_BigInt(__n, align_of::<V_BigInt>())
    }
}

impl allocator_V_Boolean {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Boolean {
        if __n > allocator_traits_allocator_V_Boolean::max_size_allocator_V_Boolean_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Boolean(__n, align_of::<V_Boolean>())
    }
}

impl allocator_V_HeapObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_HeapObject {
        if __n > allocator_traits_allocator_V_HeapObject::max_size_allocator_V_HeapObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_HeapObject(__n, align_of::<V_HeapObject>())
    }
}

impl allocator_V_InternalizedString {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_InternalizedString {
        if __n > allocator_traits_allocator_V_InternalizedString::max_size_allocator_V_InternalizedString_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_InternalizedString(__n, align_of::<V_InternalizedString>())
    }
}

impl allocator_V_Map {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Map {
        if __n > allocator_traits_allocator_V_Map::max_size_allocator_V_Map_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Map(__n, align_of::<V_Map>())
    }
}

impl allocator_V_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Object {
        if __n > allocator_traits_allocator_V_Object::max_size_allocator_V_Object_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Object(__n, align_of::<V_Object>())
    }
}

impl allocator_V_Smi {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Smi {
        if __n > allocator_traits_allocator_V_Smi::max_size_allocator_V_Smi_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Smi(__n, align_of::<V_Smi>())
    }
}

impl allocator_V_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_String_ {
        if __n > allocator_traits_allocator_V_String_::max_size_allocator_V_String__0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_String_(__n, align_of::<V_String_>())
    }
}

impl allocator_1afe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_4d42 {
        if __n > allocator_traits_80ca::max_size_f5d3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b7bf(__n, align_of::<V_4d42>())
    }
}

impl allocator_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Union_HeapNumber_Undefined {
        if __n > allocator_traits_3376::max_size_a07d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Union_HeapNumber_Undefined(__n, align_of::<V_Union_HeapNumber_Undefined>())
    }
}

impl allocator_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Union_Smi_HeapNumber_Undefined {
        if __n > allocator_traits_da2d::max_size_a0ac(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Union_Smi_HeapNumber_Undefined(__n, align_of::<V_Union_Smi_HeapNumber_Undefined>())
    }
}

impl allocator_V_Number {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Number {
        if __n > allocator_traits_allocator_V_Number::max_size_allocator_V_Number_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Number(__n, align_of::<V_Number>())
    }
}

impl allocator_V_WasmFuncRef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_WasmFuncRef {
        if __n > allocator_traits_allocator_V_WasmFuncRef::max_size_allocator_V_WasmFuncRef_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_WasmFuncRef(__n, align_of::<V_WasmFuncRef>())
    }
}

impl allocator_V_Any {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Any {
        if __n > allocator_traits_allocator_V_Any::max_size_allocator_V_Any_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Any(__n, align_of::<V_Any>())
    }
}

impl allocator_V_Float64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Float64 {
        if __n > allocator_traits_allocator_V_Float64::max_size_allocator_V_Float64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Float64(__n, align_of::<V_Float64>())
    }
}

impl allocator_V_Word32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n > allocator_traits_allocator_V_Word32::max_size_allocator_V_Word32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Word32(__n, align_of::<V_Word32>())
    }
}

impl allocator_V_Word64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V_Word64 {
        if __n > allocator_traits_allocator_V_Word64::max_size_allocator_V_Word64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V_Word64(__n, align_of::<V_Word64>())
    }
}

impl allocator_DeinterleaveLoadCandidate {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
        if __n > __Cr_allocator_traits_ec32_9ec32::max_size_877d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DeinterleaveLoadCandidate(__n, align_of::<WasmShuffleAnalyzer_DeinterleaveLoadCandidate>())
    }
}

impl allocator_DotCandidate {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmShuffleAnalyzer_DotCandidate {
        if __n > allocator_traits_allocator_DotCandidate::max_size_allocator_DotCandidate_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DotCandidate(__n, align_of::<WasmShuffleAnalyzer_DotCandidate>())
    }
}

impl allocator_NarrowShuffleCandidate {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
        if __n > allocator_traits_allocator_NarrowShuffleCandidate::max_size_02e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NarrowShuffleCandidate(__n, align_of::<WasmShuffleAnalyzer_NarrowShuffleCandidate>())
    }
}

impl allocator_Move {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExceptionHandlerTrampolineBuilder_Move {
        if __n > allocator_traits_allocator_Move::max_size_allocator_Move_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Move(__n, align_of::<ExceptionHandlerTrampolineBuilder_Move>())
    }
}

impl __Cr_allocator_BasicBlock_ptr_c2c1c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut BasicBlock {
        if __n > __Cr_allocator_traits_allocator_BasicBlock_ptr_db845::max_size_allocator_BasicBlock_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_BasicBlock_ptr___element_count_usize_35_8c302(__n, align_of::<*mut BasicBlock>())
    }
}

impl allocator_ControlNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ControlNode {
        if __n > allocator_traits_allocator_ControlNode_ptr::max_size_allocator_ControlNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ControlNode_ptr(__n, align_of::<*mut ControlNode>())
    }
}

impl allocator_DeferredCodeInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut DeferredCodeInfo {
        if __n > allocator_traits_allocator_DeferredCodeInfo_ptr::max_size_allocator_DeferredCodeInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DeferredCodeInfo_ptr(__n, align_of::<*mut DeferredCodeInfo>())
    }
}

impl allocator_EagerDeoptInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut EagerDeoptInfo {
        if __n > allocator_traits_allocator_EagerDeoptInfo_ptr::max_size_allocator_EagerDeoptInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EagerDeoptInfo_ptr(__n, align_of::<*mut EagerDeoptInfo>())
    }
}

impl allocator_StackEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry {
        if __n > allocator_traits_allocator_StackEntry::max_size_allocator_StackEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StackEntry(__n, align_of::<HAMT_ValueNode_ptr_Range_Iterator__StackEntry>())
    }
}

impl __Cr_allocator_LeafNode_ptr_96a79 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_58f6_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_52175::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_fdb9b(__n, align_of::<*mut KnaMap_58f6_LeafNode>())
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_84df5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_58f6_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_26e51::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f8f5e(
            __n,
            align_of::<*mut KnaMap_58f6_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_6f966 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_0f6e_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_78135::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cf323(__n, align_of::<*mut KnaMap_0f6e_LeafNode>())
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_03dd8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_fb751::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_0f457(
            __n,
            align_of::<*mut KnaMap_0f6e_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_cf861 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_fec91::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_6043f(
            __n,
            align_of::<*mut KnaMap_u32_AvailableExpression_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_b6405 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_e2377::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_f07a1(
            __n,
            align_of::<*mut KnaMap_u32_AvailableExpression_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_fba1c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_1d24d::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_03f05(
            __n,
            align_of::<*mut KnaMap_PropertyKey_959f_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_f9663 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_ba6dd::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_44dec(
            __n,
            align_of::<*mut KnaMap_PropertyKey_959f_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_97afb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_394b3::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_cee2c(
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_db114 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_63121::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27f9a(
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_e4276 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_a4485::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_46194(
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_28a34 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_2bd66::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_97c06(
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>(),
        )
    }
}

impl allocator_LazyDeoptInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut LazyDeoptInfo {
        if __n > allocator_traits_allocator_LazyDeoptInfo_ptr::max_size_allocator_LazyDeoptInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LazyDeoptInfo_ptr(__n, align_of::<*mut LazyDeoptInfo>())
    }
}

impl allocator_LoopUsedNodes {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
        if __n > allocator_traits_allocator_LoopUsedNodes::max_size_allocator_LoopUsedNodes_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LoopUsedNodes(__n, align_of::<LiveRangeAndNextUseProcessor_LoopUsedNodes>())
    }
}

impl allocator_UntaggingKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
        if __n > allocator_traits_allocator_UntaggingKind::max_size_allocator_UntaggingKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_UntaggingKind(__n, align_of::<MaglevPhiRepresentationSelector_UntaggingKind>())
    }
}

impl __Cr_allocator_Node_ptr_44b5c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        if __n > __Cr_allocator_traits_allocator_Node_ptr_c9102::max_size_allocator_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Node_ptr___element_count_usize_35_a0ba8(
            __n,
            align_of::<*mut crate::src::maglev::maglev_ir::Node>(),
        )
    }
}

impl allocator_NodeBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut NodeBase {
        if __n > allocator_traits_allocator_NodeBase_ptr::max_size_allocator_NodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NodeBase_ptr(__n, align_of::<*mut NodeBase>())
    }
}

impl allocator_SpillSlotInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        if __n > allocator_traits_allocator_SpillSlotInfo::max_size_allocator_SpillSlotInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SpillSlotInfo(__n, align_of::<StraightForwardRegisterAllocator_SpillSlotInfo>())
    }
}

impl __Cr_allocator_Variable_ptr_247c4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut SubgraphBase_3fd1_Variable {
        if __n > __Cr_allocator_traits_allocator_Variable_ptr_d2cea::max_size_allocator_Variable_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Variable_ptr___element_count_usize_35_004a8(
            __n,
            align_of::<*mut SubgraphBase_3fd1_Variable>(),
        )
    }
}

impl allocator_ValueNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        if __n > allocator_traits_allocator_ValueNode_ptr::max_size_allocator_ValueNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ValueNode_ptr(__n, align_of::<*mut ValueNode>())
    }
}

impl allocator_VirtualObject_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut VirtualObject {
        if __n > allocator_traits_allocator_VirtualObject_ptr::max_size_allocator_VirtualObject_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_VirtualObject_ptr(__n, align_of::<*mut VirtualObject>())
    }
}

impl allocator_BytecodeArgument {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgument {
        if __n > allocator_traits_allocator_BytecodeArgument::max_size_allocator_BytecodeArgument_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BytecodeArgument(__n, align_of::<BytecodeArgument>())
    }
}

impl allocator_BytecodeArgumentCheck {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgumentCheck {
        if __n > allocator_traits_allocator_BytecodeArgumentCheck::max_size_727d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BytecodeArgumentCheck(__n, align_of::<BytecodeArgumentCheck>())
    }
}

impl allocator_BytecodeArgumentMapping {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgumentMapping {
        if __n > allocator_traits_635b::max_size_4bdd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BytecodeArgumentMapping(__n, align_of::<BytecodeArgumentMapping>())
    }
}

impl allocator_CharacterRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CharacterRange {
        if __n > allocator_traits_allocator_CharacterRange::max_size_allocator_CharacterRange_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CharacterRange(__n, align_of::<CharacterRange>())
    }
}

impl allocator_BigUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CompilationUnitQueues_BigUnit {
        if __n > allocator_traits_allocator_BigUnit::max_size_allocator_BigUnit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BigUnit(__n, align_of::<CompilationUnitQueues_BigUnit>())
    }
}

impl allocator_NonblockingPriorityUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
        if __n > allocator_traits_d71a::max_size_3c04(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NonblockingPriorityUnit(__n, align_of::<CompilationUnitQueues_NonblockingPriorityUnit>())
    }
}

impl allocator_EntryBuilder {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugSideTableBuilder_EntryBuilder {
        if __n > allocator_traits_allocator_EntryBuilder::max_size_allocator_EntryBuilder_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EntryBuilder(__n, align_of::<DebugSideTableBuilder_EntryBuilder>())
    }
}

impl __Cr_allocator_Value_12880 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Value {
        if __n > __Cr_allocator_traits_allocator_Value_47d9d::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_d8919(__n, align_of::<Value>())
    }
}

impl allocator_WeakScriptHandle {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WeakScriptHandle {
        if __n > allocator_traits_allocator_WeakScriptHandle::max_size_allocator_WeakScriptHandle_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WeakScriptHandle(__n, align_of::<WeakScriptHandle>())
    }
}

impl allocator_NameMap {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NameMap {
        if __n > allocator_traits_allocator_NameMap::max_size_allocator_NameMap_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NameMap(__n, align_of::<NameMap>())
    }
}

impl allocator_CallTarget {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CallTarget {
        if __n > allocator_traits_allocator_CallTarget::max_size_allocator_CallTarget_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CallTarget(__n, align_of::<CallTarget>())
    }
}

impl allocator_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CanonicalTypeIndex {
        if __n > allocator_traits_allocator_CanonicalTypeIndex::max_size_allocator_CanonicalTypeIndex_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CanonicalTypeIndex(__n, align_of::<CanonicalTypeIndex>())
    }
}

impl __Cr_allocator_Value_b2e8c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ConstantExpressionInterface_Value {
        if __n > __Cr_allocator_traits_allocator_Value_b61f9::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_54585(
            __n,
            align_of::<ConstantExpressionInterface_Value>(),
        )
    }
}

impl allocator_CustomSectionOffset {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CustomSectionOffset {
        if __n > allocator_traits_allocator_CustomSectionOffset::max_size_allocator_CustomSectionOffset_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CustomSectionOffset(__n, align_of::<CustomSectionOffset>())
    }
}

impl allocator_CachedDebuggingCode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugInfoImpl_CachedDebuggingCode {
        if __n > allocator_traits_allocator_CachedDebuggingCode::max_size_allocator_CachedDebuggingCode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CachedDebuggingCode(__n, align_of::<DebugInfoImpl_CachedDebuggingCode>())
    }
}

impl __Cr_allocator_Value_dfcb7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugSideTable_Entry_Value {
        if __n > __Cr_allocator_traits_allocator_Value_76c39::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_c5b9f(__n, align_of::<DebugSideTable_Entry_Value>())
    }
}

impl __Cr_allocator_Entry_6c963 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugSideTable_Entry {
        if __n > __Cr_allocator_traits_allocator_Entry_384f0::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Entry___element_count_usize_35_d7eb6(__n, align_of::<DebugSideTable_Entry>())
    }
}

impl allocator_DeserializationUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DeserializationUnit {
        if __n > allocator_traits_allocator_DeserializationUnit::max_size_allocator_DeserializationUnit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DeserializationUnit(__n, align_of::<DeserializationUnit>())
    }
}

impl allocator_GlobalTraceEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GlobalTraceEntry {
        if __n > allocator_traits_allocator_GlobalTraceEntry::max_size_allocator_GlobalTraceEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GlobalTraceEntry(__n, align_of::<GlobalTraceEntry>())
    }
}

impl allocator_InliningTree_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut InliningTree {
        if __n > allocator_traits_allocator_InliningTree_ptr::max_size_allocator_InliningTree_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InliningTree_ptr(__n, align_of::<*mut InliningTree>())
    }
}

impl allocator_LabelInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LabelInfo {
        if __n > allocator_traits_allocator_LabelInfo::max_size_allocator_LabelInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LabelInfo(__n, align_of::<LabelInfo>())
    }
}

impl allocator_LiftoffRegister {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LiftoffRegister {
        if __n > allocator_traits_allocator_LiftoffRegister::max_size_allocator_LiftoffRegister_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LiftoffRegister(__n, align_of::<LiftoffRegister>())
    }
}

impl allocator_Slot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LiftoffStackSlots_Slot {
        if __n > allocator_traits_allocator_Slot::max_size_allocator_Slot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Slot(__n, align_of::<LiftoffStackSlots_Slot>())
    }
}

impl allocator_LiftoffVarState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LiftoffVarState {
        if __n > allocator_traits_allocator_LiftoffVarState::max_size_allocator_LiftoffVarState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LiftoffVarState(__n, align_of::<LiftoffVarState>())
    }
}

impl allocator_MemoryTraceEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryTraceEntry {
        if __n > allocator_traits_allocator_MemoryTraceEntry::max_size_allocator_MemoryTraceEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemoryTraceEntry(__n, align_of::<MemoryTraceEntry>())
    }
}

impl allocator_ModuleTypeIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ModuleTypeIndex {
        if __n > allocator_traits_allocator_ModuleTypeIndex::max_size_allocator_ModuleTypeIndex_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ModuleTypeIndex(__n, align_of::<ModuleTypeIndex>())
    }
}

impl allocator_Line {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MultiLineStringBuilder_Line {
        if __n > allocator_traits_allocator_Line::max_size_allocator_Line_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Line(__n, align_of::<MultiLineStringBuilder_Line>())
    }
}

impl allocator_CodeSpaceData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NativeModule_CodeSpaceData {
        if __n > allocator_traits_allocator_CodeSpaceData::max_size_allocator_CodeSpaceData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CodeSpaceData(__n, align_of::<NativeModule_CodeSpaceData>())
    }
}

impl allocator_RecGroup {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OffsetsProvider_RecGroup {
        if __n > allocator_traits_allocator_RecGroup::max_size_allocator_RecGroup_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RecGroup(__n, align_of::<OffsetsProvider_RecGroup>())
    }
}

impl allocator_RefTypeKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RefTypeKind {
        if __n > allocator_traits_allocator_RefTypeKind::max_size_allocator_RefTypeKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RefTypeKind(__n, align_of::<RefTypeKind>())
    }
}

impl allocator_TypeDefinition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypeDefinition {
        if __n > allocator_traits_allocator_TypeDefinition::max_size_allocator_TypeDefinition_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TypeDefinition(__n, align_of::<TypeDefinition>())
    }
}

impl allocator_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut UnpublishedWasmCode {
        if __n > allocator_traits_allocator_UnpublishedWasmCode::max_size_allocator_UnpublishedWasmCode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_UnpublishedWasmCode(__n, align_of::<UnpublishedWasmCode>())
    }
}

impl allocator_ValueType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ValueType {
        if __n > allocator_traits_allocator_ValueType::max_size_allocator_ValueType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ValueType(__n, align_of::<ValueType>())
    }
}

impl allocator_WasmCode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WasmCode {
        if __n > allocator_traits_allocator_WasmCode_ptr::max_size_allocator_WasmCode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmCode_ptr(__n, align_of::<*mut WasmCode>())
    }
}

impl allocator_WasmCompilationResult {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmCompilationResult {
        if __n > allocator_traits_allocator_WasmCompilationResult::max_size_1e40(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmCompilationResult(__n, align_of::<WasmCompilationResult>())
    }
}

impl allocator_WasmCompilationUnit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmCompilationUnit {
        if __n > allocator_traits_allocator_WasmCompilationUnit::max_size_allocator_WasmCompilationUnit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmCompilationUnit(__n, align_of::<WasmCompilationUnit>())
    }
}

impl allocator_WasmDataSegment {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmDataSegment {
        if __n > allocator_traits_allocator_WasmDataSegment::max_size_allocator_WasmDataSegment_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmDataSegment(__n, align_of::<WasmDataSegment>())
    }
}

impl allocator_WasmElemSegment {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmElemSegment {
        if __n > allocator_traits_allocator_WasmElemSegment::max_size_allocator_WasmElemSegment_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmElemSegment(__n, align_of::<WasmElemSegment>())
    }
}

impl allocator_WasmExport {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmExport {
        if __n > allocator_traits_allocator_WasmExport::max_size_allocator_WasmExport_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmExport(__n, align_of::<WasmExport>())
    }
}

impl allocator_WasmFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmFunction {
        if __n > allocator_traits_allocator_WasmFunction::max_size_allocator_WasmFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmFunction(__n, align_of::<WasmFunction>())
    }
}

impl allocator_WasmFunctionBuilder_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WasmFunctionBuilder {
        if __n > allocator_traits_4704::max_size_6017(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmFunctionBuilder_ptr(__n, align_of::<*mut WasmFunctionBuilder>())
    }
}

impl allocator_WasmGlobal {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmGlobal {
        if __n > allocator_traits_allocator_WasmGlobal::max_size_allocator_WasmGlobal_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmGlobal(__n, align_of::<WasmGlobal>())
    }
}

impl allocator_WasmImport {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmImport {
        if __n > allocator_traits_allocator_WasmImport::max_size_allocator_WasmImport_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmImport(__n, align_of::<WasmImport>())
    }
}

impl allocator_WasmInitExpr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmInitExpr {
        if __n > allocator_traits_allocator_WasmInitExpr::max_size_allocator_WasmInitExpr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmInitExpr(__n, align_of::<WasmInitExpr>())
    }
}

impl allocator_WasmMemory {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmMemory {
        if __n > allocator_traits_allocator_WasmMemory::max_size_allocator_WasmMemory_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmMemory(__n, align_of::<WasmMemory>())
    }
}

impl allocator_WasmStringRefLiteral {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmStringRefLiteral {
        if __n > allocator_traits_allocator_WasmStringRefLiteral::max_size_allocator_WasmStringRefLiteral_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmStringRefLiteral(__n, align_of::<WasmStringRefLiteral>())
    }
}

impl allocator_WasmTable {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmTable {
        if __n > allocator_traits_allocator_WasmTable::max_size_allocator_WasmTable_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmTable(__n, align_of::<WasmTable>())
    }
}

impl allocator_WasmTag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmTag {
        if __n > allocator_traits_allocator_WasmTag::max_size_allocator_WasmTag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmTag(__n, align_of::<WasmTag>())
    }
}

impl allocator_WellKnownImport {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WellKnownImport {
        if __n > allocator_traits_allocator_WellKnownImport::max_size_allocator_WellKnownImport_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WellKnownImport(__n, align_of::<WellKnownImport>())
    }
}

impl allocator_WireBytesRef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WireBytesRef {
        if __n > allocator_traits_allocator_WireBytesRef::max_size_allocator_WireBytesRef_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WireBytesRef(__n, align_of::<WireBytesRef>())
    }
}

impl allocator_ExportData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExportData {
        if __n > allocator_traits_allocator_ExportData::max_size_allocator_ExportData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExportData(__n, align_of::<ExportData>())
    }
}

impl allocator_f089 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
        if __n > allocator_traits_ec72::max_size_1f7e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4f26(__n, align_of::<GarbageCollectionFullMainThreadIncrementalMark>())
    }
}

impl allocator_27b1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
        if __n > allocator_traits_dd6d::max_size_d28a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_da24(__n, align_of::<GarbageCollectionFullMainThreadIncrementalSweep>())
    }
}

impl allocator_DelayedEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
        if __n > allocator_traits_allocator_DelayedEntry::max_size_allocator_DelayedEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DelayedEntry(__n, align_of::<DefaultForegroundTaskRunner_DelayedEntry>())
    }
}

impl allocator_WorkerThread_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread {
        if __n > allocator_traits_allocator_WorkerThread_ptr::max_size_allocator_WorkerThread_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WorkerThread_ptr(__n, align_of::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>())
    }
}

impl allocator_Sampler_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Sampler {
        if __n > allocator_traits_allocator_Sampler_ptr::max_size_allocator_Sampler_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Sampler_ptr(__n, align_of::<*mut Sampler>())
    }
}

impl __Cr_allocator_Segment_d2fd7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ErrorSupport_Segment {
        if __n > __Cr_allocator_traits_allocator_Segment_38246::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Segment___element_count_usize_35_10dc1(__n, align_of::<ErrorSupport_Segment>())
    }
}

impl allocator_EnvelopeEncoder {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EnvelopeEncoder {
        if __n > allocator_traits_allocator_EnvelopeEncoder::max_size_allocator_EnvelopeEncoder_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EnvelopeEncoder(__n, align_of::<EnvelopeEncoder>())
    }
}

impl __Cr_allocator_State_ptr_7441a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut State {
        if __n > __Cr_allocator_traits_allocator_State_ptr_c4cfe::max_size_allocator_State_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_State_ptr___element_count_usize_35_9f561(__n, align_of::<*mut State>())
    }
}

impl __Cr_allocator_State_e6ba3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut State {
        if __n > __Cr_allocator_traits_allocator_State_59a1e::max_size_allocator_State_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_State___element_count_usize_35_e7525(__n, align_of::<State>())
    }
}

impl allocator_EntryMirror {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EntryMirror {
        if __n > allocator_traits_allocator_EntryMirror::max_size_allocator_EntryMirror_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EntryMirror(__n, align_of::<EntryMirror>())
    }
}

impl allocator_DisassemblyChunk {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DisassemblyChunk {
        if __n > allocator_traits_allocator_DisassemblyChunk::max_size_allocator_DisassemblyChunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DisassemblyChunk(__n, align_of::<DisassemblyChunk>())
    }
}

impl allocator_InternalPropertyMirror {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InternalPropertyMirror {
        if __n > allocator_traits_allocator_InternalPropertyMirror::max_size_b796(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InternalPropertyMirror(__n, align_of::<InternalPropertyMirror>())
    }
}

impl allocator_PrivatePropertyMirror {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PrivatePropertyMirror {
        if __n > allocator_traits_allocator_PrivatePropertyMirror::max_size_a712(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PrivatePropertyMirror(__n, align_of::<PrivatePropertyMirror>())
    }
}

impl allocator_PropertyMirror {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PropertyMirror {
        if __n > allocator_traits_allocator_PropertyMirror::max_size_allocator_PropertyMirror_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PropertyMirror(__n, align_of::<PropertyMirror>())
    }
}

impl allocator_String16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut String16 {
        if __n > allocator_traits_allocator_String16::max_size_allocator_String16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_String16(__n, align_of::<String16>())
    }
}

impl allocator_CachedScript_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
        if __n > allocator_traits_allocator_CachedScript_ptr::max_size_allocator_CachedScript_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CachedScript_ptr(__n, align_of::<*mut V8DebuggerAgentImpl_CachedScript>())
    }
}

impl allocator_CachedScript {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V8DebuggerAgentImpl_CachedScript {
        if __n > allocator_traits_allocator_CachedScript::max_size_allocator_CachedScript_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CachedScript(__n, align_of::<V8DebuggerAgentImpl_CachedScript>())
    }
}

impl allocator_HeapSnapshotTask_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        if __n > allocator_traits_allocator_HeapSnapshotTask_ptr::max_size_allocator_HeapSnapshotTask_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapSnapshotTask_ptr(__n, align_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>())
    }
}

impl allocator_ProfileDescriptor {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        if __n > allocator_traits_allocator_ProfileDescriptor::max_size_allocator_ProfileDescriptor_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ProfileDescriptor(__n, align_of::<V8ProfilerAgentImpl_ProfileDescriptor>())
    }
}

impl allocator_V8StackFrame {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V8StackFrame {
        if __n > allocator_traits_allocator_V8StackFrame::max_size_allocator_V8StackFrame_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V8StackFrame(__n, align_of::<V8StackFrame>())
    }
}

impl allocator_V8StackTraceId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V8StackTraceId {
        if __n > allocator_traits_allocator_V8StackTraceId::max_size_allocator_V8StackTraceId_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V8StackTraceId(__n, align_of::<V8StackTraceId>())
    }
}

impl allocator_ContainerState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ValueParserHandler_ContainerState {
        if __n > allocator_traits_allocator_ContainerState::max_size_allocator_ContainerState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ContainerState(__n, align_of::<ValueParserHandler_ContainerState>())
    }
}

impl allocator_DictionaryValue_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut DictionaryValue {
        if __n > allocator_traits_allocator_DictionaryValue_ptr::max_size_allocator_DictionaryValue_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DictionaryValue_ptr(__n, align_of::<*mut DictionaryValue>())
    }
}

impl allocator_fn {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        if __n > allocator_traits_allocator_fn::max_size_allocator_fn_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fn(__n, align_of::<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>())
    }
}

impl allocator_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut rt::c_void {
        if __n > allocator_traits_allocator_void_ptr::max_size_allocator_void_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_void_ptr(__n, align_of::<*mut rt::c_void>())
    }
}

impl __Cr_allocator_DecodedLocalEntry_92a36 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_d1fe2(
            __p,
            __n,
            align_of::<WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry>(),
        );
    }
}

impl __Cr_allocator_DecodedLocalEntry_4b28a {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_DecodedLocalEntry_DecodedLocalEntry_ptr___element_count_usize_53_b670e(
            __p,
            __n,
            align_of::<WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry>(),
        );
    }
}

impl __Cr_allocator_Entry_f5b9f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FastIterateArray_Entry, __n: usize) {
        __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_79e6e(
            __p,
            __n,
            align_of::<FastIterateArray_Entry>(),
        );
    }
}

impl __Cr_allocator_Entry_e4865 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SwissNameDictionary_Rehash_LocalIsolate_Entry, __n: usize) {
        __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_c6a84(
            __p,
            __n,
            align_of::<SwissNameDictionary_Rehash_LocalIsolate_Entry>(),
        );
    }
}

impl __Cr_allocator_Entry_2fd08 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SwissNameDictionary_Rehash_Isolate_Entry, __n: usize) {
        __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_09866(
            __p,
            __n,
            align_of::<SwissNameDictionary_Rehash_Isolate_Entry>(),
        );
    }
}

impl allocator_LoopHeader {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RawMachineAssembler_MakeReschedulable_LoopHeader, __n: usize) {
        __libcpp_deallocate_LoopHeader(__p, __n, align_of::<RawMachineAssembler_MakeReschedulable_LoopHeader>());
    }
}

impl allocator_ScriptData {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        __n: usize,
    ) {
        __libcpp_deallocate_ScriptData(__p, __n, align_of::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>());
    }
}

impl __Cr_allocator_State_ptr_7c41a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Formatter_State, __n: usize) {
        __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_cd718(
            __p,
            __n,
            align_of::<*mut Formatter_State>(),
        );
    }
}

impl __Cr_allocator_State_f7dd1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Formatter_State, __n: usize) {
        __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_3c785(
            __p,
            __n,
            align_of::<Formatter_State>(),
        );
    }
}

impl allocator_StackTraceDebugDetails {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StackTraceDebugDetails, __n: usize) {
        __libcpp_deallocate_StackTraceDebugDetails(__p, __n, align_of::<StackTraceDebugDetails>());
    }
}

impl allocator_AlignedType_4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AlignedType_4, __n: usize) {
        __libcpp_deallocate_AlignedType_4(__p, __n, align_of::<AlignedType_4>());
    }
}

impl allocator_FormatArgImpl {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FormatArgImpl, __n: usize) {
        __libcpp_deallocate_FormatArgImpl(__p, __n, align_of::<FormatArgImpl>());
    }
}

impl allocator_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut bool, __n: usize) {
        __libcpp_deallocate_bool(__p, __n, align_of::<bool>());
    }
}

impl allocator_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut i8, __n: usize) {
        __libcpp_deallocate_i8_ptr(__p, __n, align_of::<*mut i8>());
    }
}

impl __Cr_allocator_u16_bd7c8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut u16, __n: usize) {
        __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_71b65(__p, __n, align_of::<u16>());
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_deallocate_i8_ptr_usize_6dfd0(this: *mut Self, __p: *mut i8, __n: usize) {
        __libcpp_deallocate_i8(__p, __n, align_of::<i8>());
    }
}

impl allocator_const_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const i8, __n: usize) {
        __libcpp_deallocate_const_i8_ptr(__p, __n, align_of::<*const i8>());
    }
}

impl allocator_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const HeapObjectHeader, __n: usize) {
        __libcpp_deallocate_const_HeapObjectHeader_ptr(__p, __n, align_of::<*const HeapObjectHeader>());
    }
}

impl allocator_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const CpuProfileNode, __n: usize) {
        __libcpp_deallocate_const_CpuProfileNode_ptr(__p, __n, align_of::<*const CpuProfileNode>());
    }
}

impl allocator_5010 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const TemplateHashMapEntry_d008, __n: usize) {
        __libcpp_deallocate_d87b(__p, __n, align_of::<*const TemplateHashMapEntry_d008>());
    }
}

impl allocator_const_ProfileNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const ProfileNode, __n: usize) {
        __libcpp_deallocate_const_ProfileNode_ptr(__p, __n, align_of::<*const ProfileNode>());
    }
}

impl allocator_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const CompilationDependency, __n: usize) {
        __libcpp_deallocate_const_CompilationDependency_ptr(__p, __n, align_of::<*const CompilationDependency>());
    }
}

impl allocator_const_Block_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Block, __n: usize) {
        __libcpp_deallocate_const_Block_ptr(__p, __n, align_of::<*const Block>());
    }
}

impl allocator_const_FrameStateOp_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const FrameStateOp, __n: usize) {
        __libcpp_deallocate_const_FrameStateOp_ptr(__p, __n, align_of::<*const FrameStateOp>());
    }
}

impl allocator_const_Operation_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Operation, __n: usize) {
        __libcpp_deallocate_const_Operation_ptr(__p, __n, align_of::<*const Operation>());
    }
}

impl allocator_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const BasicBlock, __n: usize) {
        __libcpp_deallocate_const_BasicBlock_ptr(__p, __n, align_of::<*const BasicBlock>());
    }
}

impl allocator_const_NodeBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const NodeBase, __n: usize) {
        __libcpp_deallocate_const_NodeBase_ptr(__p, __n, align_of::<*const NodeBase>());
    }
}

impl allocator_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const VirtualObject, __n: usize) {
        __libcpp_deallocate_const_VirtualObject_ptr(__p, __n, align_of::<*const VirtualObject>());
    }
}

impl allocator_CustomSpaceIndex {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CustomSpaceIndex, __n: usize) {
        __libcpp_deallocate_CustomSpaceIndex(__p, __n, align_of::<CustomSpaceIndex>());
    }
}

impl allocator_ObjectStatsEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapStatistics_ObjectStatsEntry, __n: usize) {
        __libcpp_deallocate_ObjectStatsEntry(__p, __n, align_of::<HeapStatistics_ObjectStatsEntry>());
    }
}

impl allocator_PageStatistics {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapStatistics_PageStatistics, __n: usize) {
        __libcpp_deallocate_PageStatistics(__p, __n, align_of::<HeapStatistics_PageStatistics>());
    }
}

impl allocator_SpaceStatistics {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapStatistics_SpaceStatistics, __n: usize) {
        __libcpp_deallocate_SpaceStatistics(__p, __n, align_of::<HeapStatistics_SpaceStatistics>());
    }
}

impl allocator_SweptPageState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SweepingState_SweptPageState, __n: usize) {
        __libcpp_deallocate_SweptPageState(__p, __n, align_of::<SweepingState_SweptPageState>());
    }
}

impl allocator_SweepingState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SweepingState, __n: usize) {
        __libcpp_deallocate_SweepingState(__p, __n, align_of::<SweepingState>());
    }
}

impl allocator_BasePage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut BasePage, __n: usize) {
        __libcpp_deallocate_BasePage_ptr(__p, __n, align_of::<*mut BasePage>());
    }
}

impl allocator_1ee2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicPersistent_MicrotaskQueue_1c92, __n: usize) {
        __libcpp_deallocate_40cf(__p, __n, align_of::<BasicPersistent_MicrotaskQueue_1c92>());
    }
}

impl allocator_Block {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FreeList_Block, __n: usize) {
        __libcpp_deallocate_Block(__p, __n, align_of::<FreeList_Block>());
    }
}

impl allocator_HeapBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut HeapBase, __n: usize) {
        __libcpp_deallocate_HeapBase_ptr(__p, __n, align_of::<*mut HeapBase>());
    }
}

impl allocator_MoveListener_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut MoveListener, __n: usize) {
        __libcpp_deallocate_MoveListener_ptr(__p, __n, align_of::<*mut MoveListener>());
    }
}

impl __Cr_allocator_NormalPage_ptr_d561b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut NormalPage, __n: usize) {
        __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_1f088(
            __p,
            __n,
            align_of::<*mut NormalPage>(),
        );
    }
}

impl allocator_NormalPageSpace_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut NormalPageSpace, __n: usize) {
        __libcpp_deallocate_NormalPageSpace_ptr(__p, __n, align_of::<*mut NormalPageSpace>());
    }
}

impl allocator_PageMemoryRegion_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut PageMemoryRegion, __n: usize) {
        __libcpp_deallocate_PageMemoryRegion_ptr(__p, __n, align_of::<*mut PageMemoryRegion>());
    }
}

impl allocator_PreFinalizer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PreFinalizer, __n: usize) {
        __libcpp_deallocate_PreFinalizer(__p, __n, align_of::<PreFinalizer>());
    }
}

impl allocator_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut StatsCollector_AllocationObserver, __n: usize) {
        __libcpp_deallocate_AllocationObserver_ptr(__p, __n, align_of::<*mut StatsCollector_AllocationObserver>());
    }
}

impl allocator_ab11 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Sweeper_SweepingOnMutatorThreadObserver, __n: usize) {
        __libcpp_deallocate_6aa0(__p, __n, align_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>());
    }
}

impl allocator_f64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut f64, __n: usize) {
        __libcpp_deallocate_f64(__p, __n, align_of::<f64>());
    }
}

impl allocator_f32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut f32, __n: usize) {
        __libcpp_deallocate_f32(__p, __n, align_of::<f32>());
    }
}

impl allocator_Local {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Worklist_Tagged_HeapObject_64_Local, __n: usize) {
        __libcpp_deallocate_Local(__p, __n, align_of::<Worklist_Tagged_HeapObject_64_Local>());
    }
}

impl allocator_Locale {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Locale, __n: usize) {
        __libcpp_deallocate_Locale(__p, __n, align_of::<Locale>());
    }
}

impl allocator_MeasureUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MeasureUnit, __n: usize) {
        __libcpp_deallocate_MeasureUnit(__p, __n, align_of::<MeasureUnit>());
    }
}

impl allocator_UnicodeString {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut UnicodeString, __n: usize) {
        __libcpp_deallocate_UnicodeString(__p, __n, align_of::<UnicodeString>());
    }
}

impl allocator_i32_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut i32, __n: usize) {
        __libcpp_deallocate_i32_ptr(__p, __n, align_of::<*mut i32>());
    }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut i32, __n: usize) {
        __libcpp_deallocate_i32(__p, __n, align_of::<i32>());
    }
}

impl allocator_isize_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut isize, __n: usize) {
        __libcpp_deallocate_isize_ptr(__p, __n, align_of::<*mut isize>());
    }
}

impl allocator_isize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut isize, __n: usize) {
        __libcpp_deallocate_isize(__p, __n, align_of::<isize>());
    }
}

impl allocator_i16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut i16, __n: usize) {
        __libcpp_deallocate_i16(__p, __n, align_of::<i16>());
    }
}

impl allocator_4940 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_8150(__p, __n, align_of::<__forward_list_node_const_AstRawString_ptr_void_ptr>());
    }
}

impl allocator_72a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __forward_list_node_HeapNumberRequest_void_ptr, __n: usize) {
        __libcpp_deallocate_0090(__p, __n, align_of::<__forward_list_node_HeapNumberRequest_void_ptr>());
    }
}

impl allocator_ec19 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __forward_list_node_MessageDetails_void_ptr, __n: usize) {
        __libcpp_deallocate_65ba(__p, __n, align_of::<__forward_list_node_MessageDetails_void_ptr>());
    }
}

impl allocator_0e29 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_MemoryChunk_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_b03f(__p, __n, align_of::<__hash_node_const_MemoryChunk_ptr_void_ptr>());
    }
}

impl allocator_1141 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_Zone_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_de70(__p, __n, align_of::<__hash_node_const_Zone_ptr_void_ptr>());
    }
}

impl allocator_94f0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_BasicBlock_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_082f(__p, __n, align_of::<__hash_node_const_BasicBlock_ptr_void_ptr>());
    }
}

impl allocator_8d95 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_DeoptFrame_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_b20f(__p, __n, align_of::<__hash_node_const_DeoptFrame_ptr_void_ptr>());
    }
}

impl allocator_fc6c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_VirtualObject_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_8c58(__p, __n, align_of::<__hash_node_const_VirtualObject_ptr_void_ptr>());
    }
}

impl allocator___hash_node_i32_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_i32_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_i32_ptr_void_ptr(__p, __n, align_of::<__hash_node_i32_ptr_void_ptr>());
    }
}

impl allocator___hash_node_i32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_i32_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_i32_void_ptr(__p, __n, align_of::<__hash_node_i32_void_ptr>());
    }
}

impl allocator_feb5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_a7e2, __n: usize) {
        __libcpp_deallocate_732d(__p, __n, align_of::<__hash_node_a7e2>());
    }
}

impl allocator_9c53 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_a67a, __n: usize) {
        __libcpp_deallocate_100b(__p, __n, align_of::<__hash_node_a67a>());
    }
}

impl allocator_df07 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_a7c8, __n: usize) {
        __libcpp_deallocate_28bd(__p, __n, align_of::<__hash_node_a7c8>());
    }
}

impl allocator_0d60 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_639c, __n: usize) {
        __libcpp_deallocate_c792(__p, __n, align_of::<__hash_node_639c>());
    }
}

impl allocator_ba72 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_ada3, __n: usize) {
        __libcpp_deallocate_e4f5(__p, __n, align_of::<__hash_node_ada3>());
    }
}

impl allocator_2778 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_aab3, __n: usize) {
        __libcpp_deallocate_29bf(__p, __n, align_of::<__hash_node_aab3>());
    }
}

impl allocator_6139 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_a6ad, __n: usize) {
        __libcpp_deallocate_ff50(__p, __n, align_of::<__hash_node_a6ad>());
    }
}

impl allocator_6b4e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b8cc, __n: usize) {
        __libcpp_deallocate_eb51(__p, __n, align_of::<__hash_node_b8cc>());
    }
}

impl allocator_2236 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_c957, __n: usize) {
        __libcpp_deallocate_cfd9(__p, __n, align_of::<__hash_node_c957>());
    }
}

impl allocator_86cf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_9fbc, __n: usize) {
        __libcpp_deallocate_d39f(__p, __n, align_of::<__hash_node_9fbc>());
    }
}

impl allocator_a8f0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_9648, __n: usize) {
        __libcpp_deallocate_6443(__p, __n, align_of::<__hash_node_9648>());
    }
}

impl allocator_4edd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_df8d, __n: usize) {
        __libcpp_deallocate_6886(__p, __n, align_of::<__hash_node_df8d>());
    }
}

impl allocator_9dfe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_54df, __n: usize) {
        __libcpp_deallocate_701b(__p, __n, align_of::<__hash_node_54df>());
    }
}

impl allocator_afee {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5227, __n: usize) {
        __libcpp_deallocate_f624(__p, __n, align_of::<__hash_node_5227>());
    }
}

impl allocator_e174 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_bd3b, __n: usize) {
        __libcpp_deallocate_5aff(__p, __n, align_of::<__hash_node_bd3b>());
    }
}

impl allocator_3772 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e770, __n: usize) {
        __libcpp_deallocate_71ae(__p, __n, align_of::<__hash_node_e770>());
    }
}

impl allocator_edc7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_f2c3, __n: usize) {
        __libcpp_deallocate_d10d(__p, __n, align_of::<__hash_node_f2c3>());
    }
}

impl allocator_0145 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_a2cf, __n: usize) {
        __libcpp_deallocate_8ff5(__p, __n, align_of::<__hash_node_a2cf>());
    }
}

impl allocator_3833 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_6f99, __n: usize) {
        __libcpp_deallocate_d9a7(__p, __n, align_of::<__hash_node_6f99>());
    }
}

impl allocator_5686 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2ed0, __n: usize) {
        __libcpp_deallocate_0187(__p, __n, align_of::<__hash_node_2ed0>());
    }
}

impl allocator_fcaf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5bed, __n: usize) {
        __libcpp_deallocate_7422(__p, __n, align_of::<__hash_node_5bed>());
    }
}

impl allocator_e5cd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e6e8, __n: usize) {
        __libcpp_deallocate_2e41(__p, __n, align_of::<__hash_node_e6e8>());
    }
}

impl allocator_7685 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e118, __n: usize) {
        __libcpp_deallocate_1ca2(__p, __n, align_of::<__hash_node_e118>());
    }
}

impl allocator_602c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_6196, __n: usize) {
        __libcpp_deallocate_8486(__p, __n, align_of::<__hash_node_6196>());
    }
}

impl allocator_ac9b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_cae0, __n: usize) {
        __libcpp_deallocate_4145(__p, __n, align_of::<__hash_node_cae0>());
    }
}

impl allocator_276f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_3a4c, __n: usize) {
        __libcpp_deallocate_e821(__p, __n, align_of::<__hash_node_3a4c>());
    }
}

impl allocator_fb1f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b42f, __n: usize) {
        __libcpp_deallocate_653d(__p, __n, align_of::<__hash_node_b42f>());
    }
}

impl allocator_85cf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_8ab7, __n: usize) {
        __libcpp_deallocate_c9ef(__p, __n, align_of::<__hash_node_8ab7>());
    }
}

impl allocator_e54d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0e35, __n: usize) {
        __libcpp_deallocate_1399(__p, __n, align_of::<__hash_node_0e35>());
    }
}

impl allocator_d2d2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d241, __n: usize) {
        __libcpp_deallocate_6972(__p, __n, align_of::<__hash_node_d241>());
    }
}

impl allocator_8a49 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_82e0, __n: usize) {
        __libcpp_deallocate_8a2c(__p, __n, align_of::<__hash_node_82e0>());
    }
}

impl allocator_fe2d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2d00, __n: usize) {
        __libcpp_deallocate_ce74(__p, __n, align_of::<__hash_node_2d00>());
    }
}

impl allocator_ab4d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5591, __n: usize) {
        __libcpp_deallocate_ed7d(__p, __n, align_of::<__hash_node_5591>());
    }
}

impl allocator_bcc8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4254, __n: usize) {
        __libcpp_deallocate_5297(__p, __n, align_of::<__hash_node_4254>());
    }
}

impl allocator_adf0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_62c5, __n: usize) {
        __libcpp_deallocate_8dfe(__p, __n, align_of::<__hash_node_62c5>());
    }
}

impl allocator_5c83 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7495, __n: usize) {
        __libcpp_deallocate_999a(__p, __n, align_of::<__hash_node_7495>());
    }
}

impl allocator_e3d5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_203f, __n: usize) {
        __libcpp_deallocate_5348(__p, __n, align_of::<__hash_node_203f>());
    }
}

impl allocator_fe2e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5a41, __n: usize) {
        __libcpp_deallocate_5f43(__p, __n, align_of::<__hash_node_5a41>());
    }
}

impl allocator_0066 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2a22, __n: usize) {
        __libcpp_deallocate_6524(__p, __n, align_of::<__hash_node_2a22>());
    }
}

impl allocator_845b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7615, __n: usize) {
        __libcpp_deallocate_0992(__p, __n, align_of::<__hash_node_7615>());
    }
}

impl allocator_be7e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_6bfd, __n: usize) {
        __libcpp_deallocate_d74a(__p, __n, align_of::<__hash_node_6bfd>());
    }
}

impl allocator_0202 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4e92, __n: usize) {
        __libcpp_deallocate_92d8(__p, __n, align_of::<__hash_node_4e92>());
    }
}

impl allocator_ea0c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_18d6, __n: usize) {
        __libcpp_deallocate_eb02(__p, __n, align_of::<__hash_node_18d6>());
    }
}

impl allocator_1217 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_54bb, __n: usize) {
        __libcpp_deallocate_e115(__p, __n, align_of::<__hash_node_54bb>());
    }
}

impl allocator_83dd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d494, __n: usize) {
        __libcpp_deallocate_30a1(__p, __n, align_of::<__hash_node_d494>());
    }
}

impl allocator_b4ec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5cec, __n: usize) {
        __libcpp_deallocate_3f2d(__p, __n, align_of::<__hash_node_5cec>());
    }
}

impl allocator_12b3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d669, __n: usize) {
        __libcpp_deallocate_d654(__p, __n, align_of::<__hash_node_d669>());
    }
}

impl allocator_91a6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_08ec, __n: usize) {
        __libcpp_deallocate_0c2c(__p, __n, align_of::<__hash_node_08ec>());
    }
}

impl allocator_0a7c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7511, __n: usize) {
        __libcpp_deallocate_95a5(__p, __n, align_of::<__hash_node_7511>());
    }
}

impl allocator_2c80 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_c1bf, __n: usize) {
        __libcpp_deallocate_262f(__p, __n, align_of::<__hash_node_c1bf>());
    }
}

impl allocator_0c1d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_26d2, __n: usize) {
        __libcpp_deallocate_feb0(__p, __n, align_of::<__hash_node_26d2>());
    }
}

impl allocator_2b16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_c0d8, __n: usize) {
        __libcpp_deallocate_5132(__p, __n, align_of::<__hash_node_c0d8>());
    }
}

impl allocator_e1be {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_6213, __n: usize) {
        __libcpp_deallocate_e8c5(__p, __n, align_of::<__hash_node_6213>());
    }
}

impl allocator_a98d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_98e3, __n: usize) {
        __libcpp_deallocate_12b8(__p, __n, align_of::<__hash_node_98e3>());
    }
}

impl allocator_ce01 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2d30, __n: usize) {
        __libcpp_deallocate_bec6(__p, __n, align_of::<__hash_node_2d30>());
    }
}

impl allocator_6d30 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7fb2, __n: usize) {
        __libcpp_deallocate_e05f(__p, __n, align_of::<__hash_node_7fb2>());
    }
}

impl allocator_aa62 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7c4a, __n: usize) {
        __libcpp_deallocate_f048(__p, __n, align_of::<__hash_node_7c4a>());
    }
}

impl allocator_e8d3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_c54d, __n: usize) {
        __libcpp_deallocate_5467(__p, __n, align_of::<__hash_node_c54d>());
    }
}

impl allocator_5025 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_eaaf, __n: usize) {
        __libcpp_deallocate_4b53(__p, __n, align_of::<__hash_node_eaaf>());
    }
}

impl allocator_22ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_301c, __n: usize) {
        __libcpp_deallocate_d7f4(__p, __n, align_of::<__hash_node_301c>());
    }
}

impl allocator_2436 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_8afb, __n: usize) {
        __libcpp_deallocate_7325(__p, __n, align_of::<__hash_node_8afb>());
    }
}

impl allocator_aca3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2e31, __n: usize) {
        __libcpp_deallocate_c10a(__p, __n, align_of::<__hash_node_2e31>());
    }
}

impl allocator_d967 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_9a32, __n: usize) {
        __libcpp_deallocate_4dc3(__p, __n, align_of::<__hash_node_9a32>());
    }
}

impl allocator_de0f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_1b5b, __n: usize) {
        __libcpp_deallocate_247f(__p, __n, align_of::<__hash_node_1b5b>());
    }
}

impl allocator_1ba2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_55d5, __n: usize) {
        __libcpp_deallocate_d088(__p, __n, align_of::<__hash_node_55d5>());
    }
}

impl allocator_8238 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d457, __n: usize) {
        __libcpp_deallocate_857a(__p, __n, align_of::<__hash_node_d457>());
    }
}

impl allocator_b831 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_3fde, __n: usize) {
        __libcpp_deallocate_ca47(__p, __n, align_of::<__hash_node_3fde>());
    }
}

impl allocator_157f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_63ff, __n: usize) {
        __libcpp_deallocate_fbf8(__p, __n, align_of::<__hash_node_63ff>());
    }
}

impl allocator_2d4b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_ebb4, __n: usize) {
        __libcpp_deallocate_3a6c(__p, __n, align_of::<__hash_node_ebb4>());
    }
}

impl allocator_2cc1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_3bf9, __n: usize) {
        __libcpp_deallocate_ac80(__p, __n, align_of::<__hash_node_3bf9>());
    }
}

impl allocator_43c5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_013d, __n: usize) {
        __libcpp_deallocate_244a(__p, __n, align_of::<__hash_node_013d>());
    }
}

impl allocator_d85e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_6e32, __n: usize) {
        __libcpp_deallocate_7f55(__p, __n, align_of::<__hash_node_6e32>());
    }
}

impl allocator_1e6d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0605, __n: usize) {
        __libcpp_deallocate_8c22(__p, __n, align_of::<__hash_node_0605>());
    }
}

impl allocator_cb7a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4798, __n: usize) {
        __libcpp_deallocate_1454(__p, __n, align_of::<__hash_node_4798>());
    }
}

impl allocator_fc35 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_1d02, __n: usize) {
        __libcpp_deallocate_4e0e(__p, __n, align_of::<__hash_node_1d02>());
    }
}

impl allocator_e164 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_105c, __n: usize) {
        __libcpp_deallocate_4c6c(__p, __n, align_of::<__hash_node_105c>());
    }
}

impl allocator_5d41 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0ddd, __n: usize) {
        __libcpp_deallocate_4f61(__p, __n, align_of::<__hash_node_0ddd>());
    }
}

impl allocator_929f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_de26, __n: usize) {
        __libcpp_deallocate_26fa(__p, __n, align_of::<__hash_node_de26>());
    }
}

impl allocator_68e2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_be0e, __n: usize) {
        __libcpp_deallocate_2744(__p, __n, align_of::<__hash_node_be0e>());
    }
}

impl allocator_723c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_031a, __n: usize) {
        __libcpp_deallocate_966c(__p, __n, align_of::<__hash_node_031a>());
    }
}

impl allocator_328b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_bd3e, __n: usize) {
        __libcpp_deallocate_be6b(__p, __n, align_of::<__hash_node_bd3e>());
    }
}

impl allocator_714e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_057e, __n: usize) {
        __libcpp_deallocate_115e(__p, __n, align_of::<__hash_node_057e>());
    }
}

impl allocator_7281 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5af7, __n: usize) {
        __libcpp_deallocate_129b(__p, __n, align_of::<__hash_node_5af7>());
    }
}

impl allocator_c8f4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2387, __n: usize) {
        __libcpp_deallocate_5677(__p, __n, align_of::<__hash_node_2387>());
    }
}

impl allocator_c143 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_c5af, __n: usize) {
        __libcpp_deallocate_2822(__p, __n, align_of::<__hash_node_c5af>());
    }
}

impl allocator_167d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_9a30, __n: usize) {
        __libcpp_deallocate_b606(__p, __n, align_of::<__hash_node_9a30>());
    }
}

impl allocator_0c1e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_65cb, __n: usize) {
        __libcpp_deallocate_dbe1(__p, __n, align_of::<__hash_node_65cb>());
    }
}

impl allocator_560f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_911d, __n: usize) {
        __libcpp_deallocate_524c(__p, __n, align_of::<__hash_node_911d>());
    }
}

impl allocator_1a66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4b0f, __n: usize) {
        __libcpp_deallocate_ed27(__p, __n, align_of::<__hash_node_4b0f>());
    }
}

impl allocator_6c1c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_af08, __n: usize) {
        __libcpp_deallocate_8e1a(__p, __n, align_of::<__hash_node_af08>());
    }
}

impl allocator_03d3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_1443, __n: usize) {
        __libcpp_deallocate_72fe(__p, __n, align_of::<__hash_node_1443>());
    }
}

impl allocator_a617 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_f2e5, __n: usize) {
        __libcpp_deallocate_7cf1(__p, __n, align_of::<__hash_node_f2e5>());
    }
}

impl allocator_2980 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_67c9, __n: usize) {
        __libcpp_deallocate_c1b0(__p, __n, align_of::<__hash_node_67c9>());
    }
}

impl allocator_3b7d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_9117, __n: usize) {
        __libcpp_deallocate_fe60(__p, __n, align_of::<__hash_node_9117>());
    }
}

impl allocator_9227 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_7c43, __n: usize) {
        __libcpp_deallocate_490a(__p, __n, align_of::<__hash_node_7c43>());
    }
}

impl allocator_c3b5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4a94, __n: usize) {
        __libcpp_deallocate_554f(__p, __n, align_of::<__hash_node_4a94>());
    }
}

impl allocator_c69d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_f523, __n: usize) {
        __libcpp_deallocate_bd6d(__p, __n, align_of::<__hash_node_f523>());
    }
}

impl allocator_4ce0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_92b2, __n: usize) {
        __libcpp_deallocate_f6b9(__p, __n, align_of::<__hash_node_92b2>());
    }
}

impl allocator_2c41 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d9d0, __n: usize) {
        __libcpp_deallocate_d60f(__p, __n, align_of::<__hash_node_d9d0>());
    }
}

impl allocator_8da9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_51ec, __n: usize) {
        __libcpp_deallocate_fe6b(__p, __n, align_of::<__hash_node_51ec>());
    }
}

impl allocator_d9d1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d24d, __n: usize) {
        __libcpp_deallocate_76c5(__p, __n, align_of::<__hash_node_d24d>());
    }
}

impl allocator_a5a4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b5c9, __n: usize) {
        __libcpp_deallocate_ef02(__p, __n, align_of::<__hash_node_b5c9>());
    }
}

impl allocator_15da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_4213, __n: usize) {
        __libcpp_deallocate_4a29(__p, __n, align_of::<__hash_node_4213>());
    }
}

impl allocator_4691 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_29fa, __n: usize) {
        __libcpp_deallocate_6e8d(__p, __n, align_of::<__hash_node_29fa>());
    }
}

impl allocator_0b64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_ab28, __n: usize) {
        __libcpp_deallocate_19d2(__p, __n, align_of::<__hash_node_ab28>());
    }
}

impl allocator___hash_node_u32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_u32_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_u32_void_ptr(__p, __n, align_of::<__hash_node_u32_void_ptr>());
    }
}

impl allocator_5811 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_TraceStateObserver_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_01c2(__p, __n, align_of::<__hash_node_TraceStateObserver_ptr_void_ptr>());
    }
}

impl allocator_b665 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_AllocationObserver_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_b90b(__p, __n, align_of::<__hash_node_AllocationObserver_ptr_void_ptr>());
    }
}

impl allocator___hash_node_Builtin_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Builtin_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_Builtin_void_ptr(__p, __n, align_of::<__hash_node_Builtin_void_ptr>());
    }
}

impl allocator_0606 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_CodeEntry_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_ea13(__p, __n, align_of::<__hash_node_CodeEntry_ptr_void_ptr>());
    }
}

impl allocator_7f2f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Handle_HeapObject_void_ptr, __n: usize) {
        __libcpp_deallocate_a320(__p, __n, align_of::<__hash_node_Handle_HeapObject_void_ptr>());
    }
}

impl allocator___hash_node_Isolate_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Isolate_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_Isolate_ptr_void_ptr(__p, __n, align_of::<__hash_node_Isolate_ptr_void_ptr>());
    }
}

impl allocator_3048 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Tagged_HeapObject_void_ptr, __n: usize) {
        __libcpp_deallocate_eadf(__p, __n, align_of::<__hash_node_Tagged_HeapObject_void_ptr>());
    }
}

impl allocator_b8a4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Tagged_NativeContext_void_ptr, __n: usize) {
        __libcpp_deallocate_62ff(__p, __n, align_of::<__hash_node_Tagged_NativeContext_void_ptr>());
    }
}

impl allocator_a487 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Tagged_Object_void_ptr, __n: usize) {
        __libcpp_deallocate_430f(__p, __n, align_of::<__hash_node_Tagged_Object_void_ptr>());
    }
}

impl allocator___hash_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Node_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_Node_ptr_void_ptr(__p, __n, align_of::<__hash_node_Node_ptr_void_ptr>());
    }
}

impl allocator_780a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_NativeModule_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_9dba(__p, __n, align_of::<__hash_node_NativeModule_ptr_void_ptr>());
    }
}

impl allocator_7c32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_CanonicalGroup_void_ptr, __n: usize) {
        __libcpp_deallocate_f7ea(__p, __n, align_of::<__hash_node_CanonicalGroup_void_ptr>());
    }
}

impl allocator_f04b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_CanonicalSingletonGroup_void_ptr, __n: usize) {
        __libcpp_deallocate_8830(__p, __n, align_of::<__hash_node_CanonicalSingletonGroup_void_ptr>());
    }
}

impl allocator_f69e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_WasmCode_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_b23a(__p, __n, align_of::<__hash_node_WasmCode_ptr_void_ptr>());
    }
}

impl allocator___hash_node_WeakPtr_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_WeakPtr_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_WeakPtr_ptr_void_ptr(__p, __n, align_of::<__hash_node_WeakPtr_ptr_void_ptr>());
    }
}

impl allocator___hash_node_String16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_String16_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_String16_void_ptr(__p, __n, align_of::<__hash_node_String16_void_ptr>());
    }
}

impl allocator___hash_node_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_void_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_void_ptr_void_ptr(__p, __n, align_of::<__hash_node_void_ptr_void_ptr>());
    }
}

impl allocator_bea0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_3f41, __n: usize) {
        __libcpp_deallocate_f26f(__p, __n, align_of::<*mut __hash_node_base_3f41>());
    }
}

impl allocator_c328 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e0f6, __n: usize) {
        __libcpp_deallocate_a6f0(__p, __n, align_of::<*mut __hash_node_base_e0f6>());
    }
}

impl allocator_663f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_949c, __n: usize) {
        __libcpp_deallocate_986e(__p, __n, align_of::<*mut __hash_node_base_949c>());
    }
}

impl allocator_8eb3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_86ab, __n: usize) {
        __libcpp_deallocate_b50c(__p, __n, align_of::<*mut __hash_node_base_86ab>());
    }
}

impl allocator_c5f2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ab82, __n: usize) {
        __libcpp_deallocate_3d39(__p, __n, align_of::<*mut __hash_node_base_ab82>());
    }
}

impl allocator_c657 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_ca5f(__p, __n, align_of::<*mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr>());
    }
}

impl allocator_76c8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_i32_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_404a(__p, __n, align_of::<*mut __hash_node_base___hash_node_i32_void_ptr_ptr>());
    }
}

impl allocator_38a7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_72bd, __n: usize) {
        __libcpp_deallocate_6266(__p, __n, align_of::<*mut __hash_node_base_72bd>());
    }
}

impl allocator_1a58 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_afbc, __n: usize) {
        __libcpp_deallocate_ec24(__p, __n, align_of::<*mut __hash_node_base_afbc>());
    }
}

impl allocator_66a3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_736b, __n: usize) {
        __libcpp_deallocate_c2d9(__p, __n, align_of::<*mut __hash_node_base_736b>());
    }
}

impl allocator_04b9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_621a, __n: usize) {
        __libcpp_deallocate_b60d(__p, __n, align_of::<*mut __hash_node_base_621a>());
    }
}

impl allocator_bbb6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4a4c, __n: usize) {
        __libcpp_deallocate_2a32(__p, __n, align_of::<*mut __hash_node_base_4a4c>());
    }
}

impl allocator_57be {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_274b, __n: usize) {
        __libcpp_deallocate_f9b8(__p, __n, align_of::<*mut __hash_node_base_274b>());
    }
}

impl allocator_77cb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_2d7e, __n: usize) {
        __libcpp_deallocate_35b4(__p, __n, align_of::<*mut __hash_node_base_2d7e>());
    }
}

impl allocator_a426 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_347d, __n: usize) {
        __libcpp_deallocate_c9ac(__p, __n, align_of::<*mut __hash_node_base_347d>());
    }
}

impl allocator_2f17 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ce3c, __n: usize) {
        __libcpp_deallocate_9d37(__p, __n, align_of::<*mut __hash_node_base_ce3c>());
    }
}

impl allocator_7734 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_39ca, __n: usize) {
        __libcpp_deallocate_42e6(__p, __n, align_of::<*mut __hash_node_base_39ca>());
    }
}

impl allocator_e87c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d7aa, __n: usize) {
        __libcpp_deallocate_201b(__p, __n, align_of::<*mut __hash_node_base_d7aa>());
    }
}

impl allocator_a191 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_49ad, __n: usize) {
        __libcpp_deallocate_c50f(__p, __n, align_of::<*mut __hash_node_base_49ad>());
    }
}

impl allocator_dbcc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1f8b, __n: usize) {
        __libcpp_deallocate_f555(__p, __n, align_of::<*mut __hash_node_base_1f8b>());
    }
}

impl allocator_19c1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c2fb, __n: usize) {
        __libcpp_deallocate_b5c9(__p, __n, align_of::<*mut __hash_node_base_c2fb>());
    }
}

impl allocator_caf8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8a6b, __n: usize) {
        __libcpp_deallocate_d25b(__p, __n, align_of::<*mut __hash_node_base_8a6b>());
    }
}

impl allocator_d45a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4466, __n: usize) {
        __libcpp_deallocate_50f8(__p, __n, align_of::<*mut __hash_node_base_4466>());
    }
}

impl allocator_2afe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_576a, __n: usize) {
        __libcpp_deallocate_eb8a(__p, __n, align_of::<*mut __hash_node_base_576a>());
    }
}

impl allocator_a3f9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_edbe, __n: usize) {
        __libcpp_deallocate_12ef(__p, __n, align_of::<*mut __hash_node_base_edbe>());
    }
}

impl allocator_1a7a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_3395, __n: usize) {
        __libcpp_deallocate_2466(__p, __n, align_of::<*mut __hash_node_base_3395>());
    }
}

impl allocator_a54f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e8f9, __n: usize) {
        __libcpp_deallocate_9e25(__p, __n, align_of::<*mut __hash_node_base_e8f9>());
    }
}

impl allocator_00d4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4b55, __n: usize) {
        __libcpp_deallocate_41e4(__p, __n, align_of::<*mut __hash_node_base_4b55>());
    }
}

impl allocator_c6fb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8ca3, __n: usize) {
        __libcpp_deallocate_8d35(__p, __n, align_of::<*mut __hash_node_base_8ca3>());
    }
}

impl allocator_0ca1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_197b, __n: usize) {
        __libcpp_deallocate_d897(__p, __n, align_of::<*mut __hash_node_base_197b>());
    }
}

impl allocator_2af8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8610, __n: usize) {
        __libcpp_deallocate_97ab(__p, __n, align_of::<*mut __hash_node_base_8610>());
    }
}

impl allocator_ddb2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7ca1, __n: usize) {
        __libcpp_deallocate_a4b1(__p, __n, align_of::<*mut __hash_node_base_7ca1>());
    }
}

impl allocator_4f1f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a64b, __n: usize) {
        __libcpp_deallocate_a10f(__p, __n, align_of::<*mut __hash_node_base_a64b>());
    }
}

impl allocator_799b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d668, __n: usize) {
        __libcpp_deallocate_c7a5(__p, __n, align_of::<*mut __hash_node_base_d668>());
    }
}

impl allocator_2cc3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b968, __n: usize) {
        __libcpp_deallocate_8ae1(__p, __n, align_of::<*mut __hash_node_base_b968>());
    }
}

impl allocator_ec74 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c47a, __n: usize) {
        __libcpp_deallocate_1598(__p, __n, align_of::<*mut __hash_node_base_c47a>());
    }
}

impl allocator_c89b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_90ec, __n: usize) {
        __libcpp_deallocate_ac02(__p, __n, align_of::<*mut __hash_node_base_90ec>());
    }
}

impl allocator_10ea {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4850, __n: usize) {
        __libcpp_deallocate_a7fd(__p, __n, align_of::<*mut __hash_node_base_4850>());
    }
}

impl allocator_95b2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7ba7, __n: usize) {
        __libcpp_deallocate_fee7(__p, __n, align_of::<*mut __hash_node_base_7ba7>());
    }
}

impl allocator_54d5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e959, __n: usize) {
        __libcpp_deallocate_321a(__p, __n, align_of::<*mut __hash_node_base_e959>());
    }
}

impl allocator_e34e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d268, __n: usize) {
        __libcpp_deallocate_4b5b(__p, __n, align_of::<*mut __hash_node_base_d268>());
    }
}

impl allocator_6d38 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7968, __n: usize) {
        __libcpp_deallocate_8d0c(__p, __n, align_of::<*mut __hash_node_base_7968>());
    }
}

impl allocator_de47 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_fafc, __n: usize) {
        __libcpp_deallocate_a942(__p, __n, align_of::<*mut __hash_node_base_fafc>());
    }
}

impl allocator_fd7d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_075a, __n: usize) {
        __libcpp_deallocate_d5b8(__p, __n, align_of::<*mut __hash_node_base_075a>());
    }
}

impl allocator_7385 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0a34, __n: usize) {
        __libcpp_deallocate_1687(__p, __n, align_of::<*mut __hash_node_base_0a34>());
    }
}

impl allocator_3061 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ecac, __n: usize) {
        __libcpp_deallocate_07d5(__p, __n, align_of::<*mut __hash_node_base_ecac>());
    }
}

impl allocator_9266 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c8c2, __n: usize) {
        __libcpp_deallocate_3f11(__p, __n, align_of::<*mut __hash_node_base_c8c2>());
    }
}

impl allocator_1cec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_3bbe, __n: usize) {
        __libcpp_deallocate_d5ee(__p, __n, align_of::<*mut __hash_node_base_3bbe>());
    }
}

impl allocator_3448 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_fc49, __n: usize) {
        __libcpp_deallocate_f997(__p, __n, align_of::<*mut __hash_node_base_fc49>());
    }
}

impl allocator_0f2b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9739, __n: usize) {
        __libcpp_deallocate_ce1d(__p, __n, align_of::<*mut __hash_node_base_9739>());
    }
}

impl allocator_8ed3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1586, __n: usize) {
        __libcpp_deallocate_8bd3(__p, __n, align_of::<*mut __hash_node_base_1586>());
    }
}

impl allocator_4a7d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_6f96, __n: usize) {
        __libcpp_deallocate_6692(__p, __n, align_of::<*mut __hash_node_base_6f96>());
    }
}

impl allocator_bd28 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0370, __n: usize) {
        __libcpp_deallocate_bc33(__p, __n, align_of::<*mut __hash_node_base_0370>());
    }
}

impl allocator_dc74 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_bd74, __n: usize) {
        __libcpp_deallocate_5741(__p, __n, align_of::<*mut __hash_node_base_bd74>());
    }
}

impl allocator_2d11 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5e1b, __n: usize) {
        __libcpp_deallocate_6e32(__p, __n, align_of::<*mut __hash_node_base_5e1b>());
    }
}

impl allocator_d3ba {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4bd9, __n: usize) {
        __libcpp_deallocate_c27c(__p, __n, align_of::<*mut __hash_node_base_4bd9>());
    }
}

impl allocator_29fc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e528, __n: usize) {
        __libcpp_deallocate_e572(__p, __n, align_of::<*mut __hash_node_base_e528>());
    }
}

impl allocator_0a19 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8385, __n: usize) {
        __libcpp_deallocate_41d9(__p, __n, align_of::<*mut __hash_node_base_8385>());
    }
}

impl allocator_d8fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7b51, __n: usize) {
        __libcpp_deallocate_5db4(__p, __n, align_of::<*mut __hash_node_base_7b51>());
    }
}

impl allocator_4c6d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c782, __n: usize) {
        __libcpp_deallocate_e024(__p, __n, align_of::<*mut __hash_node_base_c782>());
    }
}

impl allocator_9670 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0df2, __n: usize) {
        __libcpp_deallocate_c6d0(__p, __n, align_of::<*mut __hash_node_base_0df2>());
    }
}

impl allocator_9433 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b21d, __n: usize) {
        __libcpp_deallocate_5009(__p, __n, align_of::<*mut __hash_node_base_b21d>());
    }
}

impl allocator_c057 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_3f67, __n: usize) {
        __libcpp_deallocate_8aa1(__p, __n, align_of::<*mut __hash_node_base_3f67>());
    }
}

impl allocator_fba0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a917, __n: usize) {
        __libcpp_deallocate_620b(__p, __n, align_of::<*mut __hash_node_base_a917>());
    }
}

impl allocator_8ed4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1928, __n: usize) {
        __libcpp_deallocate_a2f2(__p, __n, align_of::<*mut __hash_node_base_1928>());
    }
}

impl allocator_b513 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_566a, __n: usize) {
        __libcpp_deallocate_a20e(__p, __n, align_of::<*mut __hash_node_base_566a>());
    }
}

impl allocator_e369 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_187c, __n: usize) {
        __libcpp_deallocate_cf77(__p, __n, align_of::<*mut __hash_node_base_187c>());
    }
}

impl allocator_ac6f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_cd1f, __n: usize) {
        __libcpp_deallocate_b8d2(__p, __n, align_of::<*mut __hash_node_base_cd1f>());
    }
}

impl allocator_e2df {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e199, __n: usize) {
        __libcpp_deallocate_678b(__p, __n, align_of::<*mut __hash_node_base_e199>());
    }
}

impl allocator_bd44 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9d25, __n: usize) {
        __libcpp_deallocate_4973(__p, __n, align_of::<*mut __hash_node_base_9d25>());
    }
}

impl allocator_bea4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_575d, __n: usize) {
        __libcpp_deallocate_685f(__p, __n, align_of::<*mut __hash_node_base_575d>());
    }
}

impl allocator_7a66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_fade, __n: usize) {
        __libcpp_deallocate_66cb(__p, __n, align_of::<*mut __hash_node_base_fade>());
    }
}

impl allocator_b624 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a3bc, __n: usize) {
        __libcpp_deallocate_7946(__p, __n, align_of::<*mut __hash_node_base_a3bc>());
    }
}

impl allocator_b669 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4fd1, __n: usize) {
        __libcpp_deallocate_cb9d(__p, __n, align_of::<*mut __hash_node_base_4fd1>());
    }
}

impl allocator_d07f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9e93, __n: usize) {
        __libcpp_deallocate_3f44(__p, __n, align_of::<*mut __hash_node_base_9e93>());
    }
}

impl allocator_ede4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e1ce, __n: usize) {
        __libcpp_deallocate_d30f(__p, __n, align_of::<*mut __hash_node_base_e1ce>());
    }
}

impl allocator_5ea6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8a54, __n: usize) {
        __libcpp_deallocate_0d7a(__p, __n, align_of::<*mut __hash_node_base_8a54>());
    }
}

impl allocator_e568 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_f02a, __n: usize) {
        __libcpp_deallocate_c41e(__p, __n, align_of::<*mut __hash_node_base_f02a>());
    }
}

impl allocator_bc87 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ef42, __n: usize) {
        __libcpp_deallocate_59ba(__p, __n, align_of::<*mut __hash_node_base_ef42>());
    }
}

impl allocator_72f5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b5af, __n: usize) {
        __libcpp_deallocate_ab6c(__p, __n, align_of::<*mut __hash_node_base_b5af>());
    }
}

impl allocator_dfd2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_812e, __n: usize) {
        __libcpp_deallocate_c7e7(__p, __n, align_of::<*mut __hash_node_base_812e>());
    }
}

impl allocator_f6f4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_751e, __n: usize) {
        __libcpp_deallocate_a811(__p, __n, align_of::<*mut __hash_node_base_751e>());
    }
}

impl allocator_45ef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_12ee, __n: usize) {
        __libcpp_deallocate_ba81(__p, __n, align_of::<*mut __hash_node_base_12ee>());
    }
}

impl allocator_8136 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9eba, __n: usize) {
        __libcpp_deallocate_2ba2(__p, __n, align_of::<*mut __hash_node_base_9eba>());
    }
}

impl allocator_f84f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d106, __n: usize) {
        __libcpp_deallocate_6616(__p, __n, align_of::<*mut __hash_node_base_d106>());
    }
}

impl allocator_d586 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9697, __n: usize) {
        __libcpp_deallocate_ff59(__p, __n, align_of::<*mut __hash_node_base_9697>());
    }
}

impl allocator_d15f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ddde, __n: usize) {
        __libcpp_deallocate_7f0a(__p, __n, align_of::<*mut __hash_node_base_ddde>());
    }
}

impl allocator_35e1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b089, __n: usize) {
        __libcpp_deallocate_70ee(__p, __n, align_of::<*mut __hash_node_base_b089>());
    }
}

impl allocator_2bf7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __Cr___hash_node_base_a514_5a514, __n: usize) {
        __libcpp_deallocate_0dbb(__p, __n, align_of::<*mut __Cr___hash_node_base_a514_5a514>());
    }
}

impl allocator_6d0b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ed8e, __n: usize) {
        __libcpp_deallocate_916e(__p, __n, align_of::<*mut __hash_node_base_ed8e>());
    }
}

impl allocator_0fe3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7111, __n: usize) {
        __libcpp_deallocate_acf3(__p, __n, align_of::<*mut __hash_node_base_7111>());
    }
}

impl allocator_ebf8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_be2e, __n: usize) {
        __libcpp_deallocate_3b9d(__p, __n, align_of::<*mut __hash_node_base_be2e>());
    }
}

impl allocator_d252 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d2f5, __n: usize) {
        __libcpp_deallocate_282b(__p, __n, align_of::<*mut __hash_node_base_d2f5>());
    }
}

impl allocator_fdee {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_215a, __n: usize) {
        __libcpp_deallocate_6fbd(__p, __n, align_of::<*mut __hash_node_base_215a>());
    }
}

impl allocator_927e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0443, __n: usize) {
        __libcpp_deallocate_afc4(__p, __n, align_of::<*mut __hash_node_base_0443>());
    }
}

impl allocator_d0de {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4fdb, __n: usize) {
        __libcpp_deallocate_bb93(__p, __n, align_of::<*mut __hash_node_base_4fdb>());
    }
}

impl allocator_c2a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_eb0c, __n: usize) {
        __libcpp_deallocate_8427(__p, __n, align_of::<*mut __hash_node_base_eb0c>());
    }
}

impl allocator_e0e1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ad8e, __n: usize) {
        __libcpp_deallocate_2164(__p, __n, align_of::<*mut __hash_node_base_ad8e>());
    }
}

impl allocator_dfca {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_6428, __n: usize) {
        __libcpp_deallocate_1405(__p, __n, align_of::<*mut __hash_node_base_6428>());
    }
}

impl allocator_fda1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5c7a, __n: usize) {
        __libcpp_deallocate_b0db(__p, __n, align_of::<*mut __hash_node_base_5c7a>());
    }
}

impl allocator_3bd6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e612, __n: usize) {
        __libcpp_deallocate_ca90(__p, __n, align_of::<*mut __hash_node_base_e612>());
    }
}

impl allocator_cf3e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_44e6, __n: usize) {
        __libcpp_deallocate_a9f0(__p, __n, align_of::<*mut __hash_node_base_44e6>());
    }
}

impl allocator_e2d1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_46a5, __n: usize) {
        __libcpp_deallocate_e31e(__p, __n, align_of::<*mut __hash_node_base_46a5>());
    }
}

impl allocator_7469 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e37f, __n: usize) {
        __libcpp_deallocate_6ca9(__p, __n, align_of::<*mut __hash_node_base_e37f>());
    }
}

impl allocator_64b0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_bc70, __n: usize) {
        __libcpp_deallocate_e7f1(__p, __n, align_of::<*mut __hash_node_base_bc70>());
    }
}

impl allocator_272b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a2c4, __n: usize) {
        __libcpp_deallocate_77ba(__p, __n, align_of::<*mut __hash_node_base_a2c4>());
    }
}

impl allocator_30ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_279e, __n: usize) {
        __libcpp_deallocate_2dd9(__p, __n, align_of::<*mut __hash_node_base_279e>());
    }
}

impl allocator_805f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_fb85, __n: usize) {
        __libcpp_deallocate_cd1c(__p, __n, align_of::<*mut __hash_node_base_fb85>());
    }
}

impl allocator_f01d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __Cr___hash_node_base_a514_fa514, __n: usize) {
        __libcpp_deallocate_dd28(__p, __n, align_of::<*mut __Cr___hash_node_base_a514_fa514>());
    }
}

impl allocator_9c61 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_03cf, __n: usize) {
        __libcpp_deallocate_4f3f(__p, __n, align_of::<*mut __hash_node_base_03cf>());
    }
}

impl allocator_0842 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a809, __n: usize) {
        __libcpp_deallocate_a9cb(__p, __n, align_of::<*mut __hash_node_base_a809>());
    }
}

impl allocator_dfdc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_de23, __n: usize) {
        __libcpp_deallocate_3eac(__p, __n, align_of::<*mut __hash_node_base_de23>());
    }
}

impl allocator_3095 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base___hash_node_string_void_ptr_pt_658f5(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_1fc7(__p, __n, align_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    }
}

impl allocator_d839 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_f5a9(__p, __n, align_of::<*mut __hash_node_base___hash_node_u32_void_ptr_ptr>());
    }
}

impl allocator_9245 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_f4a0, __n: usize) {
        __libcpp_deallocate_7b92(__p, __n, align_of::<*mut __hash_node_base_f4a0>());
    }
}

impl allocator_a7e9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b790, __n: usize) {
        __libcpp_deallocate_f199(__p, __n, align_of::<*mut __hash_node_base_b790>());
    }
}

impl allocator_27c8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_25e5(__p, __n, align_of::<*mut __hash_node_base___hash_node_Builtin_void_ptr_ptr>());
    }
}

impl allocator_d505 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_336e, __n: usize) {
        __libcpp_deallocate_1fbe(__p, __n, align_of::<*mut __hash_node_base_336e>());
    }
}

impl allocator_356a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_28e0, __n: usize) {
        __libcpp_deallocate_7602(__p, __n, align_of::<*mut __hash_node_base_28e0>());
    }
}

impl allocator_d88c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_bf86, __n: usize) {
        __libcpp_deallocate_4f4b(__p, __n, align_of::<*mut __hash_node_base_bf86>());
    }
}

impl allocator_2acd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4a58, __n: usize) {
        __libcpp_deallocate_908e(__p, __n, align_of::<*mut __hash_node_base_4a58>());
    }
}

impl allocator_7c94 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5474, __n: usize) {
        __libcpp_deallocate_7816(__p, __n, align_of::<*mut __hash_node_base_5474>());
    }
}

impl allocator_fbc0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_222c, __n: usize) {
        __libcpp_deallocate_f67a(__p, __n, align_of::<*mut __hash_node_base_222c>());
    }
}

impl allocator_4864 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4974, __n: usize) {
        __libcpp_deallocate_6ee1(__p, __n, align_of::<*mut __hash_node_base_4974>());
    }
}

impl allocator_e44b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_91b8, __n: usize) {
        __libcpp_deallocate_0fb3(__p, __n, align_of::<*mut __hash_node_base_91b8>());
    }
}

impl allocator_e4be {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_50f7, __n: usize) {
        __libcpp_deallocate_2eb6(__p, __n, align_of::<*mut __hash_node_base_50f7>());
    }
}

impl allocator_39ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ce89, __n: usize) {
        __libcpp_deallocate_4065(__p, __n, align_of::<*mut __hash_node_base_ce89>());
    }
}

impl allocator_e5cf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c0bd, __n: usize) {
        __libcpp_deallocate_a7f0(__p, __n, align_of::<*mut __hash_node_base_c0bd>());
    }
}

impl allocator_442a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4589, __n: usize) {
        __libcpp_deallocate_bcc4(__p, __n, align_of::<*mut __hash_node_base_4589>());
    }
}

impl allocator_daaa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c07d, __n: usize) {
        __libcpp_deallocate_bf2c(__p, __n, align_of::<*mut __hash_node_base_c07d>());
    }
}

impl allocator_949e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5dc5, __n: usize) {
        __libcpp_deallocate_4a3d(__p, __n, align_of::<*mut __hash_node_base_5dc5>());
    }
}

impl allocator_0473 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_d1f4, __n: usize) {
        __libcpp_deallocate_9592(__p, __n, align_of::<__list_node_d1f4>());
    }
}

impl allocator_c752 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_2e71, __n: usize) {
        __libcpp_deallocate_a766(__p, __n, align_of::<__list_node_2e71>());
    }
}

impl allocator___list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_Request_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_Request_void_ptr(__p, __n, align_of::<__list_node_Request_void_ptr>());
    }
}

impl allocator_8fdb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_EntryBuilder_void_ptr, __n: usize) {
        __libcpp_deallocate_b3b9(__p, __n, align_of::<__list_node_EntryBuilder_void_ptr>());
    }
}

impl allocator_0fb7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __map_const_iterator_c9b9, __n: usize) {
        __libcpp_deallocate_d696(__p, __n, align_of::<__map_const_iterator_c9b9>());
    }
}

impl allocator_1fb8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __map_const_iterator_2e1c, __n: usize) {
        __libcpp_deallocate_4412(__p, __n, align_of::<__map_const_iterator_2e1c>());
    }
}

impl allocator_50cb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_bool_allocator_bool, __n: usize) {
        __libcpp_deallocate_be4b(__p, __n, align_of::<__shared_ptr_emplace_bool_allocator_bool>());
    }
}

impl allocator_b354 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_dbc6, __n: usize) {
        __libcpp_deallocate_7afc(__p, __n, align_of::<__shared_ptr_emplace_dbc6>());
    }
}

impl allocator_f154 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_d581, __n: usize) {
        __libcpp_deallocate_7df4(__p, __n, align_of::<__shared_ptr_emplace_d581>());
    }
}

impl allocator_44fc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_string_allocator_string, __n: usize) {
        __libcpp_deallocate_28c3(__p, __n, align_of::<__shared_ptr_emplace_string_allocator_string>());
    }
}

impl allocator_3f30 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
        __n: usize,
    ) {
        __libcpp_deallocate_dfdb(__p, __n, align_of::<__shared_ptr_emplace_vector_u8_allocator_vector_u8>());
    }
}

impl allocator_2e0e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_vector_Chunk_ad4f, __n: usize) {
        __libcpp_deallocate_00fc(__p, __n, align_of::<__shared_ptr_emplace_vector_Chunk_ad4f>());
    }
}

impl allocator_c614 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_vector_Chunk_26cb, __n: usize) {
        __libcpp_deallocate_15c7(__p, __n, align_of::<__shared_ptr_emplace_vector_Chunk_26cb>());
    }
}

impl allocator_a978 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_vector_Chunk_fc5d, __n: usize) {
        __libcpp_deallocate_2546(__p, __n, align_of::<__shared_ptr_emplace_vector_Chunk_fc5d>());
    }
}

impl allocator_f76d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_vector_Chunk_bdc7, __n: usize) {
        __libcpp_deallocate_4a38(__p, __n, align_of::<__shared_ptr_emplace_vector_Chunk_bdc7>());
    }
}

impl allocator_ef09 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Global_Value_b758, __n: usize) {
        __libcpp_deallocate_9f1e(__p, __n, align_of::<__shared_ptr_emplace_Global_Value_b758>());
    }
}

impl allocator_c63d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Resolver_allocator_Resolver, __n: usize) {
        __libcpp_deallocate_de80(__p, __n, align_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    }
}

impl allocator_997b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_WasmStreaming_68c6, __n: usize) {
        __libcpp_deallocate_4152(__p, __n, align_of::<__shared_ptr_emplace_WasmStreaming_68c6>());
    }
}

impl allocator_e998 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_19cc, __n: usize) {
        __libcpp_deallocate_15a3(__p, __n, align_of::<__shared_ptr_emplace_19cc>());
    }
}

impl allocator_843f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_8159, __n: usize) {
        __libcpp_deallocate_60f2(__p, __n, align_of::<__shared_ptr_emplace_8159>());
    }
}

impl allocator_ec29 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_c0e1, __n: usize) {
        __libcpp_deallocate_31f1(__p, __n, align_of::<__shared_ptr_emplace_c0e1>());
    }
}

impl allocator_a7c2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_35ca, __n: usize) {
        __libcpp_deallocate_cd02(__p, __n, align_of::<__shared_ptr_emplace_35ca>());
    }
}

impl allocator_cfcd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_8f17, __n: usize) {
        __libcpp_deallocate_b56b(__p, __n, align_of::<__shared_ptr_emplace_8f17>());
    }
}

impl allocator_877d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_00d4, __n: usize) {
        __libcpp_deallocate_2945(__p, __n, align_of::<__shared_ptr_emplace_00d4>());
    }
}

impl allocator_c998 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Counters_allocator_Counters, __n: usize) {
        __libcpp_deallocate_c135(__p, __n, align_of::<__shared_ptr_emplace_Counters_allocator_Counters>());
    }
}

impl allocator_511a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_05e3, __n: usize) {
        __libcpp_deallocate_e992(__p, __n, align_of::<__shared_ptr_emplace_05e3>());
    }
}

impl allocator_02c1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_0df9, __n: usize) {
        __libcpp_deallocate_0121(__p, __n, align_of::<__shared_ptr_emplace_0df9>());
    }
}

impl allocator_e2d2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_52b4, __n: usize) {
        __libcpp_deallocate_4d66(__p, __n, align_of::<__shared_ptr_emplace_52b4>());
    }
}

impl allocator_7e11 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_3dd8, __n: usize) {
        __libcpp_deallocate_8b8a(__p, __n, align_of::<__shared_ptr_emplace_3dd8>());
    }
}

impl allocator_6eef {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
        __n: usize,
    ) {
        __libcpp_deallocate_3536(__p, __n, align_of::<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper>());
    }
}

impl allocator_76a3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Recorder_allocator_Recorder, __n: usize) {
        __libcpp_deallocate_0329(__p, __n, align_of::<__shared_ptr_emplace_Recorder_allocator_Recorder>());
    }
}

impl allocator_d242 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_3784, __n: usize) {
        __libcpp_deallocate_55ab(__p, __n, align_of::<__shared_ptr_emplace_3784>());
    }
}

impl allocator_6724 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_SectionBuffer_f433, __n: usize) {
        __libcpp_deallocate_7c45(__p, __n, align_of::<__shared_ptr_emplace_SectionBuffer_f433>());
    }
}

impl allocator_511b {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
        __n: usize,
    ) {
        __libcpp_deallocate_9d2e(__p, __n, align_of::<__shared_ptr_emplace_WasmModule_allocator_WasmModule>());
    }
}

impl allocator_f236 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_65ea, __n: usize) {
        __libcpp_deallocate_3241(__p, __n, align_of::<__shared_ptr_emplace_65ea>());
    }
}

impl allocator_5b0f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_9d0a, __n: usize) {
        __libcpp_deallocate_023d(__p, __n, align_of::<__shared_ptr_emplace_9d0a>());
    }
}

impl allocator_c25c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_ecb4, __n: usize) {
        __libcpp_deallocate_5a1b(__p, __n, align_of::<__shared_ptr_emplace_ecb4>());
    }
}

impl allocator_5f48 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_DefaultJobState_f6ca, __n: usize) {
        __libcpp_deallocate_a884(__p, __n, align_of::<__shared_ptr_emplace_DefaultJobState_f6ca>());
    }
}

impl allocator_813b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_2614, __n: usize) {
        __libcpp_deallocate_ad9b(__p, __n, align_of::<__shared_ptr_emplace_2614>());
    }
}

impl allocator_d93c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_InjectedScript_02af, __n: usize) {
        __libcpp_deallocate_29e3(__p, __n, align_of::<__shared_ptr_emplace_InjectedScript_02af>());
    }
}

impl allocator_2c5c {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
        __n: usize,
    ) {
        __libcpp_deallocate_3bee(__p, __n, align_of::<__shared_ptr_emplace_StackFrame_allocator_StackFrame>());
    }
}

impl allocator_9dd9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_6989, __n: usize) {
        __libcpp_deallocate_6176(__p, __n, align_of::<__shared_ptr_emplace_6989>());
    }
}

impl allocator_3911 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_AsyncCallbacks_4194, __n: usize) {
        __libcpp_deallocate_706a(__p, __n, align_of::<__shared_ptr_emplace_AsyncCallbacks_4194>());
    }
}

impl allocator_e46d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_i8_ptr_822f, __n: usize) {
        __libcpp_deallocate_1520(__p, __n, align_of::<__shared_ptr_pointer_i8_ptr_822f>());
    }
}

impl allocator_3ea8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_62d0, __n: usize) {
        __libcpp_deallocate_57db(__p, __n, align_of::<__shared_ptr_pointer_62d0>());
    }
}

impl allocator_4de5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_0a70, __n: usize) {
        __libcpp_deallocate_149a(__p, __n, align_of::<__shared_ptr_pointer_0a70>());
    }
}

impl allocator_89ea {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Collator_ptr_0828, __n: usize) {
        __libcpp_deallocate_be5e(__p, __n, align_of::<__shared_ptr_pointer_Collator_ptr_0828>());
    }
}

impl allocator_6789 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_71ef, __n: usize) {
        __libcpp_deallocate_7d95(__p, __n, align_of::<__shared_ptr_pointer_71ef>());
    }
}

impl allocator_001f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_a244, __n: usize) {
        __libcpp_deallocate_07e9(__p, __n, align_of::<__shared_ptr_pointer_a244>());
    }
}

impl allocator_938f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Locale_ptr_4ded, __n: usize) {
        __libcpp_deallocate_0e0d(__p, __n, align_of::<__shared_ptr_pointer_Locale_ptr_4ded>());
    }
}

impl allocator_458f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_9833, __n: usize) {
        __libcpp_deallocate_3ec4(__p, __n, align_of::<__shared_ptr_pointer_9833>());
    }
}

impl allocator_80f3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_8991, __n: usize) {
        __libcpp_deallocate_a1bc(__p, __n, align_of::<__shared_ptr_pointer_8991>());
    }
}

impl allocator_3e03 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_vector_u8_ptr_2732, __n: usize) {
        __libcpp_deallocate_b861(__p, __n, align_of::<__shared_ptr_pointer_vector_u8_ptr_2732>());
    }
}

impl allocator_acff {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Duration_ptr_5809, __n: usize) {
        __libcpp_deallocate_6abc(__p, __n, align_of::<__shared_ptr_pointer_Duration_ptr_5809>());
    }
}

impl allocator_260d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Instant_ptr_822d, __n: usize) {
        __libcpp_deallocate_83b3(__p, __n, align_of::<__shared_ptr_pointer_Instant_ptr_822d>());
    }
}

impl allocator_72ba {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_PlainDate_ptr_93a6, __n: usize) {
        __libcpp_deallocate_6510(__p, __n, align_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>());
    }
}

impl allocator_52fd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_7b24, __n: usize) {
        __libcpp_deallocate_7497(__p, __n, align_of::<__shared_ptr_pointer_7b24>());
    }
}

impl allocator_3977 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_d801, __n: usize) {
        __libcpp_deallocate_7f4c(__p, __n, align_of::<__shared_ptr_pointer_d801>());
    }
}

impl allocator_2d08 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_PlainTime_ptr_8013, __n: usize) {
        __libcpp_deallocate_023f(__p, __n, align_of::<__shared_ptr_pointer_PlainTime_ptr_8013>());
    }
}

impl allocator_cd3d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_97fc, __n: usize) {
        __libcpp_deallocate_2721(__p, __n, align_of::<__shared_ptr_pointer_97fc>());
    }
}

impl allocator_f3dd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_2e3b, __n: usize) {
        __libcpp_deallocate_717b(__p, __n, align_of::<__shared_ptr_pointer_2e3b>());
    }
}

impl allocator_3511 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_91e1, __n: usize) {
        __libcpp_deallocate_ed89(__p, __n, align_of::<__shared_ptr_pointer_91e1>());
    }
}

impl allocator_f19d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_3e14, __n: usize) {
        __libcpp_deallocate_6a8e(__p, __n, align_of::<__shared_ptr_pointer_3e14>());
    }
}

impl allocator_f2ee {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f, __n: usize) {
        __libcpp_deallocate_29ce(__p, __n, align_of::<__shared_ptr_pointer_BackingStore_ptr_3c1f>());
    }
}

impl allocator_7189 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_099a, __n: usize) {
        __libcpp_deallocate_8f8b(__p, __n, align_of::<__shared_ptr_pointer_099a>());
    }
}

impl allocator_0f39 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Coverage_ptr_c6c3, __n: usize) {
        __libcpp_deallocate_b840(__p, __n, align_of::<__shared_ptr_pointer_Coverage_ptr_c6c3>());
    }
}

impl allocator_1af6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f6b5, __n: usize) {
        __libcpp_deallocate_c8fe(__p, __n, align_of::<__shared_ptr_pointer_f6b5>());
    }
}

impl allocator_218a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_ac3c, __n: usize) {
        __libcpp_deallocate_3bb4(__p, __n, align_of::<__shared_ptr_pointer_ac3c>());
    }
}

impl allocator_9f32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b, __n: usize) {
        __libcpp_deallocate_7297(__p, __n, align_of::<__shared_ptr_pointer_JSHeapBroker_ptr_856b>());
    }
}

impl allocator_1299 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_FastApiData_ptr_b585, __n: usize) {
        __libcpp_deallocate_8bb4(__p, __n, align_of::<__shared_ptr_pointer_FastApiData_ptr_b585>());
    }
}

impl allocator_8e02 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4, __n: usize) {
        __libcpp_deallocate_f204(__p, __n, align_of::<__shared_ptr_pointer_NativeModule_ptr_a4b4>());
    }
}

impl allocator_0a25 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5c71, __n: usize) {
        __libcpp_deallocate_fe79(__p, __n, align_of::<__shared_ptr_pointer_5c71>());
    }
}

impl allocator_80f8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_32eb, __n: usize) {
        __libcpp_deallocate_1b11(__p, __n, align_of::<__shared_ptr_pointer_32eb>());
    }
}

impl allocator_a000 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_3555, __n: usize) {
        __libcpp_deallocate_cb11(__p, __n, align_of::<__shared_ptr_pointer_3555>());
    }
}

impl allocator_4172 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_42e5, __n: usize) {
        __libcpp_deallocate_cab6(__p, __n, align_of::<__shared_ptr_pointer_42e5>());
    }
}

impl allocator_13a6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_001c, __n: usize) {
        __libcpp_deallocate_2b0e(__p, __n, align_of::<__shared_ptr_pointer_001c>());
    }
}

impl allocator_a0d3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_c37f, __n: usize) {
        __libcpp_deallocate_0b5d(__p, __n, align_of::<__shared_ptr_pointer_c37f>());
    }
}

impl allocator_0c3e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_ecfa, __n: usize) {
        __libcpp_deallocate_512a(__p, __n, align_of::<__shared_ptr_pointer_ecfa>());
    }
}

impl allocator_6145 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_7016, __n: usize) {
        __libcpp_deallocate_5690(__p, __n, align_of::<__shared_ptr_pointer_7016>());
    }
}

impl allocator_fe69 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d, __n: usize) {
        __libcpp_deallocate_4d06(__p, __n, align_of::<__shared_ptr_pointer_CancelToken_ptr_aa3d>());
    }
}

impl allocator_9e5e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_8da1, __n: usize) {
        __libcpp_deallocate_7806(__p, __n, align_of::<__shared_ptr_pointer_8da1>());
    }
}

impl allocator_679e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_d3b9, __n: usize) {
        __libcpp_deallocate_5e23(__p, __n, align_of::<__shared_ptr_pointer_d3b9>());
    }
}

impl allocator___state_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __state_i8, __n: usize) {
        __libcpp_deallocate___state_i8_ptr(__p, __n, align_of::<*mut __state_i8>());
    }
}

impl allocator___state_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __state_i8, __n: usize) {
        __libcpp_deallocate___state_i8(__p, __n, align_of::<__state_i8>());
    }
}

impl allocator___tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_u16_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_u16_void_ptr(__p, __n, align_of::<__tree_node_u16_void_ptr>());
    }
}

impl allocator_c189 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_const_MemoryChunk_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_9084(__p, __n, align_of::<__tree_node_const_MemoryChunk_ptr_void_ptr>());
    }
}

impl allocator_8d01 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_HeapObjectHeader_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_9b84(__p, __n, align_of::<__tree_node_HeapObjectHeader_ptr_void_ptr>());
    }
}

impl allocator_9dc1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_WeakCallbackItem_void_ptr, __n: usize) {
        __libcpp_deallocate_05af(__p, __n, align_of::<__tree_node_WeakCallbackItem_void_ptr>());
    }
}

impl allocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_i32_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_i32_void_ptr(__p, __n, align_of::<__tree_node_i32_void_ptr>());
    }
}

impl allocator_37d1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1f21, __n: usize) {
        __libcpp_deallocate_c0aa(__p, __n, align_of::<__tree_node_1f21>());
    }
}

impl allocator_dbf3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8e2d, __n: usize) {
        __libcpp_deallocate_34bc(__p, __n, align_of::<__tree_node_8e2d>());
    }
}

impl allocator_bc9b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b1f7, __n: usize) {
        __libcpp_deallocate_bc67(__p, __n, align_of::<__tree_node_b1f7>());
    }
}

impl allocator_8101 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_a66a, __n: usize) {
        __libcpp_deallocate_7a24(__p, __n, align_of::<__tree_node_a66a>());
    }
}

impl allocator_6e7e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d3eb, __n: usize) {
        __libcpp_deallocate_fd56(__p, __n, align_of::<__tree_node_d3eb>());
    }
}

impl allocator_9b8b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_cc8f, __n: usize) {
        __libcpp_deallocate_4688(__p, __n, align_of::<__tree_node_cc8f>());
    }
}

impl allocator_dba3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_i32_i32_void_ptr, __n: usize) {
        __libcpp_deallocate_d2b7(__p, __n, align_of::<__tree_node___value_type_i32_i32_void_ptr>());
    }
}

impl allocator_5c84 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_84b9, __n: usize) {
        __libcpp_deallocate_f269(__p, __n, align_of::<__tree_node_84b9>());
    }
}

impl allocator_0574 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_11e7, __n: usize) {
        __libcpp_deallocate_797b(__p, __n, align_of::<__tree_node_11e7>());
    }
}

impl allocator_e916 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6134, __n: usize) {
        __libcpp_deallocate_c94a(__p, __n, align_of::<__tree_node_6134>());
    }
}

impl allocator_d91d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f713, __n: usize) {
        __libcpp_deallocate_3dbc(__p, __n, align_of::<__tree_node_f713>());
    }
}

impl allocator_13fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1ad7, __n: usize) {
        __libcpp_deallocate_6482(__p, __n, align_of::<__tree_node_1ad7>());
    }
}

impl allocator_b817 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_9c0f, __n: usize) {
        __libcpp_deallocate_2551(__p, __n, align_of::<__tree_node_9c0f>());
    }
}

impl allocator_147c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_05fb, __n: usize) {
        __libcpp_deallocate_eb61(__p, __n, align_of::<__tree_node_05fb>());
    }
}

impl allocator_c2e5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b17c, __n: usize) {
        __libcpp_deallocate_0338(__p, __n, align_of::<__tree_node_b17c>());
    }
}

impl allocator_55cf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_7b5e, __n: usize) {
        __libcpp_deallocate_b8c5(__p, __n, align_of::<__tree_node_7b5e>());
    }
}

impl allocator_954f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8aee, __n: usize) {
        __libcpp_deallocate_4dcd(__p, __n, align_of::<__tree_node_8aee>());
    }
}

impl allocator_9b4d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3008, __n: usize) {
        __libcpp_deallocate_4bc5(__p, __n, align_of::<__tree_node_3008>());
    }
}

impl allocator_ce6d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b63b, __n: usize) {
        __libcpp_deallocate_d01c(__p, __n, align_of::<__tree_node_b63b>());
    }
}

impl allocator_3c13 {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_7f6d_ptr_usize_23bc8(
        this: *mut Self,
        __p: *mut __tree_node_7f6d,
        __n: usize,
    ) {
        __libcpp_deallocate_e378(__p, __n, align_of::<__tree_node_7f6d>());
    }
}

impl allocator_ecf5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_dafc, __n: usize) {
        __libcpp_deallocate_63b0(__p, __n, align_of::<__tree_node_dafc>());
    }
}

impl allocator_54da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_efc7, __n: usize) {
        __libcpp_deallocate_7514(__p, __n, align_of::<__tree_node_efc7>());
    }
}

impl allocator_beea {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8f77, __n: usize) {
        __libcpp_deallocate_ac89(__p, __n, align_of::<__tree_node_8f77>());
    }
}

impl allocator_28b7 {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_2ade_ptr_usize_4e312(
        this: *mut Self,
        __p: *mut __tree_node_2ade,
        __n: usize,
    ) {
        __libcpp_deallocate_9eca(__p, __n, align_of::<__tree_node_2ade>());
    }
}

impl allocator_c6d6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8b9f, __n: usize) {
        __libcpp_deallocate_0fd4(__p, __n, align_of::<__tree_node_8b9f>());
    }
}

impl allocator_f909 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_a0cb, __n: usize) {
        __libcpp_deallocate_3d5d(__p, __n, align_of::<__tree_node_a0cb>());
    }
}

impl allocator_45f1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_u8_u8_void_ptr, __n: usize) {
        __libcpp_deallocate_d0c7(__p, __n, align_of::<__tree_node___value_type_u8_u8_void_ptr>());
    }
}

impl allocator_6c41 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_u32_i32_void_ptr, __n: usize) {
        __libcpp_deallocate_fcf8(__p, __n, align_of::<__tree_node___value_type_u32_i32_void_ptr>());
    }
}

impl allocator_56ca {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_u32_string_void_ptr, __n: usize) {
        __libcpp_deallocate_1089(__p, __n, align_of::<__tree_node___value_type_u32_string_void_ptr>());
    }
}

impl allocator_5ca6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0184, __n: usize) {
        __libcpp_deallocate_b7a5(__p, __n, align_of::<__tree_node_0184>());
    }
}

impl allocator_01d3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_9f1a, __n: usize) {
        __libcpp_deallocate_5e4b(__p, __n, align_of::<__tree_node_9f1a>());
    }
}

impl allocator_db2c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0f1e, __n: usize) {
        __libcpp_deallocate_c20f(__p, __n, align_of::<__tree_node_0f1e>());
    }
}

impl allocator_cae8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_u32_u32_void_ptr, __n: usize) {
        __libcpp_deallocate_2db5(__p, __n, align_of::<__tree_node___value_type_u32_u32_void_ptr>());
    }
}

impl allocator_4deb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6a12, __n: usize) {
        __libcpp_deallocate_6505(__p, __n, align_of::<__tree_node_6a12>());
    }
}

impl allocator_0769 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_fa79, __n: usize) {
        __libcpp_deallocate_3e52(__p, __n, align_of::<__tree_node_fa79>());
    }
}

impl allocator_dbf7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e1ab, __n: usize) {
        __libcpp_deallocate_98ef(__p, __n, align_of::<__tree_node_e1ab>());
    }
}

impl allocator_91f0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_usize_i32_void_ptr, __n: usize) {
        __libcpp_deallocate_6e91(__p, __n, align_of::<__tree_node___value_type_usize_i32_void_ptr>());
    }
}

impl allocator_ac0c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_9cf2, __n: usize) {
        __libcpp_deallocate_3132(__p, __n, align_of::<__tree_node_9cf2>());
    }
}

impl allocator_306a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_43a7, __n: usize) {
        __libcpp_deallocate_9cd2(__p, __n, align_of::<__tree_node_43a7>());
    }
}

impl allocator_1124 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f73a, __n: usize) {
        __libcpp_deallocate_7b22(__p, __n, align_of::<__tree_node_f73a>());
    }
}

impl allocator_ba2d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_usize_u32_void_ptr, __n: usize) {
        __libcpp_deallocate_5933(__p, __n, align_of::<__tree_node___value_type_usize_u32_void_ptr>());
    }
}

impl allocator_ef52 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_5714, __n: usize) {
        __libcpp_deallocate_6a00(__p, __n, align_of::<__tree_node_5714>());
    }
}

impl allocator_78d2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_66eb, __n: usize) {
        __libcpp_deallocate_1ef4(__p, __n, align_of::<__tree_node_66eb>());
    }
}

impl allocator_e2db {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b2bc, __n: usize) {
        __libcpp_deallocate_ccdb(__p, __n, align_of::<__tree_node_b2bc>());
    }
}

impl allocator_ec9d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_c255, __n: usize) {
        __libcpp_deallocate_0ac5(__p, __n, align_of::<__tree_node_c255>());
    }
}

impl allocator_0694 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_77c2, __n: usize) {
        __libcpp_deallocate_ed81(__p, __n, align_of::<__tree_node_77c2>());
    }
}

impl allocator_f4fb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_81d7, __n: usize) {
        __libcpp_deallocate_31d3(__p, __n, align_of::<__tree_node_81d7>());
    }
}

impl allocator_8ddb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_adf4, __n: usize) {
        __libcpp_deallocate_60f1(__p, __n, align_of::<__tree_node_adf4>());
    }
}

impl allocator_e05c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_eb0c, __n: usize) {
        __libcpp_deallocate_93d4(__p, __n, align_of::<__tree_node_eb0c>());
    }
}

impl allocator_4857 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_651f, __n: usize) {
        __libcpp_deallocate_9c76(__p, __n, align_of::<__tree_node_651f>());
    }
}

impl allocator_cfb5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_73f1, __n: usize) {
        __libcpp_deallocate_b210(__p, __n, align_of::<__tree_node_73f1>());
    }
}

impl allocator_4905 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3428, __n: usize) {
        __libcpp_deallocate_60bd(__p, __n, align_of::<__tree_node_3428>());
    }
}

impl allocator_05a9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_bd7b, __n: usize) {
        __libcpp_deallocate_f1ac(__p, __n, align_of::<__tree_node_bd7b>());
    }
}

impl allocator_07bc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_97bc, __n: usize) {
        __libcpp_deallocate_ae39(__p, __n, align_of::<__tree_node_97bc>());
    }
}

impl allocator_6265 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_bc6c, __n: usize) {
        __libcpp_deallocate_75a3(__p, __n, align_of::<__tree_node_bc6c>());
    }
}

impl allocator_a825 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d314, __n: usize) {
        __libcpp_deallocate_5b81(__p, __n, align_of::<__tree_node_d314>());
    }
}

impl allocator_61fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e851, __n: usize) {
        __libcpp_deallocate_fc76(__p, __n, align_of::<__tree_node_e851>());
    }
}

impl allocator_c646 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b6a4, __n: usize) {
        __libcpp_deallocate_46f0(__p, __n, align_of::<__tree_node_b6a4>());
    }
}

impl allocator_5b81 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_2b94, __n: usize) {
        __libcpp_deallocate_c906(__p, __n, align_of::<__tree_node_2b94>());
    }
}

impl allocator_aefc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3e1f, __n: usize) {
        __libcpp_deallocate_41da(__p, __n, align_of::<__tree_node_3e1f>());
    }
}

impl allocator_b5f8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_020e, __n: usize) {
        __libcpp_deallocate_dbd3(__p, __n, align_of::<__tree_node_020e>());
    }
}

impl allocator_c137 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_shared_ptr_NativeModule_void_ptr, __n: usize) {
        __libcpp_deallocate_8f7e(__p, __n, align_of::<__tree_node_shared_ptr_NativeModule_void_ptr>());
    }
}

impl allocator___tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_string_void_ptr_ptr_usize_8020d(
        this: *mut Self,
        __p: *mut __tree_node_string_void_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate___tree_node_string_void_ptr(__p, __n, align_of::<__tree_node_string_void_ptr>());
    }
}

impl allocator___tree_node_string_view_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_string_view_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_string_view_void_ptr(__p, __n, align_of::<__tree_node_string_view_void_ptr>());
    }
}

impl allocator___tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_u32_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_u32_void_ptr(__p, __n, align_of::<__tree_node_u32_void_ptr>());
    }
}

impl allocator___tree_node_usize_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_usize_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_usize_void_ptr(__p, __n, align_of::<__tree_node_usize_void_ptr>());
    }
}

impl allocator_67ed {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_AddressRegion_void_ptr, __n: usize) {
        __libcpp_deallocate_8c63(__p, __n, align_of::<__tree_node_AddressRegion_void_ptr>());
    }
}

impl allocator___tree_node_Builtin_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Builtin_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Builtin_void_ptr(__p, __n, align_of::<__tree_node_Builtin_void_ptr>());
    }
}

impl allocator_b93c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_ElementsKind_void_ptr, __n: usize) {
        __libcpp_deallocate_96ba(__p, __n, align_of::<__tree_node_ElementsKind_void_ptr>());
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_b2efe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___tree_node_Segment_void_ptr_06d8a, __n: usize) {
        __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_6f872(
            __p,
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_06d8a>(),
        );
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_3c81a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___tree_node_Segment_void_ptr_b157e, __n: usize) {
        __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_ae15b(
            __p,
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_b157e>(),
        );
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_0acc6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___tree_node_Segment_void_ptr_9b7e3, __n: usize) {
        __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_751fa(
            __p,
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_9b7e3>(),
        );
    }
}

impl __Cr_allocator___tree_node_Segment_void_ptr_d9026 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___tree_node_Segment_void_ptr_0e26b, __n: usize) {
        __Cr___libcpp_deallocate___tree_node_Segment_void_ptr___tree_node_Segment_void_ptr_ptr___element_coun_9c399(
            __p,
            __n,
            align_of::<__Cr___tree_node_Segment_void_ptr_0e26b>(),
        );
    }
}

impl allocator_ac82 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Tagged_AccessorPair_void_ptr, __n: usize) {
        __libcpp_deallocate_a7f7(__p, __n, align_of::<__tree_node_Tagged_AccessorPair_void_ptr>());
    }
}

impl allocator_b5d0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Variable_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_2d51(__p, __n, align_of::<__tree_node_Variable_ptr_void_ptr>());
    }
}

impl allocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Node_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Node_ptr_void_ptr(__p, __n, align_of::<__tree_node_Node_ptr_void_ptr>());
    }
}

impl allocator___tree_node_RpoNumber_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_RpoNumber_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_RpoNumber_void_ptr(__p, __n, align_of::<__tree_node_RpoNumber_void_ptr>());
    }
}

impl allocator_38c6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_BasicBlock_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_e59f(__p, __n, align_of::<__tree_node_BasicBlock_ptr_void_ptr>());
    }
}

impl allocator___tree_node_String16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_String16_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_String16_void_ptr(__p, __n, align_of::<__tree_node_String16_void_ptr>());
    }
}

impl allocator___tree_node_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_void_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_void_ptr_void_ptr(__p, __n, align_of::<__tree_node_void_ptr_void_ptr>());
    }
}

impl allocator_csub_match {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut csub_match, __n: usize) {
        __libcpp_deallocate_csub_match(__p, __n, align_of::<csub_match>());
    }
}

impl allocator_pair_i8_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i8_i8, __n: usize) {
        __libcpp_deallocate_pair_i8_i8(__p, __n, align_of::<pair_i8_i8>());
    }
}

impl allocator_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_const_i8_ptr_i32, __n: usize) {
        __libcpp_deallocate_pair_const_i8_ptr_i32(__p, __n, align_of::<pair_const_i8_ptr_i32>());
    }
}

impl allocator_8dc3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_const_PhiOp_ptr_const_OpIndex, __n: usize) {
        __libcpp_deallocate_2fde(__p, __n, align_of::<pair_const_PhiOp_ptr_const_OpIndex>());
    }
}

impl allocator_1e21 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_const_void_ptr_const_void_ptr, __n: usize) {
        __libcpp_deallocate_0f7f(__p, __n, align_of::<pair_const_void_ptr_const_void_ptr>());
    }
}

impl allocator_pair_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_i32, __n: usize) {
        __libcpp_deallocate_pair_i32_i32(__p, __n, align_of::<pair_i32_i32>());
    }
}

impl allocator_pair_i32_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_usize, __n: usize) {
        __libcpp_deallocate_pair_i32_usize(__p, __n, align_of::<pair_i32_usize>());
    }
}

impl allocator_pair_i32_Label_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_Label_ptr, __n: usize) {
        __libcpp_deallocate_pair_i32_Label_ptr(__p, __n, align_of::<pair_i32_Label_ptr>());
    }
}

impl allocator_pair_i32_ValueNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_ValueNode_ptr, __n: usize) {
        __libcpp_deallocate_pair_i32_ValueNode_ptr(__p, __n, align_of::<pair_i32_ValueNode_ptr>());
    }
}

impl allocator_pair_i32_String16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_String16, __n: usize) {
        __libcpp_deallocate_pair_i32_String16(__p, __n, align_of::<pair_i32_String16>());
    }
}

impl allocator_pair_i32_V8StackTraceId_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut pair_i32_V8StackTraceId, __n: usize) {
        __libcpp_deallocate_pair_i32_V8StackTraceId_ptr(__p, __n, align_of::<*mut pair_i32_V8StackTraceId>());
    }
}

impl allocator_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_i32_V8StackTraceId, __n: usize) {
        __libcpp_deallocate_pair_i32_V8StackTraceId(__p, __n, align_of::<pair_i32_V8StackTraceId>());
    }
}

impl allocator_c62f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_9527, __n: usize) {
        __libcpp_deallocate_69ea(__p, __n, align_of::<pair_9527>());
    }
}

impl allocator_f648 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_shared_ptr_NativeModule_bool, __n: usize) {
        __libcpp_deallocate_97a1(__p, __n, align_of::<pair_shared_ptr_NativeModule_bool>());
    }
}

impl allocator_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_span_const_u8_span_const_u8, __n: usize) {
        __libcpp_deallocate_pair_span_const_u8_span_const_u8(__p, __n, align_of::<pair_span_const_u8_span_const_u8>());
    }
}

impl allocator_93ac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_span_const_u8_f2cd, __n: usize) {
        __libcpp_deallocate_6af4(__p, __n, align_of::<pair_span_const_u8_f2cd>());
    }
}

impl allocator_pair_string_f64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_f64, __n: usize) {
        __libcpp_deallocate_pair_string_f64(__p, __n, align_of::<pair_string_f64>());
    }
}

impl allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_pair_string_string_ptr_usize_8045c(
        this: *mut Self,
        __p: *mut pair_string_string,
        __n: usize,
    ) {
        __libcpp_deallocate_pair_string_string(__p, __n, align_of::<pair_string_string>());
    }
}

impl allocator_pair_u32_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_u8, __n: usize) {
        __libcpp_deallocate_pair_u32_u8(__p, __n, align_of::<pair_u32_u8>());
    }
}

impl allocator_pair_u32_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_u32, __n: usize) {
        __libcpp_deallocate_pair_u32_u32(__p, __n, align_of::<pair_u32_u32>());
    }
}

impl allocator_pair_u32_CallTargetVector {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_CallTargetVector, __n: usize) {
        __libcpp_deallocate_pair_u32_CallTargetVector(__p, __n, align_of::<pair_u32_CallTargetVector>());
    }
}

impl __Cr_allocator_pair_u32_UnresolvedForwardRef_48d90 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_pair_u32_UnresolvedForwardRef_55b09, __n: usize) {
        __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_7fe8e(
            __p,
            __n,
            align_of::<__Cr_pair_u32_UnresolvedForwardRef_55b09>(),
        );
    }
}

impl __Cr_allocator_pair_u32_UnresolvedForwardRef_116c6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_pair_u32_UnresolvedForwardRef_a616e, __n: usize) {
        __Cr___libcpp_deallocate_pair_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ptr___element_cou_e01e7(
            __p,
            __n,
            align_of::<__Cr_pair_u32_UnresolvedForwardRef_a616e>(),
        );
    }
}

impl allocator_pair_u32_WellKnownImport {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_WellKnownImport, __n: usize) {
        __libcpp_deallocate_pair_u32_WellKnownImport(__p, __n, align_of::<pair_u32_WellKnownImport>());
    }
}

impl __Cr_allocator_pair_fn_void_ptr_ae888 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_pair_fn_void_ptr_0232b, __n: usize) {
        __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_94801(
            __p,
            __n,
            align_of::<__Cr_pair_fn_void_ptr_0232b>(),
        );
    }
}

impl allocator_pair_usize_const_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_usize_const_i8_ptr, __n: usize) {
        __libcpp_deallocate_pair_usize_const_i8_ptr(__p, __n, align_of::<pair_usize_const_i8_ptr>());
    }
}

impl allocator_pair_usize_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_usize_u32, __n: usize) {
        __libcpp_deallocate_pair_usize_u32(__p, __n, align_of::<pair_usize_u32>());
    }
}

impl allocator_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut pair_usize_usize, __n: usize) {
        __libcpp_deallocate_pair_usize_usize_ptr(__p, __n, align_of::<*mut pair_usize_usize>());
    }
}

impl allocator_pair_usize_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_usize_usize, __n: usize) {
        __libcpp_deallocate_pair_usize_usize(__p, __n, align_of::<pair_usize_usize>());
    }
}

impl allocator_pair_usize_NormalPage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_usize_NormalPage_ptr, __n: usize) {
        __libcpp_deallocate_pair_usize_NormalPage_ptr(__p, __n, align_of::<pair_usize_NormalPage_ptr>());
    }
}

impl allocator_pair_Global_Context_const_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Global_Context_const_i8_ptr, __n: usize) {
        __libcpp_deallocate_pair_Global_Context_const_i8_ptr(__p, __n, align_of::<pair_Global_Context_const_i8_ptr>());
    }
}

impl allocator_pair_JSDispatchHandle_u16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_JSDispatchHandle_u16, __n: usize) {
        __libcpp_deallocate_pair_JSDispatchHandle_u16(__p, __n, align_of::<pair_JSDispatchHandle_u16>());
    }
}

impl allocator_a281 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Node_ptr_PendingPhantomCallback, __n: usize) {
        __libcpp_deallocate_fabb(__p, __n, align_of::<pair_Node_ptr_PendingPhantomCallback>());
    }
}

impl allocator_3b7b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_41d9, __n: usize) {
        __libcpp_deallocate_b938(__p, __n, align_of::<pair_41d9>());
    }
}

impl allocator_pair_Handle_Object_Handle_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Handle_Object_Handle_Object, __n: usize) {
        __libcpp_deallocate_pair_Handle_Object_Handle_Object(__p, __n, align_of::<pair_Handle_Object_Handle_Object>());
    }
}

impl allocator_70da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_a11d, __n: usize) {
        __libcpp_deallocate_07a2(__p, __n, align_of::<pair_a11d>());
    }
}

impl allocator_49d4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Handle_String__Handle_Object, __n: usize) {
        __libcpp_deallocate_3b65(__p, __n, align_of::<pair_Handle_String__Handle_Object>());
    }
}

impl allocator_pair_InstanceType_MapRef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_InstanceType_MapRef, __n: usize) {
        __libcpp_deallocate_pair_InstanceType_MapRef(__p, __n, align_of::<pair_InstanceType_MapRef>());
    }
}

impl allocator_e81d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Literal_ptr_f5fa, __n: usize) {
        __libcpp_deallocate_a20f(__p, __n, align_of::<pair_Literal_ptr_f5fa>());
    }
}

impl allocator_fdf7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Literal_ptr_7e99, __n: usize) {
        __libcpp_deallocate_275b(__p, __n, align_of::<pair_Literal_ptr_7e99>());
    }
}

impl allocator_9892 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_ParallelWorkItem_MutablePage_ptr, __n: usize) {
        __libcpp_deallocate_d6d0(__p, __n, align_of::<pair_ParallelWorkItem_MutablePage_ptr>());
    }
}

impl allocator_pair_Tagged_String__i32_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut pair_Tagged_String__i32, __n: usize) {
        __libcpp_deallocate_pair_Tagged_String__i32_ptr(__p, __n, align_of::<*mut pair_Tagged_String__i32>());
    }
}

impl allocator_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Tagged_String__i32, __n: usize) {
        __libcpp_deallocate_pair_Tagged_String__i32(__p, __n, align_of::<pair_Tagged_String__i32>());
    }
}

impl allocator_pair_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Variable_ptr_Variable_ptr, __n: usize) {
        __libcpp_deallocate_pair_Variable_ptr_Variable_ptr(__p, __n, align_of::<pair_Variable_ptr_Variable_ptr>());
    }
}

impl allocator_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_VariableProxy_ptr_i32, __n: usize) {
        __libcpp_deallocate_pair_VariableProxy_ptr_i32(__p, __n, align_of::<pair_VariableProxy_ptr_i32>());
    }
}

impl allocator_de5c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut pair_Nestability_unique_ptr_Task, __n: usize) {
        __libcpp_deallocate_7898(__p, __n, align_of::<*mut pair_Nestability_unique_ptr_Task>());
    }
}

impl allocator_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Nestability_unique_ptr_Task, __n: usize) {
        __libcpp_deallocate_pair_Nestability_unique_ptr_Task(__p, __n, align_of::<pair_Nestability_unique_ptr_Task>());
    }
}

impl allocator_772a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_String16_5977, __n: usize) {
        __libcpp_deallocate_8d33(__p, __n, align_of::<pair_String16_5977>());
    }
}

impl __Cr_allocator_pair_fn_void_ptr_c5b6e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_pair_fn_void_ptr_b2c61, __n: usize) {
        __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_af0e9(
            __p,
            __n,
            align_of::<__Cr_pair_fn_void_ptr_b2c61>(),
        );
    }
}

impl allocator_pair_fn_void_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __Cr_pair_fn_void_ptr_77475, __n: usize) {
        __libcpp_deallocate_pair_fn_void_ptr_ptr(__p, __n, align_of::<*mut __Cr_pair_fn_void_ptr_77475>());
    }
}

impl __Cr_allocator_pair_fn_void_ptr_54781 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_pair_fn_void_ptr_77475, __n: usize) {
        __Cr___libcpp_deallocate_pair_fn_void_ptr_pair_fn_void_ptr_ptr___element_count_usize_53_6ea28(
            __p,
            __n,
            align_of::<__Cr_pair_fn_void_ptr_77475>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_BackingStore_65a1d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_BackingStore_e6e27, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_8ed84(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_BackingStore_e6e27>(),
        );
    }
}

impl allocator_shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_Global_Value, __n: usize) {
        __libcpp_deallocate_shared_ptr_Global_Value(__p, __n, align_of::<shared_ptr_Global_Value>());
    }
}

impl __Cr_allocator_shared_ptr_BackingStore_47487 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_BackingStore_908c5, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr___element_count_usi_9973f(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_BackingStore_908c5>(),
        );
    }
}

impl allocator_shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_NativeModule, __n: usize) {
        __libcpp_deallocate_shared_ptr_NativeModule(__p, __n, align_of::<shared_ptr_NativeModule>());
    }
}

impl allocator_shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_SectionBuffer, __n: usize) {
        __libcpp_deallocate_shared_ptr_SectionBuffer(__p, __n, align_of::<shared_ptr_SectionBuffer>());
    }
}

impl allocator_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_AsyncStackTrace, __n: usize) {
        __libcpp_deallocate_shared_ptr_AsyncStackTrace(__p, __n, align_of::<shared_ptr_AsyncStackTrace>());
    }
}

impl allocator_shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_StackFrame, __n: usize) {
        __libcpp_deallocate_shared_ptr_StackFrame(__p, __n, align_of::<shared_ptr_StackFrame>());
    }
}

impl allocator_shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_V8DebuggerScript, __n: usize) {
        __libcpp_deallocate_shared_ptr_V8DebuggerScript(__p, __n, align_of::<shared_ptr_V8DebuggerScript>());
    }
}

impl allocator_span_const_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut span_const_i8, __n: usize) {
        __libcpp_deallocate_span_const_i8(__p, __n, align_of::<span_const_i8>());
    }
}

impl allocator_ssub_match {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ssub_match, __n: usize) {
        __libcpp_deallocate_ssub_match(__p, __n, align_of::<ssub_match>());
    }
}

impl allocator_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_string_ptr_usize_6e6aa(this: *mut Self, __p: *mut string, __n: usize) {
        __libcpp_deallocate_string(__p, __n, align_of::<string>());
    }
}

impl allocator_string_view {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut string_view, __n: usize) {
        __libcpp_deallocate_string_view(__p, __n, align_of::<string_view>());
    }
}

impl allocator_thread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut thread, __n: usize) {
        __libcpp_deallocate_thread(__p, __n, align_of::<thread>());
    }
}

impl allocator_9b49 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_const_i8_ptr_601b, __n: usize) {
        __libcpp_deallocate_bdc4(__p, __n, align_of::<tuple_const_i8_ptr_601b>());
    }
}

impl allocator_47f1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_const_i8_ptr_0dbc, __n: usize) {
        __libcpp_deallocate_a9da(__p, __n, align_of::<tuple_const_i8_ptr_0dbc>());
    }
}

impl allocator_tuple_u32_u32_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_u32_u32_u32, __n: usize) {
        __libcpp_deallocate_tuple_u32_u32_u32(__p, __n, align_of::<tuple_u32_u32_u32>());
    }
}

impl allocator_tuple_Flag_ptr_Flag_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_Flag_ptr_Flag_ptr, __n: usize) {
        __libcpp_deallocate_tuple_Flag_ptr_Flag_ptr(__p, __n, align_of::<tuple_Flag_ptr_Flag_ptr>());
    }
}

impl allocator_7958 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_Tagged_HeapObject_SlotType_usize, __n: usize) {
        __libcpp_deallocate_990f(__p, __n, align_of::<tuple_Tagged_HeapObject_SlotType_usize>());
    }
}

impl allocator_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_i8_array, __n: usize) {
        __libcpp_deallocate_unique_ptr_i8_array(__p, __n, align_of::<unique_ptr_i8_array>());
    }
}

impl allocator_unique_ptr_CustomSpaceBase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CustomSpaceBase, __n: usize) {
        __libcpp_deallocate_unique_ptr_CustomSpaceBase(__p, __n, align_of::<unique_ptr_CustomSpaceBase>());
    }
}

impl allocator_unique_ptr_BaseSpace {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_BaseSpace, __n: usize) {
        __libcpp_deallocate_unique_ptr_BaseSpace(__p, __n, align_of::<unique_ptr_BaseSpace>());
    }
}

impl allocator_8015 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_array_PersistentNode_256, __n: usize) {
        __libcpp_deallocate_078d(__p, __n, align_of::<unique_ptr_array_PersistentNode_256>());
    }
}

impl allocator_unique_ptr_Node {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Node, __n: usize) {
        __libcpp_deallocate_unique_ptr_Node(__p, __n, align_of::<unique_ptr_Node>());
    }
}

impl allocator_unique_ptr_IdleTask_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut unique_ptr_IdleTask, __n: usize) {
        __libcpp_deallocate_unique_ptr_IdleTask_ptr(__p, __n, align_of::<*mut unique_ptr_IdleTask>());
    }
}

impl allocator_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_IdleTask, __n: usize) {
        __libcpp_deallocate_unique_ptr_IdleTask(__p, __n, align_of::<unique_ptr_IdleTask>());
    }
}

impl allocator_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __Cr_unique_ptr_Task_abff1, __n: usize) {
        __libcpp_deallocate_unique_ptr_Task_ptr(__p, __n, align_of::<*mut __Cr_unique_ptr_Task_abff1>());
    }
}

impl allocator_unique_ptr_Task {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_Task_abff1, __n: usize) {
        __libcpp_deallocate_unique_ptr_Task(__p, __n, align_of::<__Cr_unique_ptr_Task_abff1>());
    }
}

impl allocator_unique_ptr_ParallelItem {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ParallelItem, __n: usize) {
        __libcpp_deallocate_unique_ptr_ParallelItem(__p, __n, align_of::<unique_ptr_ParallelItem>());
    }
}

impl allocator_unique_ptr_TaskState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_TaskState, __n: usize) {
        __libcpp_deallocate_unique_ptr_TaskState(__p, __n, align_of::<unique_ptr_TaskState>());
    }
}

impl allocator_unique_ptr_CpuProfile {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CpuProfile, __n: usize) {
        __libcpp_deallocate_unique_ptr_CpuProfile(__p, __n, align_of::<unique_ptr_CpuProfile>());
    }
}

impl allocator_unique_ptr_Evacuator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Evacuator, __n: usize) {
        __libcpp_deallocate_unique_ptr_Evacuator(__p, __n, align_of::<unique_ptr_Evacuator>());
    }
}

impl allocator_unique_ptr_HeapSnapshot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_HeapSnapshot, __n: usize) {
        __libcpp_deallocate_unique_ptr_HeapSnapshot(__p, __n, align_of::<unique_ptr_HeapSnapshot>());
    }
}

impl allocator_unique_ptr_Scavenger {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Scavenger, __n: usize) {
        __libcpp_deallocate_unique_ptr_Scavenger(__p, __n, align_of::<unique_ptr_Scavenger>());
    }
}

impl allocator_unique_ptr_BlockVector {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_BlockVector, __n: usize) {
        __libcpp_deallocate_unique_ptr_BlockVector(__p, __n, align_of::<unique_ptr_BlockVector>());
    }
}

impl allocator_9a7d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut unique_ptr_TurbofanCompilationJob, __n: usize) {
        __libcpp_deallocate_ad17(__p, __n, align_of::<*mut unique_ptr_TurbofanCompilationJob>());
    }
}

impl allocator_8103 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_TurbofanCompilationJob, __n: usize) {
        __libcpp_deallocate_0bb9(__p, __n, align_of::<unique_ptr_TurbofanCompilationJob>());
    }
}

impl allocator_unique_ptr_UpdatingItem {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_UpdatingItem, __n: usize) {
        __libcpp_deallocate_unique_ptr_UpdatingItem(__p, __n, align_of::<unique_ptr_UpdatingItem>());
    }
}

impl allocator_unique_ptr_DelayedEventBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut unique_ptr_DelayedEventBase, __n: usize) {
        __libcpp_deallocate_unique_ptr_DelayedEventBase_ptr(__p, __n, align_of::<*mut unique_ptr_DelayedEventBase>());
    }
}

impl allocator_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_DelayedEventBase, __n: usize) {
        __libcpp_deallocate_unique_ptr_DelayedEventBase(__p, __n, align_of::<unique_ptr_DelayedEventBase>());
    }
}

impl allocator_unique_ptr_QueueImpl {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_QueueImpl, __n: usize) {
        __libcpp_deallocate_unique_ptr_QueueImpl(__p, __n, align_of::<unique_ptr_QueueImpl>());
    }
}

impl allocator_unique_ptr_AsyncCompileJob {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_AsyncCompileJob, __n: usize) {
        __libcpp_deallocate_unique_ptr_AsyncCompileJob(__p, __n, align_of::<unique_ptr_AsyncCompileJob>());
    }
}

impl allocator_2dfd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CompilationEventCallback, __n: usize) {
        __libcpp_deallocate_1d93(__p, __n, align_of::<unique_ptr_CompilationEventCallback>());
    }
}

impl allocator_unique_ptr_StackMemory {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_StackMemory, __n: usize) {
        __libcpp_deallocate_unique_ptr_StackMemory(__p, __n, align_of::<unique_ptr_StackMemory>());
    }
}

impl allocator_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_WasmCode, __n: usize) {
        __libcpp_deallocate_unique_ptr_WasmCode(__p, __n, align_of::<unique_ptr_WasmCode>());
    }
}

impl allocator_unique_ptr_WorkerThread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_WorkerThread, __n: usize) {
        __libcpp_deallocate_unique_ptr_WorkerThread(__p, __n, align_of::<unique_ptr_WorkerThread>());
    }
}

impl allocator_unique_ptr_TraceBufferChunk {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_TraceBufferChunk, __n: usize) {
        __libcpp_deallocate_unique_ptr_TraceBufferChunk(__p, __n, align_of::<unique_ptr_TraceBufferChunk>());
    }
}

impl allocator_unique_ptr_V8ConsoleMessage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut unique_ptr_V8ConsoleMessage, __n: usize) {
        __libcpp_deallocate_unique_ptr_V8ConsoleMessage_ptr(__p, __n, align_of::<*mut unique_ptr_V8ConsoleMessage>());
    }
}

impl allocator_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_V8ConsoleMessage, __n: usize) {
        __libcpp_deallocate_unique_ptr_V8ConsoleMessage(__p, __n, align_of::<unique_ptr_V8ConsoleMessage>());
    }
}

impl allocator_unique_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_V8DebuggerScript, __n: usize) {
        __libcpp_deallocate_unique_ptr_V8DebuggerScript(__p, __n, align_of::<unique_ptr_V8DebuggerScript>());
    }
}

impl allocator_unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Inspectable, __n: usize) {
        __libcpp_deallocate_unique_ptr_Inspectable(__p, __n, align_of::<unique_ptr_Inspectable>());
    }
}

impl __Cr_allocator_unique_ptr_SearchMatch_33610 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_SearchMatch_25ae3, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_fbd36(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_SearchMatch_25ae3>(),
        );
    }
}

impl allocator_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_BreakLocation, __n: usize) {
        __libcpp_deallocate_unique_ptr_BreakLocation(__p, __n, align_of::<unique_ptr_BreakLocation>());
    }
}

impl __Cr_allocator_unique_ptr_CallFrame_5d0d1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_CallFrame_bd9ae, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__ac730(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_CallFrame_bd9ae>(),
        );
    }
}

impl allocator_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_DebugSymbols, __n: usize) {
        __libcpp_deallocate_unique_ptr_DebugSymbols(__p, __n, align_of::<unique_ptr_DebugSymbols>());
    }
}

impl allocator_unique_ptr_Location {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Location, __n: usize) {
        __libcpp_deallocate_unique_ptr_Location(__p, __n, align_of::<unique_ptr_Location>());
    }
}

impl allocator_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_LocationRange, __n: usize) {
        __libcpp_deallocate_unique_ptr_LocationRange(__p, __n, align_of::<unique_ptr_LocationRange>());
    }
}

impl allocator_unique_ptr_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ResolvedBreakpoint, __n: usize) {
        __libcpp_deallocate_unique_ptr_ResolvedBreakpoint(__p, __n, align_of::<unique_ptr_ResolvedBreakpoint>());
    }
}

impl allocator_unique_ptr_Scope {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Scope, __n: usize) {
        __libcpp_deallocate_unique_ptr_Scope(__p, __n, align_of::<unique_ptr_Scope>());
    }
}

impl allocator_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ScriptPosition, __n: usize) {
        __libcpp_deallocate_unique_ptr_ScriptPosition(__p, __n, align_of::<unique_ptr_ScriptPosition>());
    }
}

impl __Cr_allocator_unique_ptr_SearchMatch_4d78a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_SearchMatch_f5056, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_SearchMatch_unique_ptr_SearchMatch_ptr___element_count_usiz_5b65c(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_SearchMatch_f5056>(),
        );
    }
}

impl allocator_3177 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CollectGarbageCallback, __n: usize) {
        __libcpp_deallocate_03bb(__p, __n, align_of::<unique_ptr_CollectGarbageCallback>());
    }
}

impl allocator_1e5e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SamplingHeapProfileNode, __n: usize) {
        __libcpp_deallocate_b50b(__p, __n, align_of::<unique_ptr_SamplingHeapProfileNode>());
    }
}

impl allocator_9153 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SamplingHeapProfileSample, __n: usize) {
        __libcpp_deallocate_597f(__p, __n, align_of::<unique_ptr_SamplingHeapProfileSample>());
    }
}

impl allocator_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CoverageRange, __n: usize) {
        __libcpp_deallocate_unique_ptr_CoverageRange(__p, __n, align_of::<unique_ptr_CoverageRange>());
    }
}

impl allocator_unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_FunctionCoverage, __n: usize) {
        __libcpp_deallocate_unique_ptr_FunctionCoverage(__p, __n, align_of::<unique_ptr_FunctionCoverage>());
    }
}

impl allocator_unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_PositionTickInfo, __n: usize) {
        __libcpp_deallocate_unique_ptr_PositionTickInfo(__p, __n, align_of::<unique_ptr_PositionTickInfo>());
    }
}

impl allocator_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ProfileNode, __n: usize) {
        __libcpp_deallocate_unique_ptr_ProfileNode(__p, __n, align_of::<unique_ptr_ProfileNode>());
    }
}

impl allocator_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ScriptCoverage, __n: usize) {
        __libcpp_deallocate_unique_ptr_ScriptCoverage(__p, __n, align_of::<unique_ptr_ScriptCoverage>());
    }
}

impl allocator_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CallArgument, __n: usize) {
        __libcpp_deallocate_unique_ptr_CallArgument(__p, __n, align_of::<unique_ptr_CallArgument>());
    }
}

impl __Cr_allocator_unique_ptr_CallFrame_f9716 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_CallFrame_2b440, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_CallFrame_unique_ptr_CallFrame_ptr___element_count_usize__8fe6a(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_CallFrame_2b440>(),
        );
    }
}

impl allocator_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_EntryPreview, __n: usize) {
        __libcpp_deallocate_unique_ptr_EntryPreview(__p, __n, align_of::<unique_ptr_EntryPreview>());
    }
}

impl allocator_c117 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_InternalPropertyDescriptor, __n: usize) {
        __libcpp_deallocate_eb7a(__p, __n, align_of::<unique_ptr_InternalPropertyDescriptor>());
    }
}

impl allocator_f636 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_PrivatePropertyDescriptor, __n: usize) {
        __libcpp_deallocate_9e6f(__p, __n, align_of::<unique_ptr_PrivatePropertyDescriptor>());
    }
}

impl allocator_unique_ptr_PropertyDescriptor {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65, __n: usize) {
        __libcpp_deallocate_unique_ptr_PropertyDescriptor(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_PropertyDescriptor_dfb65>(),
        );
    }
}

impl allocator_unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_PropertyPreview, __n: usize) {
        __libcpp_deallocate_unique_ptr_PropertyPreview(__p, __n, align_of::<unique_ptr_PropertyPreview>());
    }
}

impl allocator_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_RemoteObject_46b3c, __n: usize) {
        __libcpp_deallocate_unique_ptr_RemoteObject(__p, __n, align_of::<__Cr_unique_ptr_RemoteObject_46b3c>());
    }
}

impl __Cr_allocator_unique_ptr_Domain_955a0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_Domain_c2cac, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_6d073(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_Domain_c2cac>(),
        );
    }
}

impl __Cr_allocator_unique_ptr_Domain_d0fea {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_unique_ptr_Domain_886c1, __n: usize) {
        __Cr___libcpp_deallocate_unique_ptr_Domain_unique_ptr_Domain_ptr___element_count_usize_53_3365a(
            __p,
            __n,
            align_of::<__Cr_unique_ptr_Domain_886c1>(),
        );
    }
}

impl allocator_unique_ptr_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Value, __n: usize) {
        __libcpp_deallocate_unique_ptr_Value(__p, __n, align_of::<unique_ptr_Value>());
    }
}

impl allocator_5d48 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unordered_map_9342, __n: usize) {
        __libcpp_deallocate_ce71(__p, __n, align_of::<unordered_map_9342>());
    }
}

impl allocator_d52f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_HistogramUpdate_4b84, __n: usize) {
        __libcpp_deallocate_c0ca(__p, __n, align_of::<variant_HistogramUpdate_4b84>());
    }
}

impl allocator_vector_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_u8, __n: usize) {
        __libcpp_deallocate_vector_u8(__p, __n, align_of::<vector_u8>());
    }
}

impl allocator_vector_u16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_vector_u16_afb8d, __n: usize) {
        __libcpp_deallocate_vector_u16(__p, __n, align_of::<__Cr_vector_u16_afb8d>());
    }
}

impl allocator_vector_Part {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Part, __n: usize) {
        __libcpp_deallocate_vector_Part(__p, __n, align_of::<vector_Part>());
    }
}

impl allocator_vector_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_vector_Node_ptr_6063a, __n: usize) {
        __libcpp_deallocate_vector_Node_ptr(__p, __n, align_of::<__Cr_vector_Node_ptr_6063a>());
    }
}

impl allocator_vector_DeserializationUnit_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut vector_DeserializationUnit, __n: usize) {
        __libcpp_deallocate_vector_DeserializationUnit_ptr(__p, __n, align_of::<*mut vector_DeserializationUnit>());
    }
}

impl allocator_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_DeserializationUnit, __n: usize) {
        __libcpp_deallocate_vector_DeserializationUnit(__p, __n, align_of::<vector_DeserializationUnit>());
    }
}

impl allocator_vector_ValueType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_ValueType, __n: usize) {
        __libcpp_deallocate_vector_ValueType(__p, __n, align_of::<vector_ValueType>());
    }
}

impl allocator_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut weak_ptr_NativeModule, __n: usize) {
        __libcpp_deallocate_weak_ptr_NativeModule(__p, __n, align_of::<weak_ptr_NativeModule>());
    }
}

impl allocator_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut u8, __n: usize) {
        __libcpp_deallocate_u8(__p, __n, align_of::<u8>());
    }
}

impl allocator_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut u32, __n: usize) {
        __libcpp_deallocate_u32(__p, __n, align_of::<u32>());
    }
}

impl allocator_usize_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut usize, __n: usize) {
        __libcpp_deallocate_usize_ptr(__p, __n, align_of::<*mut usize>());
    }
}

impl allocator_usize {
    #[inline]
    pub unsafe fn __Cr_deallocate_usize_ptr_usize_e158a(this: *mut Self, __p: *mut usize, __n: usize) {
        __libcpp_deallocate_usize(__p, __n, align_of::<usize>());
    }
}

impl __Cr_allocator_u16_52d2b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut u16, __n: usize) {
        __Cr___libcpp_deallocate_u16_u16_ptr___element_count_usize_53_8c98f(__p, __n, align_of::<u16>());
    }
}

impl allocator_Allocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AllocationProfile_Allocation, __n: usize) {
        __libcpp_deallocate_Allocation(__p, __n, align_of::<AllocationProfile_Allocation>());
    }
}

impl __Cr_allocator_Node_ptr_1afdd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut AllocationProfile_Node, __n: usize) {
        __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_390d2(
            __p,
            __n,
            align_of::<*mut AllocationProfile_Node>(),
        );
    }
}

impl allocator_Node {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AllocationProfile_Node, __n: usize) {
        __libcpp_deallocate_Node(__p, __n, align_of::<AllocationProfile_Node>());
    }
}

impl allocator_Sample {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AllocationProfile_Sample, __n: usize) {
        __libcpp_deallocate_Sample(__p, __n, align_of::<AllocationProfile_Sample>());
    }
}

impl allocator_CompiledWasmModule {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CompiledWasmModule, __n: usize) {
        __libcpp_deallocate_CompiledWasmModule(__p, __n, align_of::<CompiledWasmModule>());
    }
}

impl allocator_CpuProfileDeoptFrame {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CpuProfileDeoptFrame, __n: usize) {
        __libcpp_deallocate_CpuProfileDeoptFrame(__p, __n, align_of::<CpuProfileDeoptFrame>());
    }
}

impl allocator_CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CpuProfileDeoptInfo, __n: usize) {
        __libcpp_deallocate_CpuProfileDeoptInfo(__p, __n, align_of::<CpuProfileDeoptInfo>());
    }
}

impl allocator_LineTick {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CpuProfileNode_LineTick, __n: usize) {
        __libcpp_deallocate_LineTick(__p, __n, align_of::<CpuProfileNode_LineTick>());
    }
}

impl allocator_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_ArrayBuffer, __n: usize) {
        __libcpp_deallocate_Global_ArrayBuffer(__p, __n, align_of::<Global_ArrayBuffer>());
    }
}

impl allocator_Global_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_Object, __n: usize) {
        __libcpp_deallocate_Global_Object(__p, __n, align_of::<Global_Object>());
    }
}

impl allocator_Global_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_String_, __n: usize) {
        __libcpp_deallocate_Global_String_(__p, __n, align_of::<Global_String_>());
    }
}

impl allocator_Global_Script {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut v8_Global_Script_12db9, __n: usize) {
        __libcpp_deallocate_Global_Script(__p, __n, align_of::<v8_Global_Script_12db9>());
    }
}

impl allocator_HeapStatsUpdate {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapStatsUpdate, __n: usize) {
        __libcpp_deallocate_HeapStatsUpdate(__p, __n, align_of::<HeapStatsUpdate>());
    }
}

impl allocator_UseCounterFeature {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Isolate_UseCounterFeature, __n: usize) {
        __libcpp_deallocate_UseCounterFeature(__p, __n, align_of::<Isolate_UseCounterFeature>());
    }
}

impl allocator_line_info_t {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JitCodeEvent_line_info_t, __n: usize) {
        __libcpp_deallocate_line_info_t(__p, __n, align_of::<JitCodeEvent_line_info_t>());
    }
}

impl allocator_Local_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Local_Value, __n: usize) {
        __libcpp_deallocate_Local_Value(__p, __n, align_of::<Local_Value>());
    }
}

impl allocator_MemoryRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryRange, __n: usize) {
        __libcpp_deallocate_MemoryRange(__p, __n, align_of::<MemoryRange>());
    }
}

impl __Cr_allocator_Chunk_3b87f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_12d4f(
            __p,
            __n,
            align_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>(),
        );
    }
}

impl allocator_StartupData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StartupData, __n: usize) {
        __libcpp_deallocate_StartupData(__p, __n, align_of::<StartupData>());
    }
}

impl allocator_AddressRegion {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AddressRegion, __n: usize) {
        __libcpp_deallocate_AddressRegion(__p, __n, align_of::<AddressRegion>());
    }
}

impl allocator_f53f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DiscriminatedUnion_f0d8, __n: usize) {
        __libcpp_deallocate_6015(__p, __n, align_of::<DiscriminatedUnion_f0d8>());
    }
}

impl allocator_SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SmallVector_OpIndex_2, __n: usize) {
        __libcpp_deallocate_SmallVector_OpIndex_2(__p, __n, align_of::<SmallVector_OpIndex_2>());
    }
}

impl allocator_JSDispatchHandle {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JSDispatchHandle, __n: usize) {
        __libcpp_deallocate_JSDispatchHandle(__p, __n, align_of::<JSDispatchHandle>());
    }
}

impl allocator_UniqueArray_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut UniqueArray_i8, __n: usize) {
        __libcpp_deallocate_UniqueArray_i8(__p, __n, align_of::<UniqueArray_i8>());
    }
}

impl allocator_Vector_const_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Vector_const_i8, __n: usize) {
        __libcpp_deallocate_Vector_const_i8(__p, __n, align_of::<Vector_const_i8>());
    }
}

impl allocator_Vector_const_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Vector_const_u8, __n: usize) {
        __libcpp_deallocate_Vector_const_u8(__p, __n, align_of::<Vector_const_u8>());
    }
}

impl __Cr_allocator_BreakLocation_33438 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BreakLocation, __n: usize) {
        __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_9b692(
            __p,
            __n,
            align_of::<BreakLocation>(),
        );
    }
}

impl allocator_DebugSymbols {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmScript_DebugSymbols, __n: usize) {
        __libcpp_deallocate_DebugSymbols(__p, __n, align_of::<WasmScript_DebugSymbols>());
    }
}

impl allocator_ParallelItem_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ParallelItem, __n: usize) {
        __libcpp_deallocate_ParallelItem_ptr(__p, __n, align_of::<*mut ParallelItem>());
    }
}

impl allocator_Part {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Part, __n: usize) {
        __libcpp_deallocate_Part(__p, __n, align_of::<Part>());
    }
}

impl allocator_PatternData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PatternData, __n: usize) {
        __libcpp_deallocate_PatternData(__p, __n, align_of::<PatternData>());
    }
}

impl allocator_PatternItem {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PatternItem, __n: usize) {
        __libcpp_deallocate_PatternItem(__p, __n, align_of::<PatternItem>());
    }
}

impl allocator_PatternMap {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PatternMap, __n: usize) {
        __libcpp_deallocate_PatternMap(__p, __n, align_of::<PatternMap>());
    }
}

impl allocator_SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SharedFunctionInfoAndCount, __n: usize) {
        __libcpp_deallocate_SharedFunctionInfoAndCount(__p, __n, align_of::<SharedFunctionInfoAndCount>());
    }
}

impl allocator_AllocationObserverCounter {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AllocationCounter_AllocationObserverCounter, __n: usize) {
        __libcpp_deallocate_AllocationObserverCounter(
            __p,
            __n,
            align_of::<AllocationCounter_AllocationObserverCounter>(),
        );
    }
}

impl allocator_AllocationTraceNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut AllocationTraceNode, __n: usize) {
        __libcpp_deallocate_AllocationTraceNode_ptr(__p, __n, align_of::<*mut AllocationTraceNode>());
    }
}

impl allocator_FunctionInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut AllocationTracker_FunctionInfo, __n: usize) {
        __libcpp_deallocate_FunctionInfo_ptr(__p, __n, align_of::<*mut AllocationTracker_FunctionInfo>());
    }
}

impl allocator_NewCompiledDataForCachedSfi {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BackgroundMergeTask_NewCompiledDataForCachedSfi, __n: usize) {
        __libcpp_deallocate_NewCompiledDataForCachedSfi(
            __p,
            __n,
            align_of::<BackgroundMergeTask_NewCompiledDataForCachedSfi>(),
        );
    }
}

impl __Cr_allocator_BreakLocation_c2df6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut crate::src::debug::debug::BreakLocation, __n: usize) {
        __Cr___libcpp_deallocate_BreakLocation_BreakLocation_ptr___element_count_usize_53_ea08f(
            __p,
            __n,
            align_of::<crate::src::debug::debug::BreakLocation>(),
        );
    }
}

impl allocator_Builtin {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Builtin, __n: usize) {
        __libcpp_deallocate_Builtin(__p, __n, align_of::<Builtin>());
    }
}

impl allocator_BuiltinDensitySlot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BuiltinsSorter_BuiltinDensitySlot, __n: usize) {
        __libcpp_deallocate_BuiltinDensitySlot(__p, __n, align_of::<BuiltinsSorter_BuiltinDensitySlot>());
    }
}

impl __Cr_allocator_Chunk_8f89b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ChunkedStream_u8_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_46ac9(
            __p,
            __n,
            align_of::<ChunkedStream_u8_Chunk>(),
        );
    }
}

impl __Cr_allocator_Chunk_35e99 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ChunkedStream_u16_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_68245(
            __p,
            __n,
            align_of::<ChunkedStream_u16_Chunk>(),
        );
    }
}

impl allocator_Cluster_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Cluster, __n: usize) {
        __libcpp_deallocate_Cluster_ptr(__p, __n, align_of::<*mut Cluster>());
    }
}

impl allocator_CodeCommentEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CodeCommentEntry, __n: usize) {
        __libcpp_deallocate_CodeCommentEntry(__p, __n, align_of::<CodeCommentEntry>());
    }
}

impl allocator_CodeEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut CodeEntry, __n: usize) {
        __libcpp_deallocate_CodeEntry_ptr(__p, __n, align_of::<*mut CodeEntry>());
    }
}

impl allocator_CodeEntryAndPosition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CodeEntryAndPosition, __n: usize) {
        __libcpp_deallocate_CodeEntryAndPosition(__p, __n, align_of::<CodeEntryAndPosition>());
    }
}

impl allocator_ReplacementPart {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CompiledReplacement_ReplacementPart, __n: usize) {
        __libcpp_deallocate_ReplacementPart(__p, __n, align_of::<CompiledReplacement_ReplacementPart>());
    }
}

impl allocator_ContextWorklistPair {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ContextWorklistPair, __n: usize) {
        __libcpp_deallocate_ContextWorklistPair(__p, __n, align_of::<ContextWorklistPair>());
    }
}

impl allocator_ContinuationRecord {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ContinuationRecord, __n: usize) {
        __libcpp_deallocate_ContinuationRecord(__p, __n, align_of::<ContinuationRecord>());
    }
}

impl allocator_CoverageBlock {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CoverageBlock, __n: usize) {
        __libcpp_deallocate_CoverageBlock(__p, __n, align_of::<CoverageBlock>());
    }
}

impl allocator_CoverageFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CoverageFunction, __n: usize) {
        __libcpp_deallocate_CoverageFunction(__p, __n, align_of::<CoverageFunction>());
    }
}

impl allocator_CoverageScript {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CoverageScript, __n: usize) {
        __libcpp_deallocate_CoverageScript(__p, __n, align_of::<CoverageScript>());
    }
}

impl allocator_SampleInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut CpuProfile_SampleInfo, __n: usize) {
        __libcpp_deallocate_SampleInfo_ptr(__p, __n, align_of::<*mut CpuProfile_SampleInfo>());
    }
}

impl allocator_SampleInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CpuProfile_SampleInfo, __n: usize) {
        __libcpp_deallocate_SampleInfo(__p, __n, align_of::<CpuProfile_SampleInfo>());
    }
}

impl allocator_ContextChainElement {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugEvaluate_ContextBuilder_ContextChainElement, __n: usize) {
        __libcpp_deallocate_ContextChainElement(
            __p,
            __n,
            align_of::<DebugEvaluate_ContextBuilder_ContextChainElement>(),
        );
    }
}

impl allocator_DeferredFinalizationJobData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DeferredFinalizationJobData, __n: usize) {
        __libcpp_deallocate_DeferredFinalizationJobData(__p, __n, align_of::<DeferredFinalizationJobData>());
    }
}

impl allocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DeoptimizationLiteral, __n: usize) {
        __libcpp_deallocate_DeoptimizationLiteral(__p, __n, align_of::<DeoptimizationLiteral>());
    }
}

impl allocator_ValueToMaterialize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Deoptimizer_ValueToMaterialize, __n: usize) {
        __libcpp_deallocate_ValueToMaterialize(__p, __n, align_of::<Deoptimizer_ValueToMaterialize>());
    }
}

impl __Cr_allocator_UnresolvedForwardRef_700a2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Deserializer_Isolate_UnresolvedForwardRef, __n: usize) {
        __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__a41d6(
            __p,
            __n,
            align_of::<Deserializer_Isolate_UnresolvedForwardRef>(),
        );
    }
}

impl __Cr_allocator_UnresolvedForwardRef_e51f5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Deserializer_LocalIsolate_UnresolvedForwardRef, __n: usize) {
        __Cr___libcpp_deallocate_UnresolvedForwardRef_UnresolvedForwardRef_ptr___element_count_usize__e70e5(
            __p,
            __n,
            align_of::<Deserializer_LocalIsolate_UnresolvedForwardRef>(),
        );
    }
}

impl allocator_20af {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_AccessorInfo, __n: usize) {
        __libcpp_deallocate_d822(__p, __n, align_of::<DirectHandleUnchecked_AccessorInfo>());
    }
}

impl allocator_9d6e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_AccessorPair, __n: usize) {
        __libcpp_deallocate_8920(__p, __n, align_of::<DirectHandleUnchecked_AccessorPair>());
    }
}

impl allocator_DirectHandleUnchecked_BigInt {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_BigInt, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_BigInt(__p, __n, align_of::<DirectHandleUnchecked_BigInt>());
    }
}

impl allocator_788d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_ExposedTrustedObject, __n: usize) {
        __libcpp_deallocate_1b28(__p, __n, align_of::<DirectHandleUnchecked_ExposedTrustedObject>());
    }
}

impl allocator_92dc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_FeedbackCell, __n: usize) {
        __libcpp_deallocate_d288(__p, __n, align_of::<DirectHandleUnchecked_FeedbackCell>());
    }
}

impl allocator_2eef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_FeedbackVector, __n: usize) {
        __libcpp_deallocate_d2f6(__p, __n, align_of::<DirectHandleUnchecked_FeedbackVector>());
    }
}

impl allocator_0d07 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_FunctionTemplateInfo, __n: usize) {
        __libcpp_deallocate_f0fb(__p, __n, align_of::<DirectHandleUnchecked_FunctionTemplateInfo>());
    }
}

impl allocator_DirectHandleUnchecked_HeapObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_HeapObject, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_HeapObject(__p, __n, align_of::<DirectHandleUnchecked_HeapObject>());
    }
}

impl allocator_7b3a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_InstructionStream, __n: usize) {
        __libcpp_deallocate_b2a9(__p, __n, align_of::<DirectHandleUnchecked_InstructionStream>());
    }
}

impl allocator_0743 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_InterceptorInfo, __n: usize) {
        __libcpp_deallocate_3bb9(__p, __n, align_of::<DirectHandleUnchecked_InterceptorInfo>());
    }
}

impl allocator_f3a6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_InternalizedString, __n: usize) {
        __libcpp_deallocate_6c42(__p, __n, align_of::<DirectHandleUnchecked_InternalizedString>());
    }
}

impl allocator_9194 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSGeneratorObject, __n: usize) {
        __libcpp_deallocate_dbef(__p, __n, align_of::<DirectHandleUnchecked_JSGeneratorObject>());
    }
}

impl allocator_69af {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSMessageObject, __n: usize) {
        __libcpp_deallocate_43a8(__p, __n, align_of::<DirectHandleUnchecked_JSMessageObject>());
    }
}

impl allocator_DirectHandleUnchecked_JSPromise {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSPromise, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_JSPromise(__p, __n, align_of::<DirectHandleUnchecked_JSPromise>());
    }
}

impl allocator_DirectHandleUnchecked_JSReceiver {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSReceiver, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_JSReceiver(__p, __n, align_of::<DirectHandleUnchecked_JSReceiver>());
    }
}

impl allocator_DirectHandleUnchecked_Map {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_Map, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_Map(__p, __n, align_of::<DirectHandleUnchecked_Map>());
    }
}

impl allocator_DirectHandleUnchecked_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_Object, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_Object(__p, __n, align_of::<DirectHandleUnchecked_Object>());
    }
}

impl allocator_DirectHandleUnchecked_Script {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_Script, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_Script(__p, __n, align_of::<DirectHandleUnchecked_Script>());
    }
}

impl allocator_146d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_SourceTextModule, __n: usize) {
        __libcpp_deallocate_d7b8(__p, __n, align_of::<DirectHandleUnchecked_SourceTextModule>());
    }
}

impl allocator_DirectHandleUnchecked_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_String_, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_String_(__p, __n, align_of::<DirectHandleUnchecked_String_>());
    }
}

impl allocator_DirectHandleUnchecked_JSAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSAny, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_JSAny(__p, __n, align_of::<DirectHandleUnchecked_JSAny>());
    }
}

impl allocator_33a1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_WasmModuleObject, __n: usize) {
        __libcpp_deallocate_96d1(__p, __n, align_of::<DirectHandleUnchecked_WasmModuleObject>());
    }
}

impl allocator_e3ab {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_WasmTagObject, __n: usize) {
        __libcpp_deallocate_621c(__p, __n, align_of::<DirectHandleUnchecked_WasmTagObject>());
    }
}

impl allocator_ElementsKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ElementsKind, __n: usize) {
        __libcpp_deallocate_ElementsKind(__p, __n, align_of::<ElementsKind>());
    }
}

impl allocator_BuiltinLookupEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EmbeddedData_BuiltinLookupEntry, __n: usize) {
        __libcpp_deallocate_BuiltinLookupEntry(__p, __n, align_of::<EmbeddedData_BuiltinLookupEntry>());
    }
}

impl allocator_LayoutDescription {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EmbeddedData_LayoutDescription, __n: usize) {
        __libcpp_deallocate_LayoutDescription(__p, __n, align_of::<EmbeddedData_LayoutDescription>());
    }
}

impl __Cr_allocator_Edge_78ffc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EmbedderGraphImpl_Edge, __n: usize) {
        __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_f9c00(
            __p,
            __n,
            align_of::<EmbedderGraphImpl_Edge>(),
        );
    }
}

impl allocator_EntrySourceLocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EntrySourceLocation, __n: usize) {
        __libcpp_deallocate_EntrySourceLocation(__p, __n, align_of::<EntrySourceLocation>());
    }
}

impl allocator_ExternalPointerSlot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExternalPointerSlot, __n: usize) {
        __libcpp_deallocate_ExternalPointerSlot(__p, __n, align_of::<ExternalPointerSlot>());
    }
}

impl allocator_49c8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FinalizeUnoptimizedCompilationData, __n: usize) {
        __libcpp_deallocate_af8f(__p, __n, align_of::<FinalizeUnoptimizedCompilationData>());
    }
}

impl allocator_Flag_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Flag, __n: usize) {
        __libcpp_deallocate_Flag_ptr(__p, __n, align_of::<*mut Flag>());
    }
}

impl allocator_Flag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Flag, __n: usize) {
        __libcpp_deallocate_Flag(__p, __n, align_of::<Flag>());
    }
}

impl allocator_FrameSummary {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FrameSummary, __n: usize) {
        __libcpp_deallocate_FrameSummary(__p, __n, align_of::<FrameSummary>());
    }
}

impl allocator_Name {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FuncNameInferrer_Name, __n: usize) {
        __libcpp_deallocate_Name(__p, __n, align_of::<FuncNameInferrer_Name>());
    }
}

impl allocator_FunctionLiteral_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut FunctionLiteral, __n: usize) {
        __libcpp_deallocate_FunctionLiteral_ptr(__p, __n, align_of::<*mut FunctionLiteral>());
    }
}

impl __Cr_allocator_CallbackData_b32e3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GCCallbacks_CallbackData, __n: usize) {
        __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_efce5(
            __p,
            __n,
            align_of::<GCCallbacks_CallbackData>(),
        );
    }
}

impl __Cr_allocator_CallbackData_92c6a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GCCallbacksInSafepoint_CallbackData, __n: usize) {
        __Cr___libcpp_deallocate_CallbackData_CallbackData_ptr___element_count_usize_53_56d6b(
            __p,
            __n,
            align_of::<GCCallbacksInSafepoint_CallbackData>(),
        );
    }
}

impl allocator_GCRootsProvider_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut GCRootsProvider, __n: usize) {
        __libcpp_deallocate_GCRootsProvider_ptr(__p, __n, align_of::<*mut GCRootsProvider>());
    }
}

impl __Cr_allocator_Node_ptr_b265c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut GlobalHandles_Node, __n: usize) {
        __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_e7a3a(
            __p,
            __n,
            align_of::<*mut GlobalHandles_Node>(),
        );
    }
}

impl allocator_PendingPhantomCallback {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GlobalHandles_PendingPhantomCallback, __n: usize) {
        __libcpp_deallocate_PendingPhantomCallback(__p, __n, align_of::<GlobalHandles_PendingPhantomCallback>());
    }
}

impl allocator_Handle_BytecodeArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_BytecodeArray, __n: usize) {
        __libcpp_deallocate_Handle_BytecodeArray(__p, __n, align_of::<Handle_BytecodeArray>());
    }
}

impl allocator_Handle_Code {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_Code, __n: usize) {
        __libcpp_deallocate_Handle_Code(__p, __n, align_of::<Handle_Code>());
    }
}

impl allocator_Handle_HeapObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_HeapObject, __n: usize) {
        __libcpp_deallocate_Handle_HeapObject(__p, __n, align_of::<Handle_HeapObject>());
    }
}

impl allocator_Handle_JSFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_JSFunction, __n: usize) {
        __libcpp_deallocate_Handle_JSFunction(__p, __n, align_of::<Handle_JSFunction>());
    }
}

impl allocator_Handle_JSObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_JSObject, __n: usize) {
        __libcpp_deallocate_Handle_JSObject(__p, __n, align_of::<Handle_JSObject>());
    }
}

impl allocator_Handle_JSTypedArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_JSTypedArray, __n: usize) {
        __libcpp_deallocate_Handle_JSTypedArray(__p, __n, align_of::<Handle_JSTypedArray>());
    }
}

impl allocator_Handle_Map {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_Map, __n: usize) {
        __libcpp_deallocate_Handle_Map(__p, __n, align_of::<Handle_Map>());
    }
}

impl allocator_Handle_NativeContext {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_NativeContext, __n: usize) {
        __libcpp_deallocate_Handle_NativeContext(__p, __n, align_of::<Handle_NativeContext>());
    }
}

impl allocator_Handle_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_Object, __n: usize) {
        __libcpp_deallocate_Handle_Object(__p, __n, align_of::<Handle_Object>());
    }
}

impl allocator_Handle_PrototypeInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_PrototypeInfo, __n: usize) {
        __libcpp_deallocate_Handle_PrototypeInfo(__p, __n, align_of::<Handle_PrototypeInfo>());
    }
}

impl allocator_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_ScopeInfo, __n: usize) {
        __libcpp_deallocate_Handle_ScopeInfo(__p, __n, align_of::<Handle_ScopeInfo>());
    }
}

impl allocator_Handle_Script {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_Script, __n: usize) {
        __libcpp_deallocate_Handle_Script(__p, __n, align_of::<Handle_Script>());
    }
}

impl allocator_Handle_SharedFunctionInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_SharedFunctionInfo, __n: usize) {
        __libcpp_deallocate_Handle_SharedFunctionInfo(__p, __n, align_of::<Handle_SharedFunctionInfo>());
    }
}

impl allocator_b6a8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_3ca6, __n: usize) {
        __libcpp_deallocate_9248(__p, __n, align_of::<Handle_3ca6>());
    }
}

impl allocator_HeapEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut HeapEntry, __n: usize) {
        __libcpp_deallocate_HeapEntry_ptr(__p, __n, align_of::<*mut HeapEntry>());
    }
}

impl allocator_HeapEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapEntry, __n: usize) {
        __libcpp_deallocate_HeapEntry(__p, __n, align_of::<HeapEntry>());
    }
}

impl allocator_HeapGraphEdge_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut HeapGraphEdge, __n: usize) {
        __libcpp_deallocate_HeapGraphEdge_ptr(__p, __n, align_of::<*mut HeapGraphEdge>());
    }
}

impl allocator_HeapGraphEdge {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapGraphEdge, __n: usize) {
        __libcpp_deallocate_HeapGraphEdge(__p, __n, align_of::<HeapGraphEdge>());
    }
}

impl allocator_HeapObjectAllocationTracker_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut HeapObjectAllocationTracker, __n: usize) {
        __libcpp_deallocate_HeapObjectAllocationTracker_ptr(__p, __n, align_of::<*mut HeapObjectAllocationTracker>());
    }
}

impl allocator_HeapObjectReferenceType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapObjectReferenceType, __n: usize) {
        __libcpp_deallocate_HeapObjectReferenceType(__p, __n, align_of::<HeapObjectReferenceType>());
    }
}

impl allocator_EntryInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapObjectsMap_EntryInfo, __n: usize) {
        __libcpp_deallocate_EntryInfo(__p, __n, align_of::<HeapObjectsMap_EntryInfo>());
    }
}

impl allocator_TimeInterval {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HeapObjectsMap_TimeInterval, __n: usize) {
        __libcpp_deallocate_TimeInterval(__p, __n, align_of::<HeapObjectsMap_TimeInterval>());
    }
}

impl allocator_IsCompiledScope {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut IsCompiledScope, __n: usize) {
        __libcpp_deallocate_IsCompiledScope(__p, __n, align_of::<IsCompiledScope>());
    }
}

impl allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Isolate, __n: usize) {
        __libcpp_deallocate_Isolate_ptr(__p, __n, align_of::<*mut Isolate>());
    }
}

impl __Cr_allocator_JsonContinuation_113fc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsonParser_u8_JsonContinuation, __n: usize) {
        __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_4fd20(
            __p,
            __n,
            align_of::<JsonParser_u8_JsonContinuation>(),
        );
    }
}

impl __Cr_allocator_JsonContinuation_82d90 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsonParser_u16_JsonContinuation, __n: usize) {
        __Cr___libcpp_deallocate_JsonContinuation_JsonContinuation_ptr___element_count_usize_53_abc12(
            __p,
            __n,
            align_of::<JsonParser_u16_JsonContinuation>(),
        );
    }
}

impl allocator_JsonProperty {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsonProperty, __n: usize) {
        __libcpp_deallocate_JsonProperty(__p, __n, align_of::<JsonProperty>());
    }
}

impl allocator_JumpInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JumpOptimizationInfo_JumpInfo, __n: usize) {
        __libcpp_deallocate_JumpInfo(__p, __n, align_of::<JumpOptimizationInfo_JumpInfo>());
    }
}

impl allocator_JumpTableInfoEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JumpTableInfoEntry, __n: usize) {
        __libcpp_deallocate_JumpTableInfoEntry(__p, __n, align_of::<JumpTableInfoEntry>());
    }
}

impl allocator_Label_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Label, __n: usize) {
        __libcpp_deallocate_Label_ptr(__p, __n, align_of::<*mut Label>());
    }
}

impl allocator_LargePage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut LargePage, __n: usize) {
        __libcpp_deallocate_LargePage_ptr(__p, __n, align_of::<*mut LargePage>());
    }
}

impl allocator_Job_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut LazyCompileDispatcher_Job, __n: usize) {
        __libcpp_deallocate_Job_ptr(__p, __n, align_of::<*mut LazyCompileDispatcher_Job>());
    }
}

impl allocator_LocalHeap_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut LocalHeap, __n: usize) {
        __libcpp_deallocate_LocalHeap_ptr(__p, __n, align_of::<*mut LocalHeap>());
    }
}

impl allocator_LocalUnchecked_Array {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Array, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Array(__p, __n, align_of::<LocalUnchecked_Array>());
    }
}

impl allocator_LocalUnchecked_Context {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Context, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Context(__p, __n, align_of::<LocalUnchecked_Context>());
    }
}

impl allocator_LocalUnchecked_Message {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Message, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Message(__p, __n, align_of::<LocalUnchecked_Message>());
    }
}

impl allocator_LocalUnchecked_Module {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Module, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Module(__p, __n, align_of::<LocalUnchecked_Module>());
    }
}

impl allocator_LocalUnchecked_Name {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Name, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Name(__p, __n, align_of::<LocalUnchecked_Name>());
    }
}

impl allocator_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Object, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Object(__p, __n, align_of::<LocalUnchecked_Object>());
    }
}

impl allocator_LocalUnchecked_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_Value, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_Value(__p, __n, align_of::<LocalUnchecked_Value>());
    }
}

impl allocator_LogEventListener_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut LogEventListener, __n: usize) {
        __libcpp_deallocate_LogEventListener_ptr(__p, __n, align_of::<*mut LogEventListener>());
    }
}

impl allocator_MachineRepresentation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MachineRepresentation, __n: usize) {
        __libcpp_deallocate_MachineRepresentation(__p, __n, align_of::<MachineRepresentation>());
    }
}

impl allocator_MachineType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MachineType, __n: usize) {
        __libcpp_deallocate_MachineType(__p, __n, align_of::<MachineType>());
    }
}

impl allocator_PooledVirtualMemory {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryPool_PooledVirtualMemory, __n: usize) {
        __libcpp_deallocate_PooledVirtualMemory(__p, __n, align_of::<MemoryPool_PooledVirtualMemory>());
    }
}

impl allocator_MigrationObserver_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut MigrationObserver, __n: usize) {
        __libcpp_deallocate_MigrationObserver_ptr(__p, __n, align_of::<*mut MigrationObserver>());
    }
}

impl allocator_MutablePage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut MutablePage, __n: usize) {
        __libcpp_deallocate_MutablePage_ptr(__p, __n, align_of::<*mut MutablePage>());
    }
}

impl __Cr_allocator_NormalPage_ptr_7e188 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut crate::src::heap::normal_page::NormalPage, __n: usize) {
        __Cr___libcpp_deallocate_NormalPage_ptr_NormalPage_ptr_ptr___element_count_usize_53_3518a(
            __p,
            __n,
            align_of::<*mut crate::src::heap::normal_page::NormalPage>(),
        );
    }
}

impl allocator_NumberFormatSpan {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NumberFormatSpan, __n: usize) {
        __libcpp_deallocate_NumberFormatSpan(__p, __n, align_of::<NumberFormatSpan>());
    }
}

impl allocator_ObjectData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ObjectStats_ObjectData, __n: usize) {
        __libcpp_deallocate_ObjectData(__p, __n, align_of::<ObjectStats_ObjectData>());
    }
}

impl allocator_InlinedFunctionHolder {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OptimizedCompilationInfo_InlinedFunctionHolder, __n: usize) {
        __libcpp_deallocate_InlinedFunctionHolder(
            __p,
            __n,
            align_of::<OptimizedCompilationInfo_InlinedFunctionHolder>(),
        );
    }
}

impl __Cr_allocator_Declaration_7de0e {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParserBase_Parser_DeclarationParsingResult_Declaration,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_eeac2(
            __p,
            __n,
            align_of::<ParserBase_Parser_DeclarationParsingResult_Declaration>(),
        );
    }
}

impl __Cr_allocator_Declaration_6afc9 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParserBase_PreParser_DeclarationParsingResult_Declaration,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_Declaration_Declaration_ptr___element_count_usize_53_14fd4(
            __p,
            __n,
            align_of::<ParserBase_PreParser_DeclarationParsingResult_Declaration>(),
        );
    }
}

impl allocator_PerClientSafepointData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PerClientSafepointData, __n: usize) {
        __libcpp_deallocate_PerClientSafepointData(__p, __n, align_of::<PerClientSafepointData>());
    }
}

impl allocator_PinnedObjectEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PinnedObjectEntry, __n: usize) {
        __libcpp_deallocate_PinnedObjectEntry(__p, __n, align_of::<PinnedObjectEntry>());
    }
}

impl allocator_PooledPage {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PooledPage, __n: usize) {
        __libcpp_deallocate_PooledPage(__p, __n, align_of::<PooledPage>());
    }
}

impl allocator_Position {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Position, __n: usize) {
        __libcpp_deallocate_Position(__p, __n, align_of::<Position>());
    }
}

impl allocator_PrivateMember {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PrivateMember, __n: usize) {
        __libcpp_deallocate_PrivateMember(__p, __n, align_of::<PrivateMember>());
    }
}

impl allocator_ProfileNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ProfileNode, __n: usize) {
        __libcpp_deallocate_ProfileNode_ptr(__p, __n, align_of::<*mut ProfileNode>());
    }
}

impl allocator_PropertyDescriptor {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PropertyDescriptor, __n: usize) {
        __libcpp_deallocate_PropertyDescriptor(__p, __n, align_of::<PropertyDescriptor>());
    }
}

impl allocator_ExternalPointerRegistryEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry, __n: usize) {
        __libcpp_deallocate_ExternalPointerRegistryEntry(
            __p,
            __n,
            align_of::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>(),
        );
    }
}

impl allocator_TrustedPointerRegistryEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry, __n: usize) {
        __libcpp_deallocate_TrustedPointerRegistryEntry(
            __p,
            __n,
            align_of::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>(),
        );
    }
}

impl allocator_ReadOnlyPage_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ReadOnlyPage, __n: usize) {
        __libcpp_deallocate_ReadOnlyPage_ptr(__p, __n, align_of::<*mut ReadOnlyPage>());
    }
}

impl allocator_Scope_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Scope, __n: usize) {
        __libcpp_deallocate_Scope_ptr(__p, __n, align_of::<*mut Scope>());
    }
}

impl __Cr_allocator_Segment_396e8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentedTable_f810_Segment, __n: usize) {
        __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_e15b9(
            __p,
            __n,
            align_of::<SegmentedTable_f810_Segment>(),
        );
    }
}

impl __Cr_allocator_Segment_030b8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentedTable_63dc_Segment, __n: usize) {
        __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_7a1a8(
            __p,
            __n,
            align_of::<SegmentedTable_63dc_Segment>(),
        );
    }
}

impl __Cr_allocator_Segment_87a5c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentedTable_JSDispatchEntry_536870912_Segment, __n: usize) {
        __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_bb727(
            __p,
            __n,
            align_of::<SegmentedTable_JSDispatchEntry_536870912_Segment>(),
        );
    }
}

impl __Cr_allocator_Segment_15938 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentedTable_6649_Segment, __n: usize) {
        __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_2661e(
            __p,
            __n,
            align_of::<SegmentedTable_6649_Segment>(),
        );
    }
}

impl allocator_Stream {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentsIterator_Segment_CompactionResult_Stream, __n: usize) {
        __libcpp_deallocate_Stream(__p, __n, align_of::<SegmentsIterator_Segment_CompactionResult_Stream>());
    }
}

impl allocator_SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SerializeEmbedderFieldsCallback, __n: usize) {
        __libcpp_deallocate_SerializeEmbedderFieldsCallback(__p, __n, align_of::<SerializeEmbedderFieldsCallback>());
    }
}

impl allocator_BackrefLocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Serializer_BackrefLocation, __n: usize) {
        __libcpp_deallocate_BackrefLocation(__p, __n, align_of::<Serializer_BackrefLocation>());
    }
}

impl allocator_SerializableContext {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SnapshotCreatorImpl_SerializableContext, __n: usize) {
        __libcpp_deallocate_SerializableContext(__p, __n, align_of::<SnapshotCreatorImpl_SerializableContext>());
    }
}

impl allocator_SnapshotData_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut SnapshotData, __n: usize) {
        __libcpp_deallocate_SnapshotData_ptr(__p, __n, align_of::<*mut SnapshotData>());
    }
}

impl allocator_SourcePositionInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourcePositionInfo, __n: usize) {
        __libcpp_deallocate_SourcePositionInfo(__p, __n, align_of::<SourcePositionInfo>());
    }
}

impl allocator_SourcePositionTuple {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourcePositionTable_SourcePositionTuple, __n: usize) {
        __libcpp_deallocate_SourcePositionTuple(__p, __n, align_of::<SourcePositionTable_SourcePositionTuple>());
    }
}

impl allocator_SourceScopeInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourceScopeInfo, __n: usize) {
        __libcpp_deallocate_SourceScopeInfo(__p, __n, align_of::<SourceScopeInfo>());
    }
}

impl allocator_SourceScopeUse {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourceScopeUse, __n: usize) {
        __libcpp_deallocate_SourceScopeUse(__p, __n, align_of::<SourceScopeUse>());
    }
}

impl __Cr_allocator_Block_ptr_d60c0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut StringForwardingTable_Block, __n: usize) {
        __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_a98e4(
            __p,
            __n,
            align_of::<*mut StringForwardingTable_Block>(),
        );
    }
}

impl allocator_ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Sweeper_ConcurrentMajorSweeper, __n: usize) {
        __libcpp_deallocate_ConcurrentMajorSweeper(__p, __n, align_of::<Sweeper_ConcurrentMajorSweeper>());
    }
}

impl allocator_ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Sweeper_ConcurrentMinorSweeper, __n: usize) {
        __libcpp_deallocate_ConcurrentMinorSweeper(__p, __n, align_of::<Sweeper_ConcurrentMinorSweeper>());
    }
}

impl allocator_Tagged_Context {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_Context, __n: usize) {
        __libcpp_deallocate_Tagged_Context(__p, __n, align_of::<Tagged_Context>());
    }
}

impl allocator_Tagged_HeapObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_HeapObject, __n: usize) {
        __libcpp_deallocate_Tagged_HeapObject(__p, __n, align_of::<Tagged_HeapObject>());
    }
}

impl allocator_Tagged_Map {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_Map, __n: usize) {
        __libcpp_deallocate_Tagged_Map(__p, __n, align_of::<Tagged_Map>());
    }
}

impl allocator_Tagged_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_Object, __n: usize) {
        __libcpp_deallocate_Tagged_Object(__p, __n, align_of::<Tagged_Object>());
    }
}

impl allocator_Tagged_SharedFunctionInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_SharedFunctionInfo, __n: usize) {
        __libcpp_deallocate_Tagged_SharedFunctionInfo(__p, __n, align_of::<Tagged_SharedFunctionInfo>());
    }
}

impl allocator_Tagged_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_String_, __n: usize) {
        __libcpp_deallocate_Tagged_String_(__p, __n, align_of::<Tagged_String_>());
    }
}

impl allocator_Tagged_WeakArrayList {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_WeakArrayList, __n: usize) {
        __libcpp_deallocate_Tagged_WeakArrayList(__p, __n, align_of::<Tagged_WeakArrayList>());
    }
}

impl allocator_TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TaggedImpl_1_usize, __n: usize) {
        __libcpp_deallocate_TaggedImpl_1_usize(__p, __n, align_of::<TaggedImpl_1_usize>());
    }
}

impl allocator_TracedNodeBlock_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TracedNodeBlock, __n: usize) {
        __libcpp_deallocate_TracedNodeBlock_ptr(__p, __n, align_of::<*mut TracedNodeBlock>());
    }
}

impl allocator_iterator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TranslatedFrame_iterator, __n: usize) {
        __libcpp_deallocate_iterator(__p, __n, align_of::<TranslatedFrame_iterator>());
    }
}

impl allocator_TranslatedFrame {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TranslatedFrame, __n: usize) {
        __libcpp_deallocate_TranslatedFrame(__p, __n, align_of::<TranslatedFrame>());
    }
}

impl allocator_ObjectPosition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TranslatedState_ObjectPosition, __n: usize) {
        __libcpp_deallocate_ObjectPosition(__p, __n, align_of::<TranslatedState_ObjectPosition>());
    }
}

impl allocator_TranslatedValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TranslatedValue, __n: usize) {
        __libcpp_deallocate_TranslatedValue(__p, __n, align_of::<TranslatedValue>());
    }
}

impl allocator_TrustedPointerTableEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TrustedPointerTableEntry, __n: usize) {
        __libcpp_deallocate_TrustedPointerTableEntry_ptr(__p, __n, align_of::<*mut TrustedPointerTableEntry>());
    }
}

impl allocator_TurbofanCompilationJob_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut TurbofanCompilationJob, __n: usize) {
        __libcpp_deallocate_TurbofanCompilationJob_ptr_ptr(__p, __n, align_of::<*mut *mut TurbofanCompilationJob>());
    }
}

impl allocator_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TurbofanCompilationJob, __n: usize) {
        __libcpp_deallocate_TurbofanCompilationJob_ptr(__p, __n, align_of::<*mut TurbofanCompilationJob>());
    }
}

impl allocator_TypedSlot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypedSlots_TypedSlot, __n: usize) {
        __libcpp_deallocate_TypedSlot(__p, __n, align_of::<TypedSlots_TypedSlot>());
    }
}

impl __Cr_allocator_Chunk_1ecb3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Utf8ExternalStreamingStream_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_23fe0(
            __p,
            __n,
            align_of::<Utf8ExternalStreamingStream_Chunk>(),
        );
    }
}

impl __Cr_allocator_Variable_ptr_3c9eb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Variable, __n: usize) {
        __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_c6b19(
            __p,
            __n,
            align_of::<*mut Variable>(),
        );
    }
}

impl allocator_VirtualMemory {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut VirtualMemory, __n: usize) {
        __libcpp_deallocate_VirtualMemory(__p, __n, align_of::<VirtualMemory>());
    }
}

impl allocator_MarkingItem {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
        __n: usize,
    ) {
        __libcpp_deallocate_MarkingItem(
            __p,
            __n,
            align_of::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>(),
        );
    }
}

impl allocator_Zone_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Zone, __n: usize) {
        __libcpp_deallocate_Zone_ptr(__p, __n, align_of::<*mut Zone>());
    }
}

impl allocator_BaselineCompilerTask {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BaselineCompilerTask, __n: usize) {
        __libcpp_deallocate_BaselineCompilerTask(__p, __n, align_of::<BaselineCompilerTask>());
    }
}

impl __Cr_allocator_Value_e8fa6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmIntoJSInlinerImpl_Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_69d19(
            __p,
            __n,
            align_of::<WasmIntoJSInlinerImpl_Value>(),
        );
    }
}

impl __Cr_allocator_BasicBlock_ptr_573b6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut crate::src::compiler::schedule::BasicBlock, __n: usize) {
        __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_42d2d(
            __p,
            __n,
            align_of::<*mut crate::src::compiler::schedule::BasicBlock>(),
        );
    }
}

impl allocator_CaseInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CaseInfo, __n: usize) {
        __libcpp_deallocate_CaseInfo(__p, __n, align_of::<CaseInfo>());
    }
}

impl allocator_aa64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut CodeAssemblerExceptionHandlerLabel, __n: usize) {
        __libcpp_deallocate_0225(__p, __n, align_of::<*mut CodeAssemblerExceptionHandlerLabel>());
    }
}

impl __Cr_allocator_Edge_0b36a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Edge, __n: usize) {
        __Cr___libcpp_deallocate_Edge_Edge_ptr___element_count_usize_53_35289(__p, __n, align_of::<Edge>());
    }
}

impl allocator_InstructionOperand {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstructionOperand, __n: usize) {
        __libcpp_deallocate_InstructionOperand(__p, __n, align_of::<InstructionOperand>());
    }
}

impl allocator_ScheduleGraphNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut InstructionScheduler_ScheduleGraphNode, __n: usize) {
        __libcpp_deallocate_ScheduleGraphNode_ptr(__p, __n, align_of::<*mut InstructionScheduler_ScheduleGraphNode>());
    }
}

impl allocator_MapRef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MapRef, __n: usize) {
        __libcpp_deallocate_MapRef(__p, __n, align_of::<MapRef>());
    }
}

impl allocator_MoveOperands_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut MoveOperands, __n: usize) {
        __libcpp_deallocate_MoveOperands_ptr(__p, __n, align_of::<*mut MoveOperands>());
    }
}

impl allocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut Node, __n: usize) {
        __libcpp_deallocate_Node_ptr_ptr(__p, __n, align_of::<*mut *mut Node>());
    }
}

impl __Cr_allocator_Node_ptr_7b282 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Node, __n: usize) {
        __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_069de(
            __p,
            __n,
            align_of::<*mut Node>(),
        );
    }
}

impl __Cr_allocator_Type_a33b9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Type, __n: usize) {
        __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_1eea8(__p, __n, align_of::<Type>());
    }
}

impl allocator_StatsScope_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ZoneStats_StatsScope, __n: usize) {
        __libcpp_deallocate_StatsScope_ptr(__p, __n, align_of::<*mut ZoneStats_StatsScope>());
    }
}

impl __Cr_allocator_Block_ptr_8552e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Block, __n: usize) {
        __Cr___libcpp_deallocate_Block_ptr_Block_ptr_ptr___element_count_usize_53_8e043(
            __p,
            __n,
            align_of::<*mut Block>(),
        );
    }
}

impl allocator_Instr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FrameStateData_Instr, __n: usize) {
        __libcpp_deallocate_Instr(__p, __n, align_of::<FrameStateData_Instr>());
    }
}

impl allocator_GeneratorSplitEdge {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GraphBuildingNodeProcessor_GeneratorSplitEdge, __n: usize) {
        __libcpp_deallocate_GeneratorSplitEdge(__p, __n, align_of::<GraphBuildingNodeProcessor_GeneratorSplitEdge>());
    }
}

impl allocator_MemoryRepresentation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryRepresentation, __n: usize) {
        __libcpp_deallocate_MemoryRepresentation(__p, __n, align_of::<MemoryRepresentation>());
    }
}

impl allocator_OpIndex {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OpIndex, __n: usize) {
        __libcpp_deallocate_OpIndex(__p, __n, align_of::<OpIndex>());
    }
}

impl allocator_RegisterRepresentation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RegisterRepresentation, __n: usize) {
        __libcpp_deallocate_RegisterRepresentation(__p, __n, align_of::<RegisterRepresentation>());
    }
}

impl __Cr_allocator_Snapshot_1e65d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FieldValuesTable_Snapshot, __n: usize) {
        __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_bb22a(
            __p,
            __n,
            align_of::<FieldValuesTable_Snapshot>(),
        );
    }
}

impl __Cr_allocator_Snapshot_f2109 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SnapshotTable_ValueType_Snapshot, __n: usize) {
        __Cr___libcpp_deallocate_Snapshot_Snapshot_ptr___element_count_usize_53_8d980(
            __p,
            __n,
            align_of::<SnapshotTable_ValueType_Snapshot>(),
        );
    }
}

impl allocator_Case {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SwitchOp_Case, __n: usize) {
        __libcpp_deallocate_Case(__p, __n, align_of::<SwitchOp_Case>());
    }
}

impl __Cr_allocator_Type_cca13 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut crate::src::compiler::turboshaft::types::Type, __n: usize) {
        __Cr___libcpp_deallocate_Type_Type_ptr___element_count_usize_53_3d281(
            __p,
            __n,
            align_of::<crate::src::compiler::turboshaft::types::Type>(),
        );
    }
}

impl allocator_V_BigInt {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_BigInt, __n: usize) {
        __libcpp_deallocate_V_BigInt(__p, __n, align_of::<V_BigInt>());
    }
}

impl allocator_V_Boolean {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Boolean, __n: usize) {
        __libcpp_deallocate_V_Boolean(__p, __n, align_of::<V_Boolean>());
    }
}

impl allocator_V_HeapObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_HeapObject, __n: usize) {
        __libcpp_deallocate_V_HeapObject(__p, __n, align_of::<V_HeapObject>());
    }
}

impl allocator_V_InternalizedString {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_InternalizedString, __n: usize) {
        __libcpp_deallocate_V_InternalizedString(__p, __n, align_of::<V_InternalizedString>());
    }
}

impl allocator_V_Map {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Map, __n: usize) {
        __libcpp_deallocate_V_Map(__p, __n, align_of::<V_Map>());
    }
}

impl allocator_V_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Object, __n: usize) {
        __libcpp_deallocate_V_Object(__p, __n, align_of::<V_Object>());
    }
}

impl allocator_V_Smi {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Smi, __n: usize) {
        __libcpp_deallocate_V_Smi(__p, __n, align_of::<V_Smi>());
    }
}

impl allocator_V_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_String_, __n: usize) {
        __libcpp_deallocate_V_String_(__p, __n, align_of::<V_String_>());
    }
}

impl allocator_1afe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_4d42, __n: usize) {
        __libcpp_deallocate_2ae8(__p, __n, align_of::<V_4d42>());
    }
}

impl allocator_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Union_HeapNumber_Undefined, __n: usize) {
        __libcpp_deallocate_V_Union_HeapNumber_Undefined(__p, __n, align_of::<V_Union_HeapNumber_Undefined>());
    }
}

impl allocator_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Union_Smi_HeapNumber_Undefined, __n: usize) {
        __libcpp_deallocate_V_Union_Smi_HeapNumber_Undefined(__p, __n, align_of::<V_Union_Smi_HeapNumber_Undefined>());
    }
}

impl allocator_V_Number {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Number, __n: usize) {
        __libcpp_deallocate_V_Number(__p, __n, align_of::<V_Number>());
    }
}

impl allocator_V_WasmFuncRef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_WasmFuncRef, __n: usize) {
        __libcpp_deallocate_V_WasmFuncRef(__p, __n, align_of::<V_WasmFuncRef>());
    }
}

impl allocator_V_Any {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Any, __n: usize) {
        __libcpp_deallocate_V_Any(__p, __n, align_of::<V_Any>());
    }
}

impl allocator_V_Float64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Float64, __n: usize) {
        __libcpp_deallocate_V_Float64(__p, __n, align_of::<V_Float64>());
    }
}

impl allocator_V_Word32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Word32, __n: usize) {
        __libcpp_deallocate_V_Word32(__p, __n, align_of::<V_Word32>());
    }
}

impl allocator_V_Word64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V_Word64, __n: usize) {
        __libcpp_deallocate_V_Word64(__p, __n, align_of::<V_Word64>());
    }
}

impl allocator_DeinterleaveLoadCandidate {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate, __n: usize) {
        __libcpp_deallocate_DeinterleaveLoadCandidate(
            __p,
            __n,
            align_of::<WasmShuffleAnalyzer_DeinterleaveLoadCandidate>(),
        );
    }
}

impl allocator_DotCandidate {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmShuffleAnalyzer_DotCandidate, __n: usize) {
        __libcpp_deallocate_DotCandidate(__p, __n, align_of::<WasmShuffleAnalyzer_DotCandidate>());
    }
}

impl allocator_NarrowShuffleCandidate {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate, __n: usize) {
        __libcpp_deallocate_NarrowShuffleCandidate(__p, __n, align_of::<WasmShuffleAnalyzer_NarrowShuffleCandidate>());
    }
}

impl allocator_DeinterleaveLoad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmShuffleReducer_c6d1_DeinterleaveLoad, __n: usize) {
        __libcpp_deallocate_DeinterleaveLoad(__p, __n, align_of::<WasmShuffleReducer_c6d1_DeinterleaveLoad>());
    }
}

impl allocator_DeinterleaveLoadShuffle {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle, __n: usize) {
        __libcpp_deallocate_DeinterleaveLoadShuffle(
            __p,
            __n,
            align_of::<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle>(),
        );
    }
}

impl allocator_Move {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExceptionHandlerTrampolineBuilder_Move, __n: usize) {
        __libcpp_deallocate_Move(__p, __n, align_of::<ExceptionHandlerTrampolineBuilder_Move>());
    }
}

impl __Cr_allocator_BasicBlock_ptr_c2c1c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut BasicBlock, __n: usize) {
        __Cr___libcpp_deallocate_BasicBlock_ptr_BasicBlock_ptr_ptr___element_count_usize_53_a5567(
            __p,
            __n,
            align_of::<*mut BasicBlock>(),
        );
    }
}

impl allocator_ControlNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ControlNode, __n: usize) {
        __libcpp_deallocate_ControlNode_ptr(__p, __n, align_of::<*mut ControlNode>());
    }
}

impl allocator_DeferredCodeInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut DeferredCodeInfo, __n: usize) {
        __libcpp_deallocate_DeferredCodeInfo_ptr(__p, __n, align_of::<*mut DeferredCodeInfo>());
    }
}

impl allocator_EagerDeoptInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut EagerDeoptInfo, __n: usize) {
        __libcpp_deallocate_EagerDeoptInfo_ptr(__p, __n, align_of::<*mut EagerDeoptInfo>());
    }
}

impl allocator_StackEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HAMT_ValueNode_ptr_Range_Iterator__StackEntry, __n: usize) {
        __libcpp_deallocate_StackEntry(__p, __n, align_of::<HAMT_ValueNode_ptr_Range_Iterator__StackEntry>());
    }
}

impl __Cr_allocator_LeafNode_ptr_96a79 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_58f6_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_98421(
            __p,
            __n,
            align_of::<*mut KnaMap_58f6_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_84df5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_58f6_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_8f02a(
            __p,
            __n,
            align_of::<*mut KnaMap_58f6_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_6f966 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_0f6e_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_f4927(
            __p,
            __n,
            align_of::<*mut KnaMap_0f6e_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_03dd8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_0f6e_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_76215(
            __p,
            __n,
            align_of::<*mut KnaMap_0f6e_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_cf861 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_u32_AvailableExpression_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1a7de(
            __p,
            __n,
            align_of::<*mut KnaMap_u32_AvailableExpression_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_b6405 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_421cc(
            __p,
            __n,
            align_of::<*mut KnaMap_u32_AvailableExpression_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_fba1c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_PropertyKey_959f_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_20fec(
            __p,
            __n,
            align_of::<*mut KnaMap_PropertyKey_959f_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_f9663 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_f9629(
            __p,
            __n,
            align_of::<*mut KnaMap_PropertyKey_959f_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_97afb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_1046d(
            __p,
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_db114 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_c1cd4(
            __p,
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_e4276 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_52892(
            __p,
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_28a34 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_cac61(
            __p,
            __n,
            align_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>(),
        );
    }
}

impl allocator_LazyDeoptInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut LazyDeoptInfo, __n: usize) {
        __libcpp_deallocate_LazyDeoptInfo_ptr(__p, __n, align_of::<*mut LazyDeoptInfo>());
    }
}

impl allocator_LoopUsedNodes {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes, __n: usize) {
        __libcpp_deallocate_LoopUsedNodes(__p, __n, align_of::<LiveRangeAndNextUseProcessor_LoopUsedNodes>());
    }
}

impl allocator_UntaggingKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MaglevPhiRepresentationSelector_UntaggingKind, __n: usize) {
        __libcpp_deallocate_UntaggingKind(__p, __n, align_of::<MaglevPhiRepresentationSelector_UntaggingKind>());
    }
}

impl allocator_MaglevVariableInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MaglevVariableInfo, __n: usize) {
        __libcpp_deallocate_MaglevVariableInfo(__p, __n, align_of::<MaglevVariableInfo>());
    }
}

impl __Cr_allocator_Node_ptr_44b5c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut crate::src::maglev::maglev_ir::Node, __n: usize) {
        __Cr___libcpp_deallocate_Node_ptr_Node_ptr_ptr___element_count_usize_53_ad738(
            __p,
            __n,
            align_of::<*mut crate::src::maglev::maglev_ir::Node>(),
        );
    }
}

impl allocator_NodeBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut NodeBase, __n: usize) {
        __libcpp_deallocate_NodeBase_ptr(__p, __n, align_of::<*mut NodeBase>());
    }
}

impl allocator_SpillSlotInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StraightForwardRegisterAllocator_SpillSlotInfo, __n: usize) {
        __libcpp_deallocate_SpillSlotInfo(__p, __n, align_of::<StraightForwardRegisterAllocator_SpillSlotInfo>());
    }
}

impl __Cr_allocator_Variable_ptr_247c4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut SubgraphBase_3fd1_Variable, __n: usize) {
        __Cr___libcpp_deallocate_Variable_ptr_Variable_ptr_ptr___element_count_usize_53_2b2e3(
            __p,
            __n,
            align_of::<*mut SubgraphBase_3fd1_Variable>(),
        );
    }
}

impl allocator_ValueNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ValueNode, __n: usize) {
        __libcpp_deallocate_ValueNode_ptr(__p, __n, align_of::<*mut ValueNode>());
    }
}

impl allocator_VirtualObject_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut VirtualObject, __n: usize) {
        __libcpp_deallocate_VirtualObject_ptr(__p, __n, align_of::<*mut VirtualObject>());
    }
}

impl allocator_BytecodeArgument {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BytecodeArgument, __n: usize) {
        __libcpp_deallocate_BytecodeArgument(__p, __n, align_of::<BytecodeArgument>());
    }
}

impl allocator_BytecodeArgumentCheck {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BytecodeArgumentCheck, __n: usize) {
        __libcpp_deallocate_BytecodeArgumentCheck(__p, __n, align_of::<BytecodeArgumentCheck>());
    }
}

impl allocator_BytecodeArgumentMapping {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BytecodeArgumentMapping, __n: usize) {
        __libcpp_deallocate_BytecodeArgumentMapping(__p, __n, align_of::<BytecodeArgumentMapping>());
    }
}

impl allocator_CharacterRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CharacterRange, __n: usize) {
        __libcpp_deallocate_CharacterRange(__p, __n, align_of::<CharacterRange>());
    }
}

impl allocator_BigUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CompilationUnitQueues_BigUnit, __n: usize) {
        __libcpp_deallocate_BigUnit(__p, __n, align_of::<CompilationUnitQueues_BigUnit>());
    }
}

impl allocator_NonblockingPriorityUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CompilationUnitQueues_NonblockingPriorityUnit, __n: usize) {
        __libcpp_deallocate_NonblockingPriorityUnit(
            __p,
            __n,
            align_of::<CompilationUnitQueues_NonblockingPriorityUnit>(),
        );
    }
}

impl allocator_EntryBuilder {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugSideTableBuilder_EntryBuilder, __n: usize) {
        __libcpp_deallocate_EntryBuilder(__p, __n, align_of::<DebugSideTableBuilder_EntryBuilder>());
    }
}

impl __Cr_allocator_Value_12880 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_4156e(__p, __n, align_of::<Value>());
    }
}

impl allocator_WeakScriptHandle {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WeakScriptHandle, __n: usize) {
        __libcpp_deallocate_WeakScriptHandle(__p, __n, align_of::<WeakScriptHandle>());
    }
}

impl allocator_NameMap {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NameMap, __n: usize) {
        __libcpp_deallocate_NameMap(__p, __n, align_of::<NameMap>());
    }
}

impl allocator_CallTarget {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CallTarget, __n: usize) {
        __libcpp_deallocate_CallTarget(__p, __n, align_of::<CallTarget>());
    }
}

impl allocator_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CanonicalTypeIndex, __n: usize) {
        __libcpp_deallocate_CanonicalTypeIndex(__p, __n, align_of::<CanonicalTypeIndex>());
    }
}

impl __Cr_allocator_Value_b2e8c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ConstantExpressionInterface_Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_5360a(
            __p,
            __n,
            align_of::<ConstantExpressionInterface_Value>(),
        );
    }
}

impl allocator_CustomSectionOffset {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CustomSectionOffset, __n: usize) {
        __libcpp_deallocate_CustomSectionOffset(__p, __n, align_of::<CustomSectionOffset>());
    }
}

impl allocator_CachedDebuggingCode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugInfoImpl_CachedDebuggingCode, __n: usize) {
        __libcpp_deallocate_CachedDebuggingCode(__p, __n, align_of::<DebugInfoImpl_CachedDebuggingCode>());
    }
}

impl __Cr_allocator_Value_dfcb7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugSideTable_Entry_Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_16797(
            __p,
            __n,
            align_of::<DebugSideTable_Entry_Value>(),
        );
    }
}

impl __Cr_allocator_Entry_6c963 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugSideTable_Entry, __n: usize) {
        __Cr___libcpp_deallocate_Entry_Entry_ptr___element_count_usize_53_29afc(
            __p,
            __n,
            align_of::<DebugSideTable_Entry>(),
        );
    }
}

impl allocator_DeserializationUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DeserializationUnit, __n: usize) {
        __libcpp_deallocate_DeserializationUnit(__p, __n, align_of::<DeserializationUnit>());
    }
}

impl allocator_GlobalTraceEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GlobalTraceEntry, __n: usize) {
        __libcpp_deallocate_GlobalTraceEntry(__p, __n, align_of::<GlobalTraceEntry>());
    }
}

impl allocator_InliningTree_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut InliningTree, __n: usize) {
        __libcpp_deallocate_InliningTree_ptr(__p, __n, align_of::<*mut InliningTree>());
    }
}

impl allocator_LabelInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LabelInfo, __n: usize) {
        __libcpp_deallocate_LabelInfo(__p, __n, align_of::<LabelInfo>());
    }
}

impl allocator_LiftoffRegister {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LiftoffRegister, __n: usize) {
        __libcpp_deallocate_LiftoffRegister(__p, __n, align_of::<LiftoffRegister>());
    }
}

impl allocator_Slot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LiftoffStackSlots_Slot, __n: usize) {
        __libcpp_deallocate_Slot(__p, __n, align_of::<LiftoffStackSlots_Slot>());
    }
}

impl allocator_LiftoffVarState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LiftoffVarState, __n: usize) {
        __libcpp_deallocate_LiftoffVarState(__p, __n, align_of::<LiftoffVarState>());
    }
}

impl allocator_MemoryTraceEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryTraceEntry, __n: usize) {
        __libcpp_deallocate_MemoryTraceEntry(__p, __n, align_of::<MemoryTraceEntry>());
    }
}

impl allocator_ModuleTypeIndex {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ModuleTypeIndex, __n: usize) {
        __libcpp_deallocate_ModuleTypeIndex(__p, __n, align_of::<ModuleTypeIndex>());
    }
}

impl allocator_Line {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MultiLineStringBuilder_Line, __n: usize) {
        __libcpp_deallocate_Line(__p, __n, align_of::<MultiLineStringBuilder_Line>());
    }
}

impl allocator_CodeSpaceData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NativeModule_CodeSpaceData, __n: usize) {
        __libcpp_deallocate_CodeSpaceData(__p, __n, align_of::<NativeModule_CodeSpaceData>());
    }
}

impl allocator_RecGroup {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OffsetsProvider_RecGroup, __n: usize) {
        __libcpp_deallocate_RecGroup(__p, __n, align_of::<OffsetsProvider_RecGroup>());
    }
}

impl allocator_RefTypeKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RefTypeKind, __n: usize) {
        __libcpp_deallocate_RefTypeKind(__p, __n, align_of::<RefTypeKind>());
    }
}

impl allocator_TypeDefinition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypeDefinition, __n: usize) {
        __libcpp_deallocate_TypeDefinition(__p, __n, align_of::<TypeDefinition>());
    }
}

impl allocator_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut UnpublishedWasmCode, __n: usize) {
        __libcpp_deallocate_UnpublishedWasmCode(__p, __n, align_of::<UnpublishedWasmCode>());
    }
}

impl allocator_ValueType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ValueType, __n: usize) {
        __libcpp_deallocate_ValueType(__p, __n, align_of::<ValueType>());
    }
}

impl allocator_WasmCode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WasmCode, __n: usize) {
        __libcpp_deallocate_WasmCode_ptr(__p, __n, align_of::<*mut WasmCode>());
    }
}

impl allocator_WasmCompilationResult {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmCompilationResult, __n: usize) {
        __libcpp_deallocate_WasmCompilationResult(__p, __n, align_of::<WasmCompilationResult>());
    }
}

impl allocator_WasmCompilationUnit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmCompilationUnit, __n: usize) {
        __libcpp_deallocate_WasmCompilationUnit(__p, __n, align_of::<WasmCompilationUnit>());
    }
}

impl allocator_WasmDataSegment {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmDataSegment, __n: usize) {
        __libcpp_deallocate_WasmDataSegment(__p, __n, align_of::<WasmDataSegment>());
    }
}

impl allocator_WasmElemSegment {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmElemSegment, __n: usize) {
        __libcpp_deallocate_WasmElemSegment(__p, __n, align_of::<WasmElemSegment>());
    }
}

impl allocator_WasmExport {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmExport, __n: usize) {
        __libcpp_deallocate_WasmExport(__p, __n, align_of::<WasmExport>());
    }
}

impl allocator_WasmFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmFunction, __n: usize) {
        __libcpp_deallocate_WasmFunction(__p, __n, align_of::<WasmFunction>());
    }
}

impl allocator_WasmFunctionBuilder_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WasmFunctionBuilder, __n: usize) {
        __libcpp_deallocate_WasmFunctionBuilder_ptr(__p, __n, align_of::<*mut WasmFunctionBuilder>());
    }
}

impl allocator_WasmGlobal {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmGlobal, __n: usize) {
        __libcpp_deallocate_WasmGlobal(__p, __n, align_of::<WasmGlobal>());
    }
}

impl allocator_WasmImport {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmImport, __n: usize) {
        __libcpp_deallocate_WasmImport(__p, __n, align_of::<WasmImport>());
    }
}

impl allocator_WasmInitExpr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmInitExpr, __n: usize) {
        __libcpp_deallocate_WasmInitExpr(__p, __n, align_of::<WasmInitExpr>());
    }
}

impl allocator_WasmMemory {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmMemory, __n: usize) {
        __libcpp_deallocate_WasmMemory(__p, __n, align_of::<WasmMemory>());
    }
}

impl allocator_WasmStringRefLiteral {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmStringRefLiteral, __n: usize) {
        __libcpp_deallocate_WasmStringRefLiteral(__p, __n, align_of::<WasmStringRefLiteral>());
    }
}

impl allocator_WasmTable {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmTable, __n: usize) {
        __libcpp_deallocate_WasmTable(__p, __n, align_of::<WasmTable>());
    }
}

impl allocator_WasmTag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmTag, __n: usize) {
        __libcpp_deallocate_WasmTag(__p, __n, align_of::<WasmTag>());
    }
}

impl allocator_WellKnownImport {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WellKnownImport, __n: usize) {
        __libcpp_deallocate_WellKnownImport(__p, __n, align_of::<WellKnownImport>());
    }
}

impl allocator_WireBytesRef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WireBytesRef, __n: usize) {
        __libcpp_deallocate_WireBytesRef(__p, __n, align_of::<WireBytesRef>());
    }
}

impl allocator_ExportData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExportData, __n: usize) {
        __libcpp_deallocate_ExportData(__p, __n, align_of::<ExportData>());
    }
}

impl allocator_f089 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GarbageCollectionFullMainThreadIncrementalMark, __n: usize) {
        __libcpp_deallocate_5ac1(__p, __n, align_of::<GarbageCollectionFullMainThreadIncrementalMark>());
    }
}

impl allocator_27b1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GarbageCollectionFullMainThreadIncrementalSweep, __n: usize) {
        __libcpp_deallocate_931f(__p, __n, align_of::<GarbageCollectionFullMainThreadIncrementalSweep>());
    }
}

impl allocator_DelayedEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DefaultForegroundTaskRunner_DelayedEntry, __n: usize) {
        __libcpp_deallocate_DelayedEntry(__p, __n, align_of::<DefaultForegroundTaskRunner_DelayedEntry>());
    }
}

impl allocator_WorkerThread_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut DefaultWorkerThreadsTaskRunner_WorkerThread, __n: usize) {
        __libcpp_deallocate_WorkerThread_ptr(__p, __n, align_of::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>());
    }
}

impl allocator_Sampler_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Sampler, __n: usize) {
        __libcpp_deallocate_Sampler_ptr(__p, __n, align_of::<*mut Sampler>());
    }
}

impl __Cr_allocator_Segment_d2fd7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ErrorSupport_Segment, __n: usize) {
        __Cr___libcpp_deallocate_Segment_Segment_ptr___element_count_usize_53_f9fdb(
            __p,
            __n,
            align_of::<ErrorSupport_Segment>(),
        );
    }
}

impl allocator_EnvelopeEncoder {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EnvelopeEncoder, __n: usize) {
        __libcpp_deallocate_EnvelopeEncoder(__p, __n, align_of::<EnvelopeEncoder>());
    }
}

impl __Cr_allocator_State_ptr_7441a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut State, __n: usize) {
        __Cr___libcpp_deallocate_State_ptr_State_ptr_ptr___element_count_usize_53_f7117(
            __p,
            __n,
            align_of::<*mut State>(),
        );
    }
}

impl __Cr_allocator_State_e6ba3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut State, __n: usize) {
        __Cr___libcpp_deallocate_State_State_ptr___element_count_usize_53_d36a9(__p, __n, align_of::<State>());
    }
}

impl allocator_EntryMirror {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EntryMirror, __n: usize) {
        __libcpp_deallocate_EntryMirror(__p, __n, align_of::<EntryMirror>());
    }
}

impl allocator_DisassemblyChunk {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DisassemblyChunk, __n: usize) {
        __libcpp_deallocate_DisassemblyChunk(__p, __n, align_of::<DisassemblyChunk>());
    }
}

impl allocator_InternalPropertyMirror {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InternalPropertyMirror, __n: usize) {
        __libcpp_deallocate_InternalPropertyMirror(__p, __n, align_of::<InternalPropertyMirror>());
    }
}

impl allocator_PrivatePropertyMirror {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PrivatePropertyMirror, __n: usize) {
        __libcpp_deallocate_PrivatePropertyMirror(__p, __n, align_of::<PrivatePropertyMirror>());
    }
}

impl allocator_PropertyMirror {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PropertyMirror, __n: usize) {
        __libcpp_deallocate_PropertyMirror(__p, __n, align_of::<PropertyMirror>());
    }
}

impl allocator_String16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut String16, __n: usize) {
        __libcpp_deallocate_String16(__p, __n, align_of::<String16>());
    }
}

impl allocator_CachedScript_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut V8DebuggerAgentImpl_CachedScript, __n: usize) {
        __libcpp_deallocate_CachedScript_ptr(__p, __n, align_of::<*mut V8DebuggerAgentImpl_CachedScript>());
    }
}

impl allocator_CachedScript {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V8DebuggerAgentImpl_CachedScript, __n: usize) {
        __libcpp_deallocate_CachedScript(__p, __n, align_of::<V8DebuggerAgentImpl_CachedScript>());
    }
}

impl allocator_HeapSnapshotTask_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask, __n: usize) {
        __libcpp_deallocate_HeapSnapshotTask_ptr(__p, __n, align_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>());
    }
}

impl allocator_ProfileDescriptor {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V8ProfilerAgentImpl_ProfileDescriptor, __n: usize) {
        __libcpp_deallocate_ProfileDescriptor(__p, __n, align_of::<V8ProfilerAgentImpl_ProfileDescriptor>());
    }
}

impl allocator_V8StackFrame {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V8StackFrame, __n: usize) {
        __libcpp_deallocate_V8StackFrame(__p, __n, align_of::<V8StackFrame>());
    }
}

impl allocator_V8StackTraceId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V8StackTraceId, __n: usize) {
        __libcpp_deallocate_V8StackTraceId(__p, __n, align_of::<V8StackTraceId>());
    }
}

impl allocator_V8URLBreakpoint {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut V8URLBreakpoint, __n: usize) {
        __libcpp_deallocate_V8URLBreakpoint(__p, __n, align_of::<V8URLBreakpoint>());
    }
}

impl allocator_ContainerState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ValueParserHandler_ContainerState, __n: usize) {
        __libcpp_deallocate_ContainerState(__p, __n, align_of::<ValueParserHandler_ContainerState>());
    }
}

impl allocator_DictionaryValue_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut DictionaryValue, __n: usize) {
        __libcpp_deallocate_DictionaryValue_ptr(__p, __n, align_of::<*mut DictionaryValue>());
    }
}

impl allocator_fn {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        __n: usize,
    ) {
        __libcpp_deallocate_fn(__p, __n, align_of::<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>());
    }
}

impl allocator_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut rt::c_void, __n: usize) {
        __libcpp_deallocate_void_ptr(__p, __n, align_of::<*mut rt::c_void>());
    }
}

#[inline]
pub unsafe fn op_eq_i8_i8(p1: allocator_i8, p2: allocator_i8) -> bool { true }

#[inline]
pub unsafe fn op_eq_f893(p1: allocator_560f, p2: allocator_560f) -> bool { true }

#[inline]
pub unsafe fn op_eq_0b05(p1: allocator_a281, p2: allocator_a281) -> bool { true }

#[inline]
pub unsafe fn op_eq_1f34(p1: allocator_772a, p2: allocator_772a) -> bool { true }

#[inline]
pub unsafe fn op_eq_a572(p1: allocator_d52f, p2: allocator_d52f) -> bool { true }

#[inline]
pub unsafe fn op_eq_MutablePage_ptr_MutablePage_ptr(
    p1: allocator_MutablePage_ptr,
    p2: allocator_MutablePage_ptr,
) -> bool {
    true
}

#[inline]
pub unsafe fn op_eq_NormalPage_ptr_NormalPage_ptr(
    p1: __Cr_allocator_NormalPage_ptr_7e188,
    p2: __Cr_allocator_NormalPage_ptr_7e188,
) -> bool {
    true
}

#[inline]
pub unsafe fn op_eq_Segment_Segment(p1: __Cr_allocator_Segment_030b8, p2: __Cr_allocator_Segment_030b8) -> bool { true }

#[inline]
pub unsafe fn op_eq_fbb0(p1: allocator_UnpublishedWasmCode, p2: allocator_UnpublishedWasmCode) -> bool { true }

#[inline]
pub unsafe fn op_eq_WireBytesRef_WireBytesRef(p1: allocator_WireBytesRef, p2: allocator_WireBytesRef) -> bool { true }

#[inline]
pub unsafe fn op_eq_DelayedEntry_DelayedEntry(p1: allocator_DelayedEntry, p2: allocator_DelayedEntry) -> bool { true }

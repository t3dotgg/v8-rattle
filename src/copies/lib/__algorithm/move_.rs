//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__algorithm::for_each_segment::{__for_each_segment_2658, __for_each_segment_c9ef};
use crate::lib::__algorithm::in_out_result::__in_out_result_string_ptr_string_ptr;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__memory::shared_ptr::shared_ptr_StackFrame;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::regex::__state_i8;
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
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
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_4cf62,
    __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_ac80d,
    __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_f7ff7,
    __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_49062,
    __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_00590,
    __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_1735d,
    __copy_move_unwrap_iters_0261, __copy_move_unwrap_iters_02f5, __copy_move_unwrap_iters_06df,
    __copy_move_unwrap_iters_0787, __copy_move_unwrap_iters_0934, __copy_move_unwrap_iters_09c4,
    __copy_move_unwrap_iters_0b7e, __copy_move_unwrap_iters_140b, __copy_move_unwrap_iters_156a,
    __copy_move_unwrap_iters_16f1, __copy_move_unwrap_iters_1afd, __copy_move_unwrap_iters_1bc0,
    __copy_move_unwrap_iters_1ca3, __copy_move_unwrap_iters_1fea, __copy_move_unwrap_iters_29d5,
    __copy_move_unwrap_iters_2a38, __copy_move_unwrap_iters_2d9e, __copy_move_unwrap_iters_2ea6,
    __copy_move_unwrap_iters_2f9a, __copy_move_unwrap_iters_33fe, __copy_move_unwrap_iters_35bc,
    __copy_move_unwrap_iters_373d, __copy_move_unwrap_iters_393d, __copy_move_unwrap_iters_3ae3,
    __copy_move_unwrap_iters_3d26, __copy_move_unwrap_iters_3d57, __copy_move_unwrap_iters_3db0,
    __copy_move_unwrap_iters_3f2f, __copy_move_unwrap_iters_4201, __copy_move_unwrap_iters_424b,
    __copy_move_unwrap_iters_42e0, __copy_move_unwrap_iters_46fc, __copy_move_unwrap_iters_48a6,
    __copy_move_unwrap_iters_48f0, __copy_move_unwrap_iters_4910, __copy_move_unwrap_iters_4c18,
    __copy_move_unwrap_iters_4c8e, __copy_move_unwrap_iters_4d9a, __copy_move_unwrap_iters_5096,
    __copy_move_unwrap_iters_54f3, __copy_move_unwrap_iters_554e, __copy_move_unwrap_iters_5654,
    __copy_move_unwrap_iters_5ae0, __copy_move_unwrap_iters_5c4f, __copy_move_unwrap_iters_5eec,
    __copy_move_unwrap_iters_5efb, __copy_move_unwrap_iters_60c0, __copy_move_unwrap_iters_6113,
    __copy_move_unwrap_iters_64c2, __copy_move_unwrap_iters_6668, __copy_move_unwrap_iters_68dc,
    __copy_move_unwrap_iters_6aeb, __copy_move_unwrap_iters_6c88, __copy_move_unwrap_iters_6ea4,
    __copy_move_unwrap_iters_6f65, __copy_move_unwrap_iters_72c7, __copy_move_unwrap_iters_774e,
    __copy_move_unwrap_iters_7cfc, __copy_move_unwrap_iters_7fa9, __copy_move_unwrap_iters_8147,
    __copy_move_unwrap_iters_81c3, __copy_move_unwrap_iters_851a, __copy_move_unwrap_iters_87c0,
    __copy_move_unwrap_iters_8923, __copy_move_unwrap_iters_8a8e, __copy_move_unwrap_iters_8b81,
    __copy_move_unwrap_iters_8c3a, __copy_move_unwrap_iters_8d92, __copy_move_unwrap_iters_8dc6,
    __copy_move_unwrap_iters_94af, __copy_move_unwrap_iters_9538, __copy_move_unwrap_iters_95c9,
    __copy_move_unwrap_iters_9993, __copy_move_unwrap_iters_9d31, __copy_move_unwrap_iters_9ea1,
    __copy_move_unwrap_iters_a0a6, __copy_move_unwrap_iters_a53c, __copy_move_unwrap_iters_a91f,
    __copy_move_unwrap_iters_acd6, __copy_move_unwrap_iters_ad47, __copy_move_unwrap_iters_adfc,
    __copy_move_unwrap_iters_aef9, __copy_move_unwrap_iters_af8c, __copy_move_unwrap_iters_b30f,
    __copy_move_unwrap_iters_b449, __copy_move_unwrap_iters_b47e, __copy_move_unwrap_iters_b54c,
    __copy_move_unwrap_iters_b580, __copy_move_unwrap_iters_b5a0, __copy_move_unwrap_iters_b6c7,
    __copy_move_unwrap_iters_b6e7, __copy_move_unwrap_iters_b82b, __copy_move_unwrap_iters_b8c4,
    __copy_move_unwrap_iters_b934, __copy_move_unwrap_iters_bb17, __copy_move_unwrap_iters_bcb0,
    __copy_move_unwrap_iters_bec3, __copy_move_unwrap_iters_bee1, __copy_move_unwrap_iters_c007,
    __copy_move_unwrap_iters_c0b0, __copy_move_unwrap_iters_c19e, __copy_move_unwrap_iters_c22f,
    __copy_move_unwrap_iters_c287, __copy_move_unwrap_iters_c2f4, __copy_move_unwrap_iters_c4dc,
    __copy_move_unwrap_iters_c8bf, __copy_move_unwrap_iters_cbed, __copy_move_unwrap_iters_cd2b,
    __copy_move_unwrap_iters_cdae, __copy_move_unwrap_iters_cdd5, __copy_move_unwrap_iters_cea3,
    __copy_move_unwrap_iters_cebd, __copy_move_unwrap_iters_d269, __copy_move_unwrap_iters_d771,
    __copy_move_unwrap_iters_d7c8, __copy_move_unwrap_iters_d8dd, __copy_move_unwrap_iters_dc29,
    __copy_move_unwrap_iters_de26, __copy_move_unwrap_iters_e10e, __copy_move_unwrap_iters_e18f,
    __copy_move_unwrap_iters_e2e7, __copy_move_unwrap_iters_e411, __copy_move_unwrap_iters_e512,
    __copy_move_unwrap_iters_e67b, __copy_move_unwrap_iters_e71d, __copy_move_unwrap_iters_e8ed,
    __copy_move_unwrap_iters_eb36, __copy_move_unwrap_iters_ee65, __copy_move_unwrap_iters_ef7a,
    __copy_move_unwrap_iters_f399, __copy_move_unwrap_iters_f51e, __copy_move_unwrap_iters_f55f,
    __copy_move_unwrap_iters_f66f, __copy_move_unwrap_iters_f6d9, __copy_move_unwrap_iters_f954,
    __copy_move_unwrap_iters_fcde, __copy_move_unwrap_iters_fdfb, __copy_move_unwrap_iters_ff04,
    __copy_trivial_impl_06e1, __copy_trivial_impl_097f, __copy_trivial_impl_106d, __copy_trivial_impl_2247,
    __copy_trivial_impl_25d2, __copy_trivial_impl_2dbd, __copy_trivial_impl_2f5f, __copy_trivial_impl_3143,
    __copy_trivial_impl_3cb7, __copy_trivial_impl_45ba, __copy_trivial_impl_49b3, __copy_trivial_impl_51dc,
    __copy_trivial_impl_5993, __copy_trivial_impl_5c31, __copy_trivial_impl_5fb0, __copy_trivial_impl_643b,
    __copy_trivial_impl_6ac3, __copy_trivial_impl_6c2c, __copy_trivial_impl_6e32, __copy_trivial_impl_6f28,
    __copy_trivial_impl_75a1, __copy_trivial_impl_7a3d, __copy_trivial_impl_7f26, __copy_trivial_impl_8270,
    __copy_trivial_impl_849a, __copy_trivial_impl_8bf9, __copy_trivial_impl_9030, __copy_trivial_impl_92b1,
    __copy_trivial_impl_9ca1, __copy_trivial_impl_AddressRegion_AddressRegion,
    __copy_trivial_impl_BasePage_ptr_BasePage_ptr, __copy_trivial_impl_CachedScript_ptr_db06,
    __copy_trivial_impl_CaseInfo_CaseInfo, __copy_trivial_impl_Case_Case, __copy_trivial_impl_Cluster_ptr_Cluster_ptr,
    __copy_trivial_impl_EntryInfo_EntryInfo, __copy_trivial_impl_HeapBase_ptr_HeapBase_ptr,
    __copy_trivial_impl_HeapEntry_ptr_HeapEntry_ptr, __copy_trivial_impl_Instruction_ptr_Instruction_ptr,
    __copy_trivial_impl_Job_ptr_Job_ptr, __copy_trivial_impl_LargePage_ptr_LargePage_ptr,
    __copy_trivial_impl_MoveListener_ptr_677f, __copy_trivial_impl_MutablePage_ptr_MutablePage_ptr,
    __copy_trivial_impl_Node_ptr_ptr_Node_ptr_ptr, __copy_trivial_impl_NormalPage_ptr_NormalPage_ptr,
    __copy_trivial_impl_OpIndex_ptr_OpIndex_ptr, __copy_trivial_impl_PreFinalizer_PreFinalizer,
    __copy_trivial_impl_RpoNumber_ptr_RpoNumber_ptr, __copy_trivial_impl_SampleInfo_ptr_SampleInfo_ptr,
    __copy_trivial_impl_Sampler_ptr_Sampler_ptr, __copy_trivial_impl_SnapshotData_ptr_20b5,
    __copy_trivial_impl_SnapshotData_ptr_2e17, __copy_trivial_impl_SnapshotData_ptr_2e83,
    __copy_trivial_impl_SnapshotData_ptr_4243, __copy_trivial_impl_SnapshotData_ptr_4785,
    __copy_trivial_impl_SnapshotData_ptr_8ac4, __copy_trivial_impl_SnapshotData_ptr_a497,
    __copy_trivial_impl_SnapshotData_ptr_b5df, __copy_trivial_impl_SnapshotData_ptr_d5f3,
    __copy_trivial_impl_SnapshotData_ptr_f066, __copy_trivial_impl_SnapshotData_ptr_f4ee,
    __copy_trivial_impl_SpillSlotInfo_SpillSlotInfo, __copy_trivial_impl_Tree_ptr_Tree_ptr,
    __copy_trivial_impl_Value_Value, __copy_trivial_impl_WasmExport_WasmExport, __copy_trivial_impl_Zone_ptr_Zone_ptr,
    __copy_trivial_impl___state_i8_ptr___state_i8_ptr, __copy_trivial_impl_a074, __copy_trivial_impl_a25e,
    __copy_trivial_impl_a887, __copy_trivial_impl_a937, __copy_trivial_impl_ade6, __copy_trivial_impl_bf5a,
    __copy_trivial_impl_c48a, __copy_trivial_impl_c74a, __copy_trivial_impl_c7d2, __copy_trivial_impl_cd28,
    __copy_trivial_impl_d1f7, __copy_trivial_impl_d3fc, __copy_trivial_impl_d6a9, __copy_trivial_impl_e209,
    __copy_trivial_impl_e3bf, __copy_trivial_impl_f263, __copy_trivial_impl_f32_f32, __copy_trivial_impl_f541,
    __copy_trivial_impl_f64_f64, __copy_trivial_impl_faba, __copy_trivial_impl_fn_fn, __copy_trivial_impl_i32_i32,
    __copy_trivial_impl_i32_ptr_i32_ptr, __copy_trivial_impl_u32_u32, __copy_trivial_impl_usize_ptr_usize_ptr,
    __copy_trivial_impl_usize_usize,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68, __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b,
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd, __Cr___in_out_result_Value_ptr_Value_ptr_1dce8,
    __in_out_result_001b, __in_out_result_0264, __in_out_result_026b, __in_out_result_02b8, __in_out_result_0387,
    __in_out_result_059a, __in_out_result_05c8, __in_out_result_06da, __in_out_result_0737, __in_out_result_08ad,
    __in_out_result_0abd, __in_out_result_0c40, __in_out_result_0ea0, __in_out_result_16f0, __in_out_result_215e,
    __in_out_result_217f, __in_out_result_2319, __in_out_result_25de, __in_out_result_267c, __in_out_result_2730,
    __in_out_result_29bb, __in_out_result_2a09, __in_out_result_2e9b, __in_out_result_2efa, __in_out_result_3625,
    __in_out_result_391a, __in_out_result_3a21, __in_out_result_3c26, __in_out_result_3ef7, __in_out_result_3ffb,
    __in_out_result_40ad, __in_out_result_4353, __in_out_result_4c46, __in_out_result_4ed0, __in_out_result_4fa3,
    __in_out_result_4fb4, __in_out_result_535d, __in_out_result_5414, __in_out_result_5596, __in_out_result_5f1b,
    __in_out_result_6091, __in_out_result_67e9, __in_out_result_683b, __in_out_result_68b3, __in_out_result_6aa4,
    __in_out_result_6eed, __in_out_result_7040, __in_out_result_7934, __in_out_result_7d22, __in_out_result_7f9c,
    __in_out_result_80c2, __in_out_result_82af, __in_out_result_84bb, __in_out_result_85a9, __in_out_result_87c7,
    __in_out_result_8c2d, __in_out_result_8d5c, __in_out_result_8d70, __in_out_result_9038, __in_out_result_947e,
    __in_out_result_94b5, __in_out_result_96a3, __in_out_result_9723, __in_out_result_982e, __in_out_result_99ce,
    __in_out_result_9b12, __in_out_result_BasePage_ptr_ptr_b9d9, __in_out_result_CaseInfo_ptr_2337,
    __in_out_result_CaseInfo_ptr_CaseInfo_ptr, __in_out_result_Case_ptr_Case_ptr,
    __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr, __in_out_result_EntryInfo_ptr_EntryInfo_ptr,
    __in_out_result_FrameSummary_ptr_993d, __in_out_result_HeapBase_ptr_ptr_096a,
    __in_out_result_Job_ptr_ptr_Job_ptr_ptr, __in_out_result_Node_ptr_ptr_ptr_9dcd,
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr, __in_out_result_PooledPage_ptr_PooledPage_ptr,
    __in_out_result_PreFinalizer_ptr_92f9, __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr,
    __in_out_result_String16_ptr_String16_ptr, __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr,
    __in_out_result_WasmExport_ptr_33b2, __in_out_result_WasmExport_ptr_WasmExport_ptr,
    __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr, __in_out_result_a148, __in_out_result_a235, __in_out_result_a4b9,
    __in_out_result_a75f, __in_out_result_ab66, __in_out_result_b60e, __in_out_result_b64d, __in_out_result_b88b,
    __in_out_result_bb94, __in_out_result_be2c, __in_out_result_bf79, __in_out_result_c155, __in_out_result_c35e,
    __in_out_result_c4be, __in_out_result_ca00, __in_out_result_cb32, __in_out_result_cb6d, __in_out_result_cb83,
    __in_out_result_d0bc, __in_out_result_d17a, __in_out_result_d65c, __in_out_result_d763, __in_out_result_d8d4,
    __in_out_result_dea6, __in_out_result_deec, __in_out_result_e21d, __in_out_result_e4d9, __in_out_result_e60d,
    __in_out_result_e962, __in_out_result_e9af, __in_out_result_e9ea, __in_out_result_eae9, __in_out_result_ebd2,
    __in_out_result_ef91, __in_out_result_efff, __in_out_result_f299, __in_out_result_f32_ptr_f32_ptr,
    __in_out_result_f59a, __in_out_result_f5a7, __in_out_result_f64_ptr_f64_ptr, __in_out_result_f698,
    __in_out_result_f82d, __in_out_result_f9b0, __in_out_result_fb10, __in_out_result_fc06,
    __in_out_result_fn_ptr_fn_ptr, __in_out_result_i32_ptr_i32_ptr, __in_out_result_i32_ptr_ptr_i32_ptr_ptr,
    __in_out_result_u32_ptr_u32_ptr, __in_out_result_usize_ptr_ptr_usize_ptr_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_4cbc, op_ne_7ef1, op_ne_91af, op_ne_CaseInfo_ptr_CaseInfo_ptr, op_ne_Case_ptr_Case_ptr,
    op_ne_Tree_ptr_ptr_Tree_ptr_ptr, op_ne_WasmExport_ptr_WasmExport_ptr, reverse_iterator_1bb5, reverse_iterator_542c,
    reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr, reverse_iterator_Tree_ptr_ptr,
    reverse_iterator_WasmExport_ptr, reverse_iterator___wrap_iter_CaseInfo_ptr,
    reverse_iterator___wrap_iter_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_f23d,
    reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_ed40,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile,
    unique_ptr_DelayedEventBase, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef,
    pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32, pair_const_PendingAssessment_ptr_i32, pair_i32_Node_ptr,
    pair_i32_V8StackTraceId, pair_i32_usize, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits_2ba1, __segmented_iterator_traits_8568,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweepingOnMutatorThreadObserver;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo};
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::snapshot::sort_builtins::Cluster;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::json::State;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_b986(
        self,
        mut __first: *mut BasicPersistent_MicrotaskQueue_1c92,
        __last: *mut BasicPersistent_MicrotaskQueue_1c92,
        mut __result: *mut BasicPersistent_MicrotaskQueue_1c92,
    ) -> __in_out_result_85a9 {
        while __first != __last {
            BasicPersistent_MicrotaskQueue_1c92::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_43ff(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_85a9 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_02a5(
        self,
        mut __first: *mut pair_i32_usize,
        __last: *mut pair_i32_usize,
        mut __result: *mut pair_i32_usize,
    ) -> __in_out_result_96a3 {
        while __first != __last {
            pair_i32_usize::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_usize_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_96a3 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_46be(
        self,
        mut __first: *mut pair_i32_Node_ptr,
        __last: *mut pair_i32_Node_ptr,
        mut __result: *mut pair_i32_Node_ptr,
    ) -> __in_out_result_2730 {
        while __first != __last {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2730 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_38da(
        self,
        mut __first: *mut pair_span_const_u8_span_const_u8,
        __last: *mut pair_span_const_u8_span_const_u8,
        mut __result: *mut pair_span_const_u8_span_const_u8,
    ) -> __in_out_result_87c7 {
        while __first != __last {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_c0ff(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_87c7 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_539e(
        self,
        mut __first: *mut pair_span_const_u8_f2cd,
        __last: *mut pair_span_const_u8_f2cd,
        mut __result: *mut pair_span_const_u8_f2cd,
    ) -> __in_out_result_0387 {
        while __first != __last {
            pair_span_const_u8_f2cd::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_1627(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_0387 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_209d(
        self,
        mut __first: *mut __Cr_pair_fn_void_ptr_0232b,
        __last: *mut __Cr_pair_fn_void_ptr_0232b,
        mut __result: *mut __Cr_pair_fn_void_ptr_0232b,
    ) -> __in_out_result_b60e {
        while __first != __last {
            __Cr_pair_fn_void_ptr_0232b::op_assign(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_d33b2(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_b60e { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9d53(
        self,
        mut __first: *mut pair_InstanceType_MapRef,
        __last: *mut pair_InstanceType_MapRef,
        mut __result: *mut pair_InstanceType_MapRef,
    ) -> __in_out_result_e21d {
        while __first != __last {
            pair_InstanceType_MapRef::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_093a(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_e21d { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2055(
        self,
        mut __first: *mut pair_Nestability_unique_ptr_Task,
        __last: *mut pair_Nestability_unique_ptr_Task,
        mut __result: *mut pair_Nestability_unique_ptr_Task,
    ) -> __in_out_result_6aa4 {
        while __first != __last {
            pair_Nestability_unique_ptr_Task::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_116c(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_6aa4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_60fc(
        self,
        mut __first: *mut __Cr_pair_fn_void_ptr_b2c61,
        __last: *mut __Cr_pair_fn_void_ptr_b2c61,
        mut __result: *mut __Cr_pair_fn_void_ptr_b2c61,
    ) -> __in_out_result_3c26 {
        while __first != __last {
            __Cr_pair_fn_void_ptr_b2c61::op_assign(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_07248(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_3c26 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2db0(
        self,
        mut __first: *mut __Cr_pair_fn_void_ptr_77475,
        __last: *mut __Cr_pair_fn_void_ptr_77475,
        mut __result: *mut __Cr_pair_fn_void_ptr_77475,
    ) -> __in_out_result_5414 {
        while __first != __last {
            __Cr_pair_fn_void_ptr_77475::__Cr_op_assign_pair_fn_void_ptr_ref_95897(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_75e75(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_5414 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2721(
        self,
        mut __first: reverse_iterator_pair_i32_Node_ptr_ptr,
        __last: reverse_iterator_pair_i32_Node_ptr_ptr,
        mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    ) -> __in_out_result_cb6d {
        while op_ne_7ef1(__first, __last) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first);
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_cb6d { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_44a2(
        self,
        mut __first: reverse_iterator_1bb5,
        __last: reverse_iterator_1bb5,
        mut __result: reverse_iterator_542c,
    ) -> __in_out_result_02b8 {
        while op_ne_4cbc(__first, __last) {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_db00(__first),
            );
            reverse_iterator_1bb5::op_inc(&raw mut __first);
            reverse_iterator_542c::op_inc(&raw mut __result);
        }
        __in_out_result_02b8 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1404(
        self,
        mut __first: reverse_iterator_ca97,
        __last: reverse_iterator_ca97,
        mut __result: reverse_iterator_f23d,
    ) -> __in_out_result_08ad {
        while op_ne_91af(__first, __last) {
            pair_span_const_u8_f2cd::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_fa47(__first),
            );
            reverse_iterator_ca97::op_inc(&raw mut __first);
            reverse_iterator_f23d::op_inc(&raw mut __result);
        }
        __in_out_result_08ad { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_bbe1(
        self,
        mut __first: reverse_iterator_CaseInfo_ptr,
        __last: reverse_iterator_CaseInfo_ptr,
        mut __result: reverse_iterator___wrap_iter_CaseInfo_ptr,
    ) -> __in_out_result_bf79 {
        while op_ne_CaseInfo_ptr_CaseInfo_ptr(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_1699(__first);
            reverse_iterator_CaseInfo_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_bf79 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_3f62(
        self,
        mut __first: reverse_iterator_Case_ptr,
        __last: reverse_iterator_Case_ptr,
        mut __result: reverse_iterator_Case_ptr,
    ) -> __in_out_result_9038 {
        while op_ne_Case_ptr_Case_ptr(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_reverse_iterator_Case_ptr_ref_0(__first);
            reverse_iterator_Case_ptr::op_inc(&raw mut __first);
            reverse_iterator_Case_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_9038 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ae8c(
        self,
        mut __first: reverse_iterator_Tree_ptr_ptr,
        __last: reverse_iterator_Tree_ptr_ptr,
        mut __result: reverse_iterator_Tree_ptr_ptr,
    ) -> __in_out_result_5f1b {
        while op_ne_Tree_ptr_ptr_Tree_ptr_ptr(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5974(__first);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __first);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_5f1b { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_3259(
        self,
        mut __first: reverse_iterator_WasmExport_ptr,
        __last: reverse_iterator_WasmExport_ptr,
        mut __result: reverse_iterator___wrap_iter_WasmExport_ptr,
    ) -> __in_out_result_84bb {
        while op_ne_WasmExport_ptr_WasmExport_ptr(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_16fa(__first);
            reverse_iterator_WasmExport_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_84bb { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_179f(
        self,
        mut __first: *mut shared_ptr_StackFrame,
        __last: *mut shared_ptr_StackFrame,
        mut __result: *mut shared_ptr_StackFrame,
    ) -> __in_out_result_bb94 {
        while __first != __last {
            shared_ptr_StackFrame::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_shared_ptr_StackFrame_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_bb94 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_44_05b98(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result_string_ptr_string_ptr {
        while __first != __last {
            string::__Cr_op_assign_string_ref_7549b(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ead3(
        self,
        mut __first: *mut tuple_ValueNode_ptr_i32,
        __last: *mut tuple_ValueNode_ptr_i32,
        mut __result: *mut tuple_ValueNode_ptr_i32,
    ) -> __in_out_result_cb32 {
        while __first != __last {
            tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_95695(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_429f(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_cb32 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ecdd(
        self,
        mut __first: *mut unique_ptr_array_PersistentNode_256,
        __last: *mut unique_ptr_array_PersistentNode_256,
        mut __result: *mut unique_ptr_array_PersistentNode_256,
    ) -> __in_out_result_dea6 {
        while __first != __last {
            unique_ptr_array_PersistentNode_256::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_6c32(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_dea6 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_0752(
        self,
        mut __first: *mut unique_ptr_CpuProfile,
        __last: *mut unique_ptr_CpuProfile,
        mut __result: *mut unique_ptr_CpuProfile,
    ) -> __in_out_result_267c {
        while __first != __last {
            unique_ptr_CpuProfile::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_CpuProfile_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_267c { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_40a0(
        self,
        mut __first: *mut unique_ptr_HeapSnapshot,
        __last: *mut unique_ptr_HeapSnapshot,
        mut __result: *mut unique_ptr_HeapSnapshot,
    ) -> __in_out_result_0737 {
        while __first != __last {
            unique_ptr_HeapSnapshot::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_ced4(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_0737 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_0987(
        self,
        mut __first: *mut unique_ptr_CompilationEventCallback,
        __last: *mut unique_ptr_CompilationEventCallback,
        mut __result: *mut unique_ptr_CompilationEventCallback,
    ) -> __in_out_result_f299 {
        while __first != __last {
            unique_ptr_CompilationEventCallback::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_09b9(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_f299 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_e5d8(
        self,
        mut __first: *mut unique_ptr_Inspectable,
        __last: *mut unique_ptr_Inspectable,
        mut __result: *mut unique_ptr_Inspectable,
    ) -> __in_out_result_25de {
        while __first != __last {
            unique_ptr_Inspectable::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_Inspectable_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_25de { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_FrameSummary_ptr_567b(
        self,
        mut __first: *mut FrameSummary,
        __last: *mut FrameSummary,
        mut __result: *mut FrameSummary,
    ) -> __in_out_result_FrameSummary_ptr_993d {
        while __first != __last {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_FrameSummary_ptr_ref_0(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_FrameSummary_ptr_993d { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9f2f(
        self,
        mut __first: *mut MemoryPool_PooledVirtualMemory,
        __last: *mut MemoryPool_PooledVirtualMemory,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result_7040 {
        while __first != __last {
            MemoryPool_PooledVirtualMemory::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_PooledVirtualMemory_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_7040 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_PooledPage_ptr_1026(
        self,
        mut __first: *mut PooledPage,
        __last: *mut PooledPage,
        mut __result: *mut PooledPage,
    ) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
        while __first != __last {
            PooledPage::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_PooledPage_ptr_ref_0(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_PooledPage_ptr_PooledPage_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_75b2(
        self,
        mut __first: *mut WeakScriptHandle,
        __last: *mut WeakScriptHandle,
        mut __result: *mut WeakScriptHandle,
    ) -> __in_out_result_ca00 {
        while __first != __last {
            WeakScriptHandle::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_WeakScriptHandle_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_ca00 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_97a6(
        self,
        mut __first: *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut DebugInfoImpl_CachedDebuggingCode,
        mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __in_out_result_d763 {
        while __first != __last {
            DebugInfoImpl_CachedDebuggingCode::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_CachedDebuggingCode_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_d763 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_String16_ptr_0054(
        self,
        mut __first: *mut String16,
        __last: *mut String16,
        mut __result: *mut String16,
    ) -> __in_out_result_String16_ptr_String16_ptr {
        while __first != __last {
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_String16_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_String16_ptr_String16_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5aa5(
        self,
        mut __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        mut __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> __in_out_result_fb10 {
        while __first != __last {
            V8ProfilerAgentImpl_ProfileDescriptor::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_ProfileDescriptor_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_fb10 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_b94c(
        self,
        __first: __deque_iterator_fe89,
        __last: __deque_iterator_fe89,
        mut __result: __deque_iterator_fe89,
    ) -> __in_out_result_cb83 {
        __for_each_segment_2658(
            __first,
            __last,
            __move_impl__ClassicAlgPolicy_call_b94c_Lambda { __result: &raw mut __result },
        );
        __in_out_result_cb83 { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f0f5(
        self,
        __first: __deque_iterator_31f5,
        __last: __deque_iterator_31f5,
        mut __result: __deque_iterator_31f5,
    ) -> __in_out_result_7f9c {
        __for_each_segment_c9ef(
            __first,
            __last,
            __move_impl__ClassicAlgPolicy_call_f0f5_Lambda { __result: &raw mut __result },
        );
        __in_out_result_7f9c { __in_: __last, __out_: __result }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl__ClassicAlgPolicy_call_f0f5_Lambda {
    pub __result: *mut __deque_iterator_31f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl__ClassicAlgPolicy_call_b94c_Lambda {
    pub __result: *mut __deque_iterator_fe89,
}

impl __move_impl__ClassicAlgPolicy_call_b94c_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut pair_Nestability_unique_ptr_Task,
        __llast: *mut pair_Nestability_unique_ptr_Task,
    ) {
        *(*this).__result = __move_9f8f(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_impl__ClassicAlgPolicy_call_f0f5_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut *mut TurbofanCompilationJob,
        __llast: *mut *mut TurbofanCompilationJob,
    ) {
        *(*this).__result = __move_67a7(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_cc83(
        self,
        mut __first: *mut pair_Nestability_unique_ptr_Task,
        __last: *mut pair_Nestability_unique_ptr_Task,
        __result: __deque_iterator_fe89,
    ) -> __in_out_result_8d70 {
        if __first == __last {
            return __in_out_result_8d70 { __in_: __first, __out_: __result };
        }
        let mut local_first = __segmented_iterator_traits_8568::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits_8568::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits_8568::__end(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters = __move_aa91(__first, __first.offset(size), local_first);
            __first = iters.__in_;
            if __first == __last {
                return __in_out_result_8d70 {
                    __in_: __first,
                    __out_: __segmented_iterator_traits_8568::__compose(segment_iterator, iters.__out_),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits_8568::__begin(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_2182(
        self,
        mut __first: *mut *mut TurbofanCompilationJob,
        __last: *mut *mut TurbofanCompilationJob,
        __result: __deque_iterator_31f5,
    ) -> __in_out_result_8c2d {
        if __first == __last {
            return __in_out_result_8c2d { __in_: __first, __out_: __result };
        }
        let mut local_first = __segmented_iterator_traits_2ba1::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits_2ba1::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits_2ba1::__end(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters = __move_9272(__first, __first.offset(size), local_first);
            __first = iters.__in_;
            if __first == __last {
                return __in_out_result_8c2d {
                    __in_: __first,
                    __out_: __segmented_iterator_traits_2ba1::__compose(segment_iterator, iters.__out_),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits_2ba1::__begin(segment_iterator);
        }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_59be8(
        self,
        __first: *mut *mut Formatter_State,
        __last: *mut *mut Formatter_State,
        __result: *mut *mut Formatter_State,
    ) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
        __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_1735d(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_BasePage_ptr_BasePage_ptr_0(
        self,
        __first: *mut *mut BasePage,
        __last: *mut *mut BasePage,
        __result: *mut *mut BasePage,
    ) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
        __copy_trivial_impl_BasePage_ptr_BasePage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_HeapBase_ptr_HeapBase_ptr_0(
        self,
        __first: *mut *mut HeapBase,
        __last: *mut *mut HeapBase,
        __result: *mut *mut HeapBase,
    ) -> __in_out_result_HeapBase_ptr_ptr_096a {
        __copy_trivial_impl_HeapBase_ptr_HeapBase_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_MoveListener_ptr_a34e(
        self,
        __first: *mut *mut MoveListener,
        __last: *mut *mut MoveListener,
        __result: *mut *mut MoveListener,
    ) -> __in_out_result_be2c {
        __copy_trivial_impl_MoveListener_ptr_677f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_PreFinalizer_PreFinalizer_0(
        self,
        __first: *mut PreFinalizer,
        __last: *mut PreFinalizer,
        __result: *mut PreFinalizer,
    ) -> __in_out_result_PreFinalizer_ptr_92f9 {
        __copy_trivial_impl_PreFinalizer_PreFinalizer(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d4b9(
        self,
        __first: *mut *mut StatsCollector_AllocationObserver,
        __last: *mut *mut StatsCollector_AllocationObserver,
        __result: *mut *mut StatsCollector_AllocationObserver,
    ) -> __in_out_result_e9ea {
        __copy_trivial_impl_106d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2f0a(
        self,
        __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
        __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
        __result: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) -> __in_out_result_ebd2 {
        __copy_trivial_impl_8bf9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f64_f64_0(
        self,
        __first: *mut f64,
        __last: *mut f64,
        __result: *mut f64,
    ) -> __in_out_result_f64_ptr_f64_ptr {
        __copy_trivial_impl_f64_f64(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f32_f32_0(
        self,
        __first: *mut f32,
        __last: *mut f32,
        __result: *mut f32,
    ) -> __in_out_result_f32_ptr_f32_ptr {
        __copy_trivial_impl_f32_f32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr_0(
        self,
        __first: *mut *mut i32,
        __last: *mut *mut i32,
        __result: *mut *mut i32,
    ) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __copy_trivial_impl_i32_ptr_i32_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_i32_0(
        self,
        __first: *mut i32,
        __last: *mut i32,
        __result: *mut i32,
    ) -> __in_out_result_i32_ptr_i32_ptr {
        __copy_trivial_impl_i32_i32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call___state_i8_ptr___state_i8_ptr_0(
        self,
        __first: *mut *mut __state_i8,
        __last: *mut *mut __state_i8,
        __result: *mut *mut __state_i8,
    ) -> __in_out_result_c4be {
        __copy_trivial_impl___state_i8_ptr___state_i8_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7e10(
        self,
        __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
        __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
        __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
    ) -> __in_out_result_16f0 {
        __copy_trivial_impl_45ba(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2d8c(
        self,
        __first: *mut *mut pair_i32_V8StackTraceId,
        __last: *mut *mut pair_i32_V8StackTraceId,
        __result: *mut *mut pair_i32_V8StackTraceId,
    ) -> __in_out_result_d8d4 {
        __copy_trivial_impl_6f28(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7e7b(
        self,
        __first: *mut *mut pair_usize_usize,
        __last: *mut *mut pair_usize_usize,
        __result: *mut *mut pair_usize_usize,
    ) -> __in_out_result_947e {
        __copy_trivial_impl_5993(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6c54(
        self,
        __first: *mut *mut pair_Tagged_String__i32,
        __last: *mut *mut pair_Tagged_String__i32,
        __result: *mut *mut pair_Tagged_String__i32,
    ) -> __in_out_result_e60d {
        __copy_trivial_impl_d3fc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e04c(
        self,
        __first: *mut *mut pair_Nestability_unique_ptr_Task,
        __last: *mut *mut pair_Nestability_unique_ptr_Task,
        __result: *mut *mut pair_Nestability_unique_ptr_Task,
    ) -> __in_out_result_80c2 {
        __copy_trivial_impl_6ac3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_57f8(
        self,
        __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
    ) -> __in_out_result_82af {
        __copy_trivial_impl_8270(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_24ff(
        self,
        __first: *mut *mut unique_ptr_IdleTask,
        __last: *mut *mut unique_ptr_IdleTask,
        __result: *mut *mut unique_ptr_IdleTask,
    ) -> __in_out_result_99ce {
        __copy_trivial_impl_6c2c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3c89(
        self,
        __first: *mut *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut *mut __Cr_unique_ptr_Task_abff1,
        __result: *mut *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result_001b {
        __copy_trivial_impl_faba(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_9e14(
        self,
        __first: *mut *mut unique_ptr_TurbofanCompilationJob,
        __last: *mut *mut unique_ptr_TurbofanCompilationJob,
        __result: *mut *mut unique_ptr_TurbofanCompilationJob,
    ) -> __in_out_result_67e9 {
        __copy_trivial_impl_097f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1a86(
        self,
        __first: *mut *mut unique_ptr_DelayedEventBase,
        __last: *mut *mut unique_ptr_DelayedEventBase,
        __result: *mut *mut unique_ptr_DelayedEventBase,
    ) -> __in_out_result_ef91 {
        __copy_trivial_impl_ade6(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e98f(
        self,
        __first: *mut *mut unique_ptr_V8ConsoleMessage,
        __last: *mut *mut unique_ptr_V8ConsoleMessage,
        __result: *mut *mut unique_ptr_V8ConsoleMessage,
    ) -> __in_out_result_06da {
        __copy_trivial_impl_2f5f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8e6b(
        self,
        __first: *mut *mut vector_DeserializationUnit,
        __last: *mut *mut vector_DeserializationUnit,
        __result: *mut *mut vector_DeserializationUnit,
    ) -> __in_out_result_f9b0 {
        __copy_trivial_impl_d6a9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_u32_u32_0(
        self,
        __first: *mut u32,
        __last: *mut u32,
        __result: *mut u32,
    ) -> __in_out_result_u32_ptr_u32_ptr {
        __copy_trivial_impl_u32_u32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_ptr_usize_ptr_0(
        self,
        __first: *mut *mut usize,
        __last: *mut *mut usize,
        __result: *mut *mut usize,
    ) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __copy_trivial_impl_usize_ptr_usize_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_usize_0(
        self,
        __first: *mut usize,
        __last: *mut usize,
        __result: *mut usize,
    ) -> __in_out_result_usize_ptr_usize_ptr {
        __copy_trivial_impl_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_10_83e01(
        self,
        __first: *mut *mut AllocationProfile_Node,
        __last: *mut *mut AllocationProfile_Node,
        __result: *mut *mut AllocationProfile_Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_49062(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_AddressRegion_AddressRegion_0(
        self,
        __first: *mut AddressRegion,
        __last: *mut AddressRegion,
        __result: *mut AddressRegion,
    ) -> __in_out_result_0c40 {
        __copy_trivial_impl_AddressRegion_AddressRegion(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1c50(
        self,
        __first: *mut AllocationCounter_AllocationObserverCounter,
        __last: *mut AllocationCounter_AllocationObserverCounter,
        __result: *mut AllocationCounter_AllocationObserverCounter,
    ) -> __in_out_result_0264 {
        __copy_trivial_impl_75a1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Cluster_ptr_Cluster_ptr_0(
        self,
        __first: *mut *mut Cluster,
        __last: *mut *mut Cluster,
        __result: *mut *mut Cluster,
    ) -> __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
        __copy_trivial_impl_Cluster_ptr_Cluster_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SampleInfo_ptr_SampleInfo_ptr_0(
        self,
        __first: *mut *mut CpuProfile_SampleInfo,
        __last: *mut *mut CpuProfile_SampleInfo,
        __result: *mut *mut CpuProfile_SampleInfo,
    ) -> __in_out_result_d0bc {
        __copy_trivial_impl_SampleInfo_ptr_SampleInfo_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8040(
        self,
        __first: *mut *mut DeoptimizationLiteral,
        __last: *mut *mut DeoptimizationLiteral,
        __result: *mut *mut DeoptimizationLiteral,
    ) -> __in_out_result_40ad {
        __copy_trivial_impl_3143(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2743(
        self,
        __first: *mut *mut Handle_InState_SourceTextModule_5_6,
        __last: *mut *mut Handle_InState_SourceTextModule_5_6,
        __result: *mut *mut Handle_InState_SourceTextModule_5_6,
    ) -> __in_out_result_fc06 {
        __copy_trivial_impl_25d2(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_50e5(
        self,
        __first: *mut *mut Handle_TrustedObject,
        __last: *mut *mut Handle_TrustedObject,
        __result: *mut *mut Handle_TrustedObject,
    ) -> __in_out_result_b88b {
        __copy_trivial_impl_5c31(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_HeapEntry_ptr_HeapEntry_ptr_0(
        self,
        __first: *mut *mut HeapEntry,
        __last: *mut *mut HeapEntry,
        __result: *mut *mut HeapEntry,
    ) -> __in_out_result_9b12 {
        __copy_trivial_impl_HeapEntry_ptr_HeapEntry_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8024(
        self,
        __first: *mut *mut HeapGraphEdge,
        __last: *mut *mut HeapGraphEdge,
        __result: *mut *mut HeapGraphEdge,
    ) -> __in_out_result_e4d9 {
        __copy_trivial_impl_c74a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6f65(
        self,
        __first: *mut *mut HeapObjectAllocationTracker,
        __last: *mut *mut HeapObjectAllocationTracker,
        __result: *mut *mut HeapObjectAllocationTracker,
    ) -> __in_out_result_efff {
        __copy_trivial_impl_849a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_EntryInfo_EntryInfo_0(
        self,
        __first: *mut HeapObjectsMap_EntryInfo,
        __last: *mut HeapObjectsMap_EntryInfo,
        __result: *mut HeapObjectsMap_EntryInfo,
    ) -> __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
        __copy_trivial_impl_EntryInfo_EntryInfo(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_LargePage_ptr_LargePage_ptr_0(
        self,
        __first: *mut *mut LargePage,
        __last: *mut *mut LargePage,
        __result: *mut *mut LargePage,
    ) -> __in_out_result_f698 {
        __copy_trivial_impl_LargePage_ptr_LargePage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Job_ptr_Job_ptr_0(
        self,
        __first: *mut *mut LazyCompileDispatcher_Job,
        __last: *mut *mut LazyCompileDispatcher_Job,
        __result: *mut *mut LazyCompileDispatcher_Job,
    ) -> __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
        __copy_trivial_impl_Job_ptr_Job_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_adbb(
        self,
        __first: *mut *mut LogEventListener,
        __last: *mut *mut LogEventListener,
        __result: *mut *mut LogEventListener,
    ) -> __in_out_result_29bb {
        __copy_trivial_impl_2247(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_MutablePage_ptr_84a7(
        self,
        __first: *mut *mut MutablePage,
        __last: *mut *mut MutablePage,
        __result: *mut *mut MutablePage,
    ) -> __in_out_result_05c8 {
        __copy_trivial_impl_MutablePage_ptr_MutablePage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_NormalPage_ptr_NormalPage_ptr_0(
        self,
        __first: *mut *mut NormalPage,
        __last: *mut *mut NormalPage,
        __result: *mut *mut NormalPage,
    ) -> __in_out_result_683b {
        __copy_trivial_impl_NormalPage_ptr_NormalPage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e9cf(
        self,
        __first: *mut *mut SafepointTableBuilder_CompressedEntry,
        __last: *mut *mut SafepointTableBuilder_CompressedEntry,
        __result: *mut *mut SafepointTableBuilder_CompressedEntry,
    ) -> __in_out_result_3a21 {
        __copy_trivial_impl_a937(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d5f6(
        self,
        __first: *mut *mut *mut TurbofanCompilationJob,
        __last: *mut *mut *mut TurbofanCompilationJob,
        __result: *mut *mut *mut TurbofanCompilationJob,
    ) -> __in_out_result_982e {
        __copy_trivial_impl_2dbd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2b4c(
        self,
        __first: *mut *mut TurbofanCompilationJob,
        __last: *mut *mut TurbofanCompilationJob,
        __result: *mut *mut TurbofanCompilationJob,
    ) -> __in_out_result_deec {
        __copy_trivial_impl_643b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Zone_ptr_Zone_ptr_0(
        self,
        __first: *mut *mut Zone,
        __last: *mut *mut Zone,
        __result: *mut *mut Zone,
    ) -> __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
        __copy_trivial_impl_Zone_ptr_Zone_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8d9a(
        self,
        __first: *mut *mut *mut BasicBlock,
        __last: *mut *mut *mut BasicBlock,
        __result: *mut *mut *mut BasicBlock,
    ) -> __in_out_result_217f {
        __copy_trivial_impl_a074(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3102(
        self,
        __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> __in_out_result_3ef7 {
        __copy_trivial_impl_9030(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ff11(
        self,
        __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
        __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
        __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> __in_out_result_f82d {
        __copy_trivial_impl_cd28(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_164e(
        self,
        __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> __in_out_result_a75f {
        __copy_trivial_impl_a887(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_CaseInfo_CaseInfo_0(
        self,
        __first: *mut CaseInfo,
        __last: *mut CaseInfo,
        __result: *mut CaseInfo,
    ) -> __in_out_result_CaseInfo_ptr_CaseInfo_ptr {
        __copy_trivial_impl_CaseInfo_CaseInfo(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1623(
        self,
        __first: *mut *mut ControlEquivalence_DFSStackEntry,
        __last: *mut *mut ControlEquivalence_DFSStackEntry,
        __result: *mut *mut ControlEquivalence_DFSStackEntry,
    ) -> __in_out_result_4ed0 {
        __copy_trivial_impl_3cb7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_26c3(
        self,
        __first: *mut *mut *mut DeoptimizationExit,
        __last: *mut *mut *mut DeoptimizationExit,
        __result: *mut *mut *mut DeoptimizationExit,
    ) -> __in_out_result_7934 {
        __copy_trivial_impl_7a3d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_5e402(
        self,
        __first: *mut *mut EffectGraphReducer_NodeState,
        __last: *mut *mut EffectGraphReducer_NodeState,
        __result: *mut *mut EffectGraphReducer_NodeState,
    ) -> __in_out_result_4c46 {
        __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_ac80d(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_e2d96(
        self,
        __first: *mut *mut GraphReducer_NodeState,
        __last: *mut *mut GraphReducer_NodeState,
        __result: *mut *mut GraphReducer_NodeState,
    ) -> __in_out_result_ab66 {
        __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_4cf62(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_0b33(
        self,
        __first: *mut *mut Instruction,
        __last: *mut *mut Instruction,
        __result: *mut *mut Instruction,
    ) -> __in_out_result_eae9 {
        __copy_trivial_impl_Instruction_ptr_Instruction_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_cf3c(
        self,
        __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> __in_out_result_6091 {
        __copy_trivial_impl_7f26(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ptr_Node_ptr_ptr_0(
        self,
        __first: *mut *mut *mut Node,
        __last: *mut *mut *mut Node,
        __result: *mut *mut *mut Node,
    ) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
        __copy_trivial_impl_Node_ptr_ptr_Node_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_186b4(
        self,
        __first: *mut *mut RepresentationSelector_NodeState,
        __last: *mut *mut RepresentationSelector_NodeState,
        __result: *mut *mut RepresentationSelector_NodeState,
    ) -> __in_out_result_4353 {
        __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_f7ff7(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_RpoNumber_ptr_RpoNumber_ptr_0(
        self,
        __first: *mut *mut RpoNumber,
        __last: *mut *mut RpoNumber,
        __result: *mut *mut RpoNumber,
    ) -> __in_out_result_3625 {
        __copy_trivial_impl_RpoNumber_ptr_RpoNumber_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_OpIndex_ptr_OpIndex_ptr_0(
        self,
        __first: *mut *mut OpIndex,
        __last: *mut *mut OpIndex,
        __result: *mut *mut OpIndex,
    ) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
        __copy_trivial_impl_OpIndex_ptr_OpIndex_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_22be(
        self,
        __first: *mut *mut SnapshotTable_bool_SnapshotData,
        __last: *mut *mut SnapshotTable_bool_SnapshotData,
        __result: *mut *mut SnapshotTable_bool_SnapshotData,
    ) -> __in_out_result_2e9b {
        __copy_trivial_impl_SnapshotData_ptr_f4ee(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_d2a9(
        self,
        __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> __in_out_result_94b5 {
        __copy_trivial_impl_SnapshotData_ptr_2e83(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_148a(
        self,
        __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> __in_out_result_c155 {
        __copy_trivial_impl_SnapshotData_ptr_a497(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_dacf(
        self,
        __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> __in_out_result_e962 {
        __copy_trivial_impl_SnapshotData_ptr_4243(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_b270(
        self,
        __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> __in_out_result_68b3 {
        __copy_trivial_impl_SnapshotData_ptr_b5df(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_8273(
        self,
        __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> __in_out_result_f59a {
        __copy_trivial_impl_SnapshotData_ptr_d5f3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_7bae(
        self,
        __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
    ) -> __in_out_result_0ea0 {
        __copy_trivial_impl_SnapshotData_ptr_8ac4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_4f6a(
        self,
        __first: *mut *mut SnapshotTable_Type_SnapshotData,
        __last: *mut *mut SnapshotTable_Type_SnapshotData,
        __result: *mut *mut SnapshotTable_Type_SnapshotData,
    ) -> __in_out_result_a235 {
        __copy_trivial_impl_SnapshotData_ptr_2e17(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_296e(
        self,
        __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> __in_out_result_8d5c {
        __copy_trivial_impl_SnapshotData_ptr_f066(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_66d9(
        self,
        __first: *mut *mut FieldValuesTable_SnapshotData,
        __last: *mut *mut FieldValuesTable_SnapshotData,
        __result: *mut *mut FieldValuesTable_SnapshotData,
    ) -> __in_out_result_f5a7 {
        __copy_trivial_impl_SnapshotData_ptr_4785(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_8b19(
        self,
        __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
    ) -> __in_out_result_535d {
        __copy_trivial_impl_SnapshotData_ptr_20b5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_5853(
        self,
        __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> __in_out_result_b64d {
        __copy_trivial_impl_d1f7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_572d(
        self,
        __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> __in_out_result_2efa {
        __copy_trivial_impl_bf5a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_cde5(
        self,
        __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> __in_out_result_a4b9 {
        __copy_trivial_impl_c48a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_cc3e(
        self,
        __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> __in_out_result_026b {
        __copy_trivial_impl_6e32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_9635(
        self,
        __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
        __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
        __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> __in_out_result_3ffb {
        __copy_trivial_impl_9ca1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2929(
        self,
        __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> __in_out_result_2a09 {
        __copy_trivial_impl_e209(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_bb80(
        self,
        __first: *mut *mut SnapshotTableEntry_9c35,
        __last: *mut *mut SnapshotTableEntry_9c35,
        __result: *mut *mut SnapshotTableEntry_9c35,
    ) -> __in_out_result_a148 {
        __copy_trivial_impl_e3bf(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3f5e(
        self,
        __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> __in_out_result_e9af {
        __copy_trivial_impl_a25e(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_252e(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> __in_out_result_6eed {
        __copy_trivial_impl_51dc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_881b(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> __in_out_result_7d22 {
        __copy_trivial_impl_06e1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_5d76(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> __in_out_result_9723 {
        __copy_trivial_impl_c7d2(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Case_Case_0(
        self,
        __first: *mut SwitchOp_Case,
        __last: *mut SwitchOp_Case,
        __result: *mut SwitchOp_Case,
    ) -> __in_out_result_Case_ptr_Case_ptr {
        __copy_trivial_impl_Case_Case(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_20ce(
        self,
        __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> __in_out_result_215e {
        __copy_trivial_impl_49b3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e6ae(
        self,
        __first: *mut *mut *mut LoopEffects,
        __last: *mut *mut *mut LoopEffects,
        __result: *mut *mut *mut LoopEffects,
    ) -> __in_out_result_2319 {
        __copy_trivial_impl_f263(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b30d(
        self,
        __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
        __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
        __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> __in_out_result_d65c {
        __copy_trivial_impl_5fb0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SpillSlotInfo_SpillSlotInfo_0(
        self,
        __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
        __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
        __result: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    ) -> __in_out_result_4fa3 {
        __copy_trivial_impl_SpillSlotInfo_SpillSlotInfo(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Tree_ptr_Tree_ptr_0(
        self,
        __first: *mut *mut Tree,
        __last: *mut *mut Tree,
        __result: *mut *mut Tree,
    ) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
        __copy_trivial_impl_Tree_ptr_Tree_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Value_Value_0(
        self,
        __first: *mut DebugSideTable_Entry_Value,
        __last: *mut DebugSideTable_Entry_Value,
        __result: *mut DebugSideTable_Entry_Value,
    ) -> __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
        __copy_trivial_impl_Value_Value(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6797(
        self,
        __first: *mut WasmCompilationUnit,
        __last: *mut WasmCompilationUnit,
        __result: *mut WasmCompilationUnit,
    ) -> __in_out_result_4fb4 {
        __copy_trivial_impl_92b1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmExport_WasmExport_0(
        self,
        __first: *mut WasmExport,
        __last: *mut WasmExport,
        __result: *mut WasmExport,
    ) -> __in_out_result_WasmExport_ptr_WasmExport_ptr {
        __copy_trivial_impl_WasmExport_WasmExport(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Sampler_ptr_Sampler_ptr_0(
        self,
        __first: *mut *mut Sampler,
        __last: *mut *mut Sampler,
        __result: *mut *mut Sampler,
    ) -> __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
        __copy_trivial_impl_Sampler_ptr_Sampler_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_3a989(
        self,
        __first: *mut *mut State,
        __last: *mut *mut State,
        __result: *mut *mut State,
    ) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
        __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_00590(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_CachedScript_ptr_9881(
        self,
        __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
        __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
        __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
    ) -> __in_out_result_391a {
        __copy_trivial_impl_CachedScript_ptr_db06(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0e12(
        self,
        __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
        __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
        __result: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> __in_out_result_d17a {
        __copy_trivial_impl_f541(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_fn_fn_0(
        self,
        __first: *mut Option<unsafe fn(*mut Isolate)>,
        __last: *mut Option<unsafe fn(*mut Isolate)>,
        __result: *mut Option<unsafe fn(*mut Isolate)>,
    ) -> __in_out_result_fn_ptr_fn_ptr {
        __copy_trivial_impl_fn_fn(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_dfa8(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __result: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    __copy_move_unwrap_iters_e71d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b2b6(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    __copy_move_unwrap_iters_4910(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4f60(
    __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
    __result: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> __in_out_result_85a9 {
    __copy_move_unwrap_iters_e67b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_079f(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __result: *mut *mut HeapBase,
) -> __in_out_result_HeapBase_ptr_ptr_096a {
    __copy_move_unwrap_iters_851a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7795(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __result: *mut *mut MoveListener,
) -> __in_out_result_be2c {
    __copy_move_unwrap_iters_b449(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e238(
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
    __result: *mut PreFinalizer,
) -> __in_out_result_PreFinalizer_ptr_92f9 {
    __copy_move_unwrap_iters_d8dd(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8bc7(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __result: *mut *mut StatsCollector_AllocationObserver,
) -> __in_out_result_e9ea {
    __copy_move_unwrap_iters_8d92(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_30ae(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __result: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> __in_out_result_ebd2 {
    __copy_move_unwrap_iters_af8c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_42b3(__first: *mut f64, __last: *mut f64, __result: *mut f64) -> __in_out_result_f64_ptr_f64_ptr {
    __copy_move_unwrap_iters_c22f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_84d4(__first: *mut f32, __last: *mut f32, __result: *mut f32) -> __in_out_result_f32_ptr_f32_ptr {
    __copy_move_unwrap_iters_4c18(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4631(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    __copy_move_unwrap_iters_f55f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e251(__first: *mut i32, __last: *mut i32, __result: *mut i32) -> __in_out_result_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters_64c2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4a52(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __in_out_result_cb83 {
    __copy_move_unwrap_iters_e512(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_354b(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __in_out_result_7f9c {
    __copy_move_unwrap_iters_f954(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d739(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __result: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    __copy_move_unwrap_iters_81c3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_fb96(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __result: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_c35e {
    __copy_move_unwrap_iters_e10e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_816d(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __result: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_5596 {
    __copy_move_unwrap_iters_35bc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ad18(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    __copy_move_unwrap_iters_bcb0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ff7a(
    __first: *mut pair_i32_usize,
    __last: *mut pair_i32_usize,
    __result: *mut pair_i32_usize,
) -> __in_out_result_96a3 {
    __copy_move_unwrap_iters_1fea(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7e74(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __result: *mut pair_i32_Node_ptr,
) -> __in_out_result_2730 {
    __copy_move_unwrap_iters_156a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_249a(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __result: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    __copy_move_unwrap_iters_b934(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d78a(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: __wrap_iter_0d59,
) -> __in_out_result_059a {
    __copy_move_unwrap_iters_7fa9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4558(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: __wrap_iter_ed40,
) -> __in_out_result_0abd {
    __copy_move_unwrap_iters_48f0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_65c5(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> __in_out_result_0387 {
    __copy_move_unwrap_iters_b82b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d9d7(
    __first: *mut __Cr_pair_fn_void_ptr_0232b,
    __last: *mut __Cr_pair_fn_void_ptr_0232b,
    __result: *mut __Cr_pair_fn_void_ptr_0232b,
) -> __in_out_result_b60e {
    __copy_move_unwrap_iters_fdfb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_63a0(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __result: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    __copy_move_unwrap_iters_c4dc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4f2f(
    __first: *mut pair_InstanceType_MapRef,
    __last: *mut pair_InstanceType_MapRef,
    __result: *mut pair_InstanceType_MapRef,
) -> __in_out_result_e21d {
    __copy_move_unwrap_iters_aef9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_0610(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __result: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    __copy_move_unwrap_iters_fcde(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b3a5(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    __copy_move_unwrap_iters_b5a0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9f8f(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __result: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    __copy_move_unwrap_iters_3f2f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_aa91(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __result: *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_6aa4 {
    __copy_move_unwrap_iters_0787(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_85d7(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __result: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> __in_out_result_3c26 {
    __copy_move_unwrap_iters_02f5(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ac1d(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    __copy_move_unwrap_iters_6668(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ebca(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_5414 {
    __copy_move_unwrap_iters_6aeb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2b92(
    __first: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last: reverse_iterator_pair_i32_Node_ptr_ptr,
    __result: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> __in_out_result_cb6d {
    __copy_move_unwrap_iters_ff04(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d68d(
    __first: reverse_iterator_1bb5,
    __last: reverse_iterator_1bb5,
    __result: reverse_iterator_542c,
) -> __in_out_result_02b8 {
    __copy_move_unwrap_iters_06df(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_922e(
    __first: reverse_iterator_ca97,
    __last: reverse_iterator_ca97,
    __result: reverse_iterator_f23d,
) -> __in_out_result_08ad {
    __copy_move_unwrap_iters_94af(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ddbb(
    __first: reverse_iterator_CaseInfo_ptr,
    __last: reverse_iterator_CaseInfo_ptr,
    __result: reverse_iterator___wrap_iter_CaseInfo_ptr,
) -> __in_out_result_bf79 {
    __copy_move_unwrap_iters_16f1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c7f4(
    __first: reverse_iterator_Case_ptr,
    __last: reverse_iterator_Case_ptr,
    __result: reverse_iterator_Case_ptr,
) -> __in_out_result_9038 {
    __copy_move_unwrap_iters_68dc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f7c4(
    __first: reverse_iterator_Tree_ptr_ptr,
    __last: reverse_iterator_Tree_ptr_ptr,
    __result: reverse_iterator_Tree_ptr_ptr,
) -> __in_out_result_5f1b {
    __copy_move_unwrap_iters_0261(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c215(
    __first: reverse_iterator_WasmExport_ptr,
    __last: reverse_iterator_WasmExport_ptr,
    __result: reverse_iterator___wrap_iter_WasmExport_ptr,
) -> __in_out_result_84bb {
    __copy_move_unwrap_iters_1afd(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1783(
    __first: *mut shared_ptr_StackFrame,
    __last: *mut shared_ptr_StackFrame,
    __result: *mut shared_ptr_StackFrame,
) -> __in_out_result_bb94 {
    __copy_move_unwrap_iters_c2f4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f5f5(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_8dc6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8408(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __result: *mut tuple_ValueNode_ptr_i32,
) -> __in_out_result_cb32 {
    __copy_move_unwrap_iters_c287(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6bbc(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __result: *mut unique_ptr_array_PersistentNode_256,
) -> __in_out_result_dea6 {
    __copy_move_unwrap_iters_b47e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3e64(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __result: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    __copy_move_unwrap_iters_5efb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7e51(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    __copy_move_unwrap_iters_adfc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_749f(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __result: *mut unique_ptr_CpuProfile,
) -> __in_out_result_267c {
    __copy_move_unwrap_iters_e8ed(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_65c2(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __result: *mut unique_ptr_HeapSnapshot,
) -> __in_out_result_0737 {
    __copy_move_unwrap_iters_b30f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9f0e(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    __copy_move_unwrap_iters_cebd(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6cf8(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __result: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    __copy_move_unwrap_iters_0934(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d2e7(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __result: *mut unique_ptr_CompilationEventCallback,
) -> __in_out_result_f299 {
    __copy_move_unwrap_iters_48a6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7d15(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    __copy_move_unwrap_iters_acd6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1839(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __result: *mut unique_ptr_Inspectable,
) -> __in_out_result_25de {
    __copy_move_unwrap_iters_373d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_eb26(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __result: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    __copy_move_unwrap_iters_6113(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e2a5(__first: *mut u32, __last: *mut u32, __result: *mut u32) -> __in_out_result_u32_ptr_u32_ptr {
    __copy_move_unwrap_iters_d771(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_85a9(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    __copy_move_unwrap_iters_29d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3f4d(
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    __copy_move_unwrap_iters_2d9e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c7d6(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    __copy_move_unwrap_iters_1ca3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a8ef(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> __in_out_result_0c40 {
    __copy_move_unwrap_iters_cea3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8cd4(
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
    __result: *mut AllocationCounter_AllocationObserverCounter,
) -> __in_out_result_0264 {
    __copy_move_unwrap_iters_a0a6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c174(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __result: *mut *mut Cluster,
) -> __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
    __copy_move_unwrap_iters_4d9a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_72a2(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __result: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    __copy_move_unwrap_iters_9ea1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_853b(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __result: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    __copy_move_unwrap_iters_774e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_bd1b(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __result: *mut FrameSummary,
) -> __in_out_result_FrameSummary_ptr_993d {
    __copy_move_unwrap_iters_f51e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_532e(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    __copy_move_unwrap_iters_e2e7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a45d(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __result: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    __copy_move_unwrap_iters_72c7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b38b(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    __copy_move_unwrap_iters_cdd5(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_0cc2(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    __copy_move_unwrap_iters_6f65(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_99a1(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __result: *mut *mut HeapObjectAllocationTracker,
) -> __in_out_result_efff {
    __copy_move_unwrap_iters_e18f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_0089(
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
    __result: *mut HeapObjectsMap_EntryInfo,
) -> __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
    __copy_move_unwrap_iters_cd2b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_18a7(
    __first: *mut *mut LargePage,
    __last: *mut *mut LargePage,
    __result: *mut *mut LargePage,
) -> __in_out_result_f698 {
    __copy_move_unwrap_iters_4c8e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4f33(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __result: *mut *mut LazyCompileDispatcher_Job,
) -> __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
    __copy_move_unwrap_iters_9538(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_df77(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __result: *mut *mut LogEventListener,
) -> __in_out_result_29bb {
    __copy_move_unwrap_iters_46fc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_06a3(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_7040 {
    __copy_move_unwrap_iters_2f9a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_169a(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> __in_out_result_05c8 {
    __copy_move_unwrap_iters_6ea4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_946f(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __result: *mut *mut NormalPage,
) -> __in_out_result_683b {
    __copy_move_unwrap_iters_3ae3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_883e(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
    __copy_move_unwrap_iters_1bc0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_30b9(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    __copy_move_unwrap_iters_f66f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7430(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __result: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    __copy_move_unwrap_iters_dc29(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_67a7(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: __deque_iterator_31f5,
) -> __in_out_result_8c2d {
    __copy_move_unwrap_iters_e411(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9272(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    __copy_move_unwrap_iters_c007(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c857(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __result: *mut *mut Zone,
) -> __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
    __copy_move_unwrap_iters_8923(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4c0d(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __result: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    __copy_move_unwrap_iters_5eec(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5e0c(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    __copy_move_unwrap_iters_bec3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_0f49(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    __copy_move_unwrap_iters_42e0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4431(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    __copy_move_unwrap_iters_ef7a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c566(
    __first: *mut CaseInfo,
    __last: *mut CaseInfo,
    __result: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_CaseInfo_ptr_2337 {
    __copy_move_unwrap_iters_60c0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3e3f(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    __copy_move_unwrap_iters_d269(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d221(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __result: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    __copy_move_unwrap_iters_9d31(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ab6c(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __result: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    __copy_move_unwrap_iters_5c4f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_804c(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __result: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    __copy_move_unwrap_iters_c0b0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8edb(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __result: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    __copy_move_unwrap_iters_9993(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a6a4(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    __copy_move_unwrap_iters_95c9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6883(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __result: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    __copy_move_unwrap_iters_0b7e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c443(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __result: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    __copy_move_unwrap_iters_f6d9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ea56(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __result: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    __copy_move_unwrap_iters_33fe(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1f09(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __result: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    __copy_move_unwrap_iters_ad47(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_dc52(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    __copy_move_unwrap_iters_8c3a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8cfd(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    __copy_move_unwrap_iters_a91f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_272f(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    __copy_move_unwrap_iters_a53c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2149(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    __copy_move_unwrap_iters_5096(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_0fae(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    __copy_move_unwrap_iters_554e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2571(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    __copy_move_unwrap_iters_5654(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_52b6(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    __copy_move_unwrap_iters_5ae0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_68f0(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    __copy_move_unwrap_iters_f399(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c488(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    __copy_move_unwrap_iters_87c0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ff14(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __result: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    __copy_move_unwrap_iters_2ea6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f710(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    __copy_move_unwrap_iters_3db0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9dce(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    __copy_move_unwrap_iters_6c88(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_569a(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    __copy_move_unwrap_iters_8a8e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4067(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    __copy_move_unwrap_iters_8b81(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1cc8(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    __copy_move_unwrap_iters_3d26(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_adc4(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    __copy_move_unwrap_iters_54f3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c64e(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    __copy_move_unwrap_iters_b6e7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3c1b(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __result: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    __copy_move_unwrap_iters_7cfc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e647(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    __copy_move_unwrap_iters_bb17(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7b0b(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    __copy_move_unwrap_iters_b8c4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_487f(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    __copy_move_unwrap_iters_b6c7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b6dd(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    __copy_move_unwrap_iters_393d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8738(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __result: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    __copy_move_unwrap_iters_ee65(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_cb60(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    __copy_move_unwrap_iters_2a38(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d48f(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __result: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    __copy_move_unwrap_iters_b54c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5b68(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    __copy_move_unwrap_iters_eb36(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1d11(
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __result: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> __in_out_result_4fa3 {
    __copy_move_unwrap_iters_de26(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_085f(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __result: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    __copy_move_unwrap_iters_140b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f5f1(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __result: *mut WeakScriptHandle,
) -> __in_out_result_ca00 {
    __copy_move_unwrap_iters_09c4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_cc1f(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result_d763 {
    __copy_move_unwrap_iters_bee1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_860b(
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
    __copy_move_unwrap_iters_cdae(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a5af(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    __copy_move_unwrap_iters_c8bf(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f252(
    __first: *mut WasmExport,
    __last: *mut WasmExport,
    __result: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_WasmExport_ptr_33b2 {
    __copy_move_unwrap_iters_3d57(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7175(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __result: *mut *mut Sampler,
) -> __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
    __copy_move_unwrap_iters_4201(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e439(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __result: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    __copy_move_unwrap_iters_cbed(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_80e1(
    __first: *mut String16,
    __last: *mut String16,
    __result: *mut String16,
) -> __in_out_result_String16_ptr_String16_ptr {
    __copy_move_unwrap_iters_d7c8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b808(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    __copy_move_unwrap_iters_8147(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5971(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __result: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> __in_out_result_d17a {
    __copy_move_unwrap_iters_b580(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2020(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> __in_out_result_fb10 {
    __copy_move_unwrap_iters_c19e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7eb7(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_fn_ptr_fn_ptr {
    __copy_move_unwrap_iters_424b(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr_move__State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_118_ad8ce(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __result: *mut *mut Formatter_State,
) -> *mut *mut Formatter_State {
    __move_dfa8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__BasePage_ptr_ptr_bda0(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __move_b2b6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1907(
    __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
    __result: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __move_4f60(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__HeapBase_ptr_ptr_090a(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __result: *mut *mut HeapBase,
) -> *mut *mut HeapBase {
    __move_079f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__cecd(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __result: *mut *mut MoveListener,
) -> *mut *mut MoveListener {
    __move_7795(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__PreFinalizer_ptr_6813(
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
    __result: *mut PreFinalizer,
) -> *mut PreFinalizer {
    __move_e238(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2209(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __result: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __move_8bc7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f509(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __result: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __move_30ae(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f64_ptr_f64_ptr(__first: *mut f64, __last: *mut f64, __result: *mut f64) -> *mut f64 {
    __move_42b3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f32_ptr_f32_ptr(__first: *mut f32, __last: *mut f32, __result: *mut f32) -> *mut f32 {
    __move_84d4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__i32_ptr_ptr_i32_ptr_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> *mut *mut i32 {
    __move_4631(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__i32_ptr_i32_ptr(__first: *mut i32, __last: *mut i32, __result: *mut i32) -> *mut i32 {
    __move_e251(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8742(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __move_4a52(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__16c9(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __move_354b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2553(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __result: *mut *mut __state_i8,
) -> *mut *mut __state_i8 {
    __move_d739(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__78bd(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __move_ad18(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7b15(
    __first: *mut pair_i32_usize,
    __last: *mut pair_i32_usize,
    __result: *mut pair_i32_usize,
) -> *mut pair_i32_usize {
    __move_ff7a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__fbad(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __result: *mut *mut pair_i32_V8StackTraceId,
) -> *mut *mut pair_i32_V8StackTraceId {
    __move_249a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__3fea(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __move_65c5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__562d(
    __first: *mut __Cr_pair_fn_void_ptr_0232b,
    __last: *mut __Cr_pair_fn_void_ptr_0232b,
    __result: *mut __Cr_pair_fn_void_ptr_0232b,
) -> *mut __Cr_pair_fn_void_ptr_0232b {
    __move_d9d7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1663(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __result: *mut *mut pair_usize_usize,
) -> *mut *mut pair_usize_usize {
    __move_63a0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__cbde(
    __first: *mut pair_InstanceType_MapRef,
    __last: *mut pair_InstanceType_MapRef,
    __result: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __move_4f2f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f337(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __result: *mut *mut pair_Tagged_String__i32,
) -> *mut *mut pair_Tagged_String__i32 {
    __move_0610(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__b863(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __move_b3a5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__97b0(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __result: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __move_85d7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__bbd2(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __move_ac1d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ed4c(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __move_ebca(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ab07(
    __first: *mut shared_ptr_StackFrame,
    __last: *mut shared_ptr_StackFrame,
    __result: *mut shared_ptr_StackFrame,
) -> *mut shared_ptr_StackFrame {
    __move_1783(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> *mut string {
    __move_f5f5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4720(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __result: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    __move_8408(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__536f(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __result: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __move_6bbc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__74b9(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __result: *mut *mut unique_ptr_IdleTask,
) -> *mut *mut unique_ptr_IdleTask {
    __move_3e64(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__3b36(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __move_7e51(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__75ca(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __result: *mut unique_ptr_CpuProfile,
) -> *mut unique_ptr_CpuProfile {
    __move_749f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__824c(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __result: *mut unique_ptr_HeapSnapshot,
) -> *mut unique_ptr_HeapSnapshot {
    __move_65c2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7c51(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __move_9f0e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__22a9(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __result: *mut *mut unique_ptr_DelayedEventBase,
) -> *mut *mut unique_ptr_DelayedEventBase {
    __move_6cf8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__211a(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __result: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __move_d2e7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e598(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __move_7d15(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__18ce(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __result: *mut unique_ptr_Inspectable,
) -> *mut unique_ptr_Inspectable {
    __move_1839(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7297(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __result: *mut *mut vector_DeserializationUnit,
) -> *mut *mut vector_DeserializationUnit {
    __move_eb26(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__u32_ptr_u32_ptr(__first: *mut u32, __last: *mut u32, __result: *mut u32) -> *mut u32 {
    __move_e2a5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__usize_ptr_ptr_usize_ptr_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> *mut *mut usize {
    __move_85a9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__usize_ptr_usize_ptr(__first: *mut usize, __last: *mut usize, __result: *mut usize) -> *mut usize {
    __move_3f4d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __move_c7d6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__0ba7(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> *mut AddressRegion {
    __move_a8ef(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8a4b(
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
    __result: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __move_8cd4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Cluster_ptr_ptr_Cluster_ptr_ptr(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __result: *mut *mut Cluster,
) -> *mut *mut Cluster {
    __move_c174(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__bea7(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __result: *mut *mut CpuProfile_SampleInfo,
) -> *mut *mut CpuProfile_SampleInfo {
    __move_72a2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__11b0(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __result: *mut *mut DeoptimizationLiteral,
) -> *mut *mut DeoptimizationLiteral {
    __move_853b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__FrameSummary_ptr_23cb(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __result: *mut FrameSummary,
) -> *mut FrameSummary {
    __move_bd1b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e42c(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __move_532e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__851b(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __result: *mut *mut Handle_TrustedObject,
) -> *mut *mut Handle_TrustedObject {
    __move_a45d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__5bec(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    __move_b38b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__450d(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) -> *mut *mut HeapGraphEdge {
    __move_0cc2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2925(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __result: *mut *mut HeapObjectAllocationTracker,
) -> *mut *mut HeapObjectAllocationTracker {
    __move_99a1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__EntryInfo_ptr_EntryInfo_ptr(
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
    __result: *mut HeapObjectsMap_EntryInfo,
) -> *mut HeapObjectsMap_EntryInfo {
    __move_0089(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4743(
    __first: *mut *mut LargePage,
    __last: *mut *mut LargePage,
    __result: *mut *mut LargePage,
) -> *mut *mut LargePage {
    __move_18a7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Job_ptr_ptr_Job_ptr_ptr(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __result: *mut *mut LazyCompileDispatcher_Job,
) -> *mut *mut LazyCompileDispatcher_Job {
    __move_4f33(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__9e1a(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __result: *mut *mut LogEventListener,
) -> *mut *mut LogEventListener {
    __move_df77(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__addd(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __move_06a3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4777(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    __move_169a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8bcd(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __result: *mut *mut NormalPage,
) -> *mut *mut NormalPage {
    __move_946f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__PooledPage_ptr_PooledPage_ptr(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> *mut PooledPage {
    __move_883e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__eea4(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __move_30b9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__3e8d(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __result: *mut *mut *mut TurbofanCompilationJob,
) -> *mut *mut *mut TurbofanCompilationJob {
    __move_7430(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Zone_ptr_ptr_Zone_ptr_ptr(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __result: *mut *mut Zone,
) -> *mut *mut Zone {
    __move_c857(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4d12(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __result: *mut *mut *mut BasicBlock,
) -> *mut *mut *mut BasicBlock {
    __move_4c0d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__34e3(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __move_5e0c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__242d(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __move_0f49(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__b122(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __move_4431(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a746(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __move_3e3f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2739(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __result: *mut *mut *mut DeoptimizationExit,
) -> *mut *mut *mut DeoptimizationExit {
    __move_d221(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__648d(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __result: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __move_ab6c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__470a(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __result: *mut *mut GraphReducer_NodeState,
) -> *mut *mut GraphReducer_NodeState {
    __move_804c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a58f(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __move_a6a4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Node_ptr_ptr_ptr_0ed2(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __result: *mut *mut *mut Node,
) -> *mut *mut *mut Node {
    __move_6883(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__fb9b(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __result: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __move_c443(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a739(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __result: *mut *mut RpoNumber,
) -> *mut *mut RpoNumber {
    __move_ea56(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__OpIndex_ptr_ptr_OpIndex_ptr_ptr(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __result: *mut *mut OpIndex,
) -> *mut *mut OpIndex {
    __move_1f09(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2d6a(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __move_dc52(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__42a6(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __move_8cfd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__18a9(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __move_272f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__9eb8(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __move_2149(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__0e87(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __move_0fae(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__6255(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __move_2571(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e5fb(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __move_52b6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__cf27(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __move_68f0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a670(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __move_c488(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__179c(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __result: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __move_ff14(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__c300(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __move_f710(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__cfb5(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __move_9dce(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__15d6(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __move_569a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__91f6(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __move_4067(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e4ca(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __move_1cc8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__02b8(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __move_adc4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a595(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __move_c64e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8f44(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __result: *mut *mut SnapshotTableEntry_9c35,
) -> *mut *mut SnapshotTableEntry_9c35 {
    __move_3c1b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__5c8c(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __move_e647(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__c631(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __move_7b0b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1810(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __move_487f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7972(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __move_b6dd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__c05e(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __move_cb60(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__415f(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __result: *mut *mut *mut LoopEffects,
) -> *mut *mut *mut LoopEffects {
    __move_d48f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__38d1(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __move_5b68(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__b919(
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __result: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __move_1d11(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__89fb(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __result: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __move_f5f1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__bc55(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __move_cc1f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Value_ptr_Value_ptr(
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __move_860b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__0ca6(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __move_a5af(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Sampler_ptr_ptr_Sampler_ptr_ptr(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __result: *mut *mut Sampler,
) -> *mut *mut Sampler {
    __move_7175(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move__State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_118_afd45(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __result: *mut *mut State,
) -> *mut *mut State {
    __move_e439(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__String16_ptr_String16_ptr(
    __first: *mut String16,
    __last: *mut String16,
    __result: *mut String16,
) -> *mut String16 {
    __move_80e1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__9ab1(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __move_b808(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7de2(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __result: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __move_5971(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7932(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __move_2020(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__fn_ptr_fn_ptr(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    __move_7eb7(__first, __last, __result).__out_
}
